//! Drops function and class declarations (at the top level or inside `if` blocks) of names the runtime already declared
//! from files under the strip roots as they compile.
//!
//! The runtime declares WordPress functions and classes itself: natively (internal functions and classes of this
//! extension) or at request start, by PHP the areas evaluate (the hooks and options facades declare `add_filter()`
//! and friends as user functions). A stock WordPress file that declares one of them too would fatal with "Cannot
//! redeclare" the moment it is required, so files under [`crate::BootOptions::strip_native_under`] lose every
//! such function or class declaration whose name is in the process's name snapshot (below), and everything
//! else in them compiles as written. Deploys stay stock: nothing is rewritten on disk.
//!
//! The mechanism is the engine's `zend_ast_process` hook, which runs on every parsed file's AST just before it is
//! compiled. The hook walks the file's top-level statement list, following nested statement lists (`{ ... }`),
//! namespace blocks and the branches of `if` statements (`if`, `elseif` and `else`, in brace or `:`/`endif` syntax,
//! nested to any depth), and drops a declaration whose name is in the snapshot wherever it finds it. That covers stock
//! files that declare the same function in each branch of `if ( extension_loaded( ... ) ) : ... else : ... endif;`. A
//! `function_exists()`-guarded declaration is stripped too, which is harmless: the guard would have skipped it, so a
//! guard is no fallback for a name outside the snapshot: the snapshot alone decides. It never goes into function,
//! method, closure or arrow-function bodies, class bodies, or other control structures (loops, `switch`, `try`): a
//! declaration there is bound only when that code runs, so it is left alone. A dropped declaration is taken out of its
//! list (the list's children count is dynamic) and its subtree destroyed.
//!
//! **Invariant: the name snapshot is taken at the first compile of a file under a root, once per process, and never
//! changes.** It holds every key of `CG(function_table)` and `CG(class_table)` at that moment (lower-cased, as the
//! engine files them), internal or user alike: the natives, and what request start and the facades declared. No
//! plugin code has run by then, because WordPress loads core before plugins. Every compile under a root, the first
//! included, consults only the snapshot, never the live tables, so a name a plugin declares later is not stripped
//! (a collision fatals as in stock WordPress), a root file required twice still fatals, and the stripped result is
//! the same for every request of the process, which is what opcache's per-process cache needs. Opcache's file cache
//! is shared across processes, which may snapshot different names, so [`crate::Php::boot`] refuses
//! `opcache.file_cache` while there are roots ([`refuse_file_cache`]).
//!
//! The AST structs and the engine symbols below are declared by hand: ext-php-rs 0.17's bindings lack them. Their
//! layouts are those of `Zend/zend_ast.h` in the PHP this crate pins (`php-version`, 8.5.12), checked with a C
//! compiler against that header; the const assertions keep them from drifting on the Rust side.

use std::cell::RefCell;
use std::mem::offset_of;
use std::path::PathBuf;
use std::ptr;
use std::sync::OnceLock;

use std::collections::HashSet;

use ext_php_rs::ffi::{
    Bucket, HashTable, IS_STRING, IS_UNDEF, ext_php_rs_compiler_globals, zend_string, zval,
};

// ---------------------------------------------------------------------------
// The engine's AST (Zend/zend_ast.h, PHP 8.5.12)

/// `zend_ast_kind`: `ZEND_AST_ZVAL` (`1 << ZEND_AST_SPECIAL_SHIFT`).
const AST_ZVAL: u16 = 64;
/// `ZEND_AST_FUNC_DECL`: a `zend_ast_decl`.
const AST_FUNC_DECL: u16 = 68;
/// `ZEND_AST_CLASS` (classes, interfaces, traits and enums): a `zend_ast_decl`.
const AST_CLASS: u16 = 71;
/// `ZEND_AST_STMT_LIST` (`(1 << ZEND_AST_IS_LIST_SHIFT) + 4`): a `zend_ast_list`.
const AST_STMT_LIST: u16 = 132;
/// `ZEND_AST_IF` (`(1 << ZEND_AST_IS_LIST_SHIFT) + 5`, right after `ZEND_AST_STMT_LIST`): a `zend_ast_list` of
/// `ZEND_AST_IF_ELEM`s, one per `if`, `elseif` and `else`.
const AST_IF: u16 = 133;
/// `ZEND_AST_IF_ELEM` (`(2 << ZEND_AST_NUM_CHILDREN_SHIFT) + 23`): two children, the condition (NULL for `else`)
/// and the statement list. Brace and `:`/`endif` syntax produce the same nodes.
const AST_IF_ELEM: u16 = 535;
/// `ZEND_AST_NAMESPACE`: two children, the name (a string `ZEND_AST_ZVAL`, or NULL for the global namespace) and
/// the braced statement list (NULL for `namespace Name;`).
const AST_NAMESPACE: u16 = 542;

/// `zend_ast`: the common head of every node.
#[repr(C)]
#[allow(dead_code, reason = "mirrors the C layout; not every field is read")]
struct ZendAst {
    kind: u16,
    attr: u16,
    lineno: u32,
    /// The first child (a struct hack: there are as many as the kind says).
    child: [*mut ZendAst; 1],
}

/// `zend_ast_list`: a node whose children count is stored, and may change.
#[repr(C)]
#[allow(dead_code, reason = "mirrors the C layout; not every field is read")]
struct ZendAstList {
    kind: u16,
    attr: u16,
    lineno: u32,
    children: u32,
    /// The first child (a struct hack: there are `children` of them).
    child: [*mut ZendAst; 1],
}

/// `zend_ast_zval`: a literal.
#[repr(C)]
#[allow(dead_code, reason = "mirrors the C layout; not every field is read")]
struct ZendAstZval {
    kind: u16,
    attr: u16,
    val: zval,
}

/// `zend_ast_decl`: a function, closure, method or class declaration.
#[repr(C)]
#[allow(dead_code, reason = "mirrors the C layout; not every field is read")]
struct ZendAstDecl {
    kind: u16,
    attr: u16,
    start_lineno: u32,
    end_lineno: u32,
    flags: u32,
    doc_comment: *mut zend_string,
    /// The declared name, as written (not namespaced); NULL for anonymous classes.
    name: *mut zend_string,
    child: [*mut ZendAst; 5],
}

// The offsets `offsetof` gives for the 8.5.12 headers on 64-bit targets.
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(offset_of!(ZendAst, child) == 8);
    assert!(size_of::<ZendAst>() == 16);
    assert!(offset_of!(ZendAstList, children) == 8);
    assert!(offset_of!(ZendAstList, child) == 16);
    assert!(offset_of!(ZendAstZval, val) == 8);
    assert!(offset_of!(ZendAstDecl, end_lineno) == 8);
    assert!(offset_of!(ZendAstDecl, flags) == 12);
    assert!(offset_of!(ZendAstDecl, doc_comment) == 16);
    assert!(offset_of!(ZendAstDecl, name) == 24);
    assert!(offset_of!(ZendAstDecl, child) == 32);
    assert!(size_of::<ZendAstDecl>() == 72);
};

/// `zend_ast_process_t`.
type AstProcess = unsafe extern "C" fn(ast: *mut ZendAst);

unsafe extern "C" {
    /// `ZEND_API zend_ast_process_t zend_ast_process`: run on each parsed file's AST before it is compiled.
    static mut zend_ast_process: Option<AstProcess>;
    /// The file being compiled (`CG(compiled_filename)`), or NULL.
    fn zend_get_compiled_filename() -> *mut zend_string;
    /// Frees an AST subtree's strings, zvals and op arrays (the nodes live in the compile's arena).
    /// `ZEND_FASTCALL` is a plain C call on x86_64 and aarch64.
    fn zend_ast_destroy(ast: *mut ZendAst);
    /// An INI setting's current (`orig == 0`) value: NULL when the setting does not exist.
    fn zend_ini_string(
        name: *const std::ffi::c_char,
        name_length: usize,
        orig: std::ffi::c_int,
    ) -> *mut std::ffi::c_char;
}

/// `HASH_FLAG_PACKED` (Zend/zend_hash.h): the table holds bare zvals, not buckets.
const HASH_FLAG_PACKED: u32 = 1 << 2;

// ---------------------------------------------------------------------------
// What to strip

/// The roots and the name snapshot, fixed for the process.
#[derive(Default)]
struct Strip {
    /// Each root as given (made absolute) and canonicalized: PHP names files by their resolved path.
    roots: Vec<PathBuf>,
    /// The names declared at the first compile under a root; `None` until then.
    names: Option<Names>,
}

/// Lower-cased function and class table keys.
struct Names {
    functions: HashSet<Vec<u8>>,
    classes: HashSet<Vec<u8>>,
}

thread_local! {
    static STRIP: RefCell<Strip> = RefCell::new(Strip::default());
}

/// The `zend_ast_process` value before this module's, called after stripping.
static PREVIOUS: OnceLock<Option<AstProcess>> = OnceLock::new();

/// Sets the strip roots; runs before module startup. Empty turns stripping off.
pub(crate) fn configure(roots: Vec<PathBuf>) {
    let mut all = Vec::new();
    for root in roots {
        let absolute = std::path::absolute(&root).unwrap_or(root);
        if let Ok(canonical) = absolute.canonicalize()
            && canonical != absolute
        {
            all.push(canonical);
        }
        all.push(absolute);
    }
    STRIP.with(|s| s.borrow_mut().roots = all);
}

/// From the module's MINIT: installs the hook when there are roots, chaining the previous one.
pub(crate) fn install() {
    if STRIP.with(|s| s.borrow().roots.is_empty()) {
        return;
    }
    // SAFETY: MINIT runs once, on the booting thread, before any file is compiled; nothing else reads or writes
    // `zend_ast_process` concurrently (the build is non-thread-safe). The previous value is kept and chained.
    unsafe {
        let previous = zend_ast_process;
        let _ = PREVIOUS.set(previous);
        zend_ast_process = Some(strip_hook);
    }
}

/// Refuses `opcache.file_cache` while there are roots: an error message when both are set. Runs after module
/// startup, when the INI settings are final.
pub(crate) fn refuse_file_cache() -> Result<(), String> {
    if STRIP.with(|s| s.borrow().roots.is_empty()) {
        return Ok(());
    }
    const NAME: &str = "opcache.file_cache";
    // SAFETY: the engine is started, so the INI registry is live; the value is NULL or a NUL-terminated string the
    // registry owns, read before anything can change it.
    let value = unsafe {
        let value = zend_ini_string(NAME.as_ptr().cast(), NAME.len(), 0);
        if value.is_null() {
            return Ok(());
        }
        std::ffi::CStr::from_ptr(value)
            .to_string_lossy()
            .into_owned()
    };
    if value.is_empty() {
        return Ok(());
    }
    Err(format!(
        "opcache.file_cache ({value}) cannot be used with strip_native_under: the file cache is shared across \
         processes, and each process strips the files under its roots against its own name snapshot; unset \
         opcache.file_cache or pass no strip roots"
    ))
}

/// The lower-cased keys of `table`.
///
/// # Safety
/// `table` is NULL or a live hash table that is not modified while it is read.
unsafe fn keys(table: *mut HashTable) -> HashSet<Vec<u8>> {
    let mut keys = HashSet::new();
    // SAFETY: the caller's contract. A table that is not packed holds `nNumUsed` buckets at `arData`; a bucket whose
    // value is IS_UNDEF was deleted, and every other one has a NULL or live string key.
    unsafe {
        let Some(table) = table.as_ref() else {
            return keys;
        };
        if table.u.flags & HASH_FLAG_PACKED != 0 {
            return keys;
        }
        let data: *const Bucket = table.__bindgen_anon_1.arData;
        for i in 0..table.nNumUsed as usize {
            let bucket = &*data.add(i);
            if u32::from(bucket.val.u1.v.type_) == IS_UNDEF {
                continue;
            }
            if let Some(key) = zend_string_bytes(bucket.key) {
                keys.insert(key.to_ascii_lowercase());
            }
        }
    }
    keys
}

/// The names declared now.
///
/// # Safety
/// The engine is started and on this thread.
unsafe fn snapshot() -> Names {
    // SAFETY: the caller's contract: the compiler globals and their tables are live and not being modified.
    unsafe {
        let cg = ext_php_rs_compiler_globals();
        Names {
            functions: keys((*cg).function_table),
            classes: keys((*cg).class_table),
        }
    }
}

// ---------------------------------------------------------------------------
// The hook

/// `zend_ast_process`: strips the file's AST when the file is under a root, then calls the previous hook.
unsafe extern "C" fn strip_hook(ast: *mut ZendAst) {
    // A panic must never unwind into the engine; a file left unstripped fails as it would have anyway.
    let _ = std::panic::catch_unwind(|| {
        // SAFETY: the engine calls the hook with the root of the AST it is about to compile, on the booting
        // thread, while that compile's arena and `CG(compiled_filename)` are live.
        unsafe { strip_file(ast) };
    });
    if let Some(Some(previous)) = PREVIOUS.get() {
        // SAFETY: the hook that was installed before this one, called as the engine would have.
        unsafe { previous(ast) };
    }
}

/// Strips `ast` if the file being compiled is under a root.
///
/// # Safety
/// `ast` is NULL or the root of the AST being compiled, and a compile is in progress.
unsafe fn strip_file(ast: *mut ZendAst) {
    if ast.is_null() {
        return;
    }
    // SAFETY: a compile is in progress, so the compiled file name is NULL or a live string.
    let Some(file) = (unsafe { zend_string_bytes(zend_get_compiled_filename()) }) else {
        return;
    };
    let file = path_of(file);
    let _ = STRIP.try_with(|s| {
        let mut strip = s.borrow_mut();
        if !strip.roots.iter().any(|root| file.starts_with(root)) {
            return;
        }
        // SAFETY: the caller's contract: a compile is in progress on the engine's thread. The first compile under a
        // root takes the snapshot; it never changes after.
        let names = strip.names.get_or_insert_with(|| unsafe { snapshot() });
        // SAFETY: the caller's contract: the AST is live and only this compile touches it.
        unsafe {
            if (*ast).kind == AST_STMT_LIST {
                strip_list(ast.cast(), &mut Vec::new(), names);
            }
        }
    });
}

/// Drops the declarations of snapshot names from a statement list, following nested statement lists, namespace
/// blocks and `if` branches ([`strip_if`]) only.
/// `namespace` is the lower-cased current namespace (empty for the global one); `namespace Name;` changes it for
/// the statements after it.
///
/// # Safety
/// `list` is a live statement list of the AST being compiled.
unsafe fn strip_list(list: *mut ZendAstList, namespace: &mut Vec<u8>, names: &Names) {
    // SAFETY: the caller's contract; `child` holds `children` pointers, each NULL or a live node.
    unsafe {
        let children = ptr::addr_of_mut!((*list).child).cast::<*mut ZendAst>();
        let mut i = 0;
        while i < (*list).children {
            let node = *children.add(i as usize);
            if node.is_null() {
                i += 1;
                continue;
            }
            match (*node).kind {
                AST_STMT_LIST => strip_list(node.cast(), &mut namespace.clone(), names),
                AST_IF => strip_if(node.cast(), namespace, names),
                AST_NAMESPACE => {
                    let base = ptr::addr_of_mut!((*node).child).cast::<*mut ZendAst>();
                    let name = namespace_name(*base);
                    let body = *base.add(1);
                    if body.is_null() {
                        *namespace = name;
                    } else if (*body).kind == AST_STMT_LIST {
                        strip_list(body.cast(), &mut name.clone(), names);
                    }
                }
                kind @ (AST_FUNC_DECL | AST_CLASS) => {
                    let declared = if kind == AST_FUNC_DECL {
                        &names.functions
                    } else {
                        &names.classes
                    };
                    if let Some(short) = zend_string_bytes((*node.cast::<ZendAstDecl>()).name)
                        && declared.contains(&qualified(namespace, short))
                    {
                        // Take it out of the list, then free what it owns.
                        let after = (*list).children - i - 1;
                        ptr::copy(
                            children.add(i as usize + 1),
                            children.add(i as usize),
                            after as usize,
                        );
                        (*list).children -= 1;
                        zend_ast_destroy(node);
                        continue;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
}

/// Strips each branch (`if`, `elseif`, `else`) of an `if` statement, in the namespace the `if` is in.
///
/// # Safety
/// `branches` is a live `ZEND_AST_IF` list of the AST being compiled.
unsafe fn strip_if(branches: *mut ZendAstList, namespace: &[u8], names: &Names) {
    // SAFETY: the caller's contract; `child` holds `children` pointers, each a live `ZEND_AST_IF_ELEM` or NULL; an
    // element's second child is its body (a statement list, another `if`, or NULL).
    unsafe {
        let children = ptr::addr_of_mut!((*branches).child).cast::<*mut ZendAst>();
        for i in 0..(*branches).children {
            let branch = *children.add(i as usize);
            if branch.is_null() || (*branch).kind != AST_IF_ELEM {
                continue;
            }
            let body = *ptr::addr_of_mut!((*branch).child)
                .cast::<*mut ZendAst>()
                .add(1);
            if body.is_null() {
                continue;
            }
            // A braced or `:` body is a statement list; `else if` and `if (a) if (b) ...` have another `if` as the
            // body, with no list between.
            match (*body).kind {
                AST_STMT_LIST => strip_list(body.cast(), &mut namespace.to_vec(), names),
                AST_IF => strip_if(body.cast(), namespace, names),
                _ => {}
            }
        }
    }
}

/// The lower-cased name of a namespace declaration's name node; empty for NULL (`namespace { ... }`).
///
/// # Safety
/// `name` is NULL or a live AST node.
unsafe fn namespace_name(name: *mut ZendAst) -> Vec<u8> {
    // SAFETY: the caller's contract; a ZEND_AST_ZVAL node is a zend_ast_zval, and a string zval holds a string.
    unsafe {
        if name.is_null() || (*name).kind != AST_ZVAL {
            return Vec::new();
        }
        let val = &(*name.cast::<ZendAstZval>()).val;
        if u32::from(val.u1.v.type_) != IS_STRING {
            return Vec::new();
        }
        zend_string_bytes(val.value.str_)
            .map(<[u8]>::to_ascii_lowercase)
            .unwrap_or_default()
    }
}

/// The lower-cased, namespace-qualified name the engine files a declaration under.
fn qualified(namespace: &[u8], short: &[u8]) -> Vec<u8> {
    let mut name = Vec::with_capacity(namespace.len() + 1 + short.len());
    if !namespace.is_empty() {
        name.extend_from_slice(namespace);
        name.push(b'\\');
    }
    name.extend(short.iter().map(u8::to_ascii_lowercase));
    name
}

/// The bytes of a `zend_string`, or `None` for NULL.
///
/// # Safety
/// `s` is NULL or a live `zend_string` that outlives the returned slice.
unsafe fn zend_string_bytes<'a>(s: *mut zend_string) -> Option<&'a [u8]> {
    // SAFETY: the caller's contract; a zend_string holds `len` bytes at `val`.
    unsafe {
        let s = s.as_ref()?;
        Some(std::slice::from_raw_parts(
            s.val.as_ptr().cast::<u8>(),
            s.len,
        ))
    }
}

/// A file name as a path.
fn path_of(bytes: &[u8]) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        std::path::Path::new(std::ffi::OsStr::from_bytes(bytes)).to_owned()
    }
    #[cfg(not(unix))]
    {
        PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::qualified;

    #[test]
    fn qualifies_and_lowercases() {
        assert_eq!(qualified(b"", b"Add_Menu_Page"), b"add_menu_page".to_vec());
        assert_eq!(qualified(b"foo\\bar", b"Baz"), b"foo\\bar\\baz".to_vec());
    }
}
