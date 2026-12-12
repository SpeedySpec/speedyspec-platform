//! Drops the top-level declarations this runtime owns from files under the strip roots as they compile.
//!
//! The extension declares WordPress functions and classes natively. A stock WordPress file that declares one of them
//! too would fatal with "Cannot redeclare" (or "Cannot declare class") the moment it is required, so files under
//! [`crate::BootOptions::strip_native_under`] lose those declarations between parsing and compiling, and everything
//! else in them compiles as written. Deploys stay stock: nothing is rewritten on disk.
//!
//! The mechanism is the engine's `zend_ast_process` hook, which runs on every parsed file's AST just before it is
//! compiled. The hook walks the file's top-level statement list, following nested statement lists (`{ ... }`) and
//! namespace blocks, but never into `if` bodies, function bodies or any other statement: a declaration there is
//! conditional (`if ( ! function_exists( ... ) )`) and the engine binds it only when it runs, so it is left alone. A
//! dropped declaration is taken out of its list (the list's children count is dynamic) and its subtree destroyed.
//!
//! The names to drop are the functions and classes registered by this extension's module (`speedyspec_wordpress`):
//! they are fixed once module startup ends, so they are read once, from the module's MINIT, after the classes are
//! registered. Opcache wraps `zend_compile_file` after MINIT and caches the stripped result, which is correct for
//! the same reason.
//!
//! The AST structs and the engine symbols below are declared by hand: ext-php-rs 0.17's bindings lack them. Their
//! layouts are those of `Zend/zend_ast.h` in the PHP this crate pins (`php-version`, 8.5.12), checked with a C
//! compiler against that header; the const assertions keep them from drifting on the Rust side.

use std::cell::RefCell;
use std::collections::HashSet;
use std::ffi::c_int;
use std::mem::offset_of;
use std::path::PathBuf;
use std::ptr;
use std::sync::OnceLock;

use ext_php_rs::ffi::{
    HashTable, IS_STRING, ext_php_rs_compiler_globals, zend_class_entry, zend_function,
    zend_string, zval,
};
use ext_php_rs::types::ZendHashTable;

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
/// `ZEND_AST_NAMESPACE`: two children, the name (a string `ZEND_AST_ZVAL`, or NULL for the global namespace) and
/// the braced statement list (NULL for `namespace Name;`).
const AST_NAMESPACE: u16 = 542;

/// `ZEND_INTERNAL_FUNCTION` (`zend_function.type`).
const INTERNAL_FUNCTION: u8 = 1;
/// `ZEND_INTERNAL_CLASS` (`zend_class_entry.type`, a C `char`: signed on some targets).
const INTERNAL_CLASS: i32 = 1;
/// `IS_PTR` and `IS_ALIAS_PTR`: how the function and class tables hold their entries.
const IS_PTR: u32 = 13;
const IS_ALIAS_PTR: u32 = 14;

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
}

// ---------------------------------------------------------------------------
// What to strip

/// The roots and the names this runtime declares, fixed for the process.
#[derive(Default)]
struct Strip {
    /// Each root as given (made absolute) and canonicalized: PHP names files by their resolved path.
    roots: Vec<PathBuf>,
    /// Lower-cased names of the functions this module registered.
    functions: HashSet<Vec<u8>>,
    /// Lower-cased names (aliases included) of the classes this module registered.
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

/// From the module's MINIT, after its classes are registered: snapshots the names the module declares and, when
/// there are roots, installs the hook.
pub(crate) fn install(module_number: c_int) {
    let enabled = STRIP.with(|s| {
        let mut strip = s.borrow_mut();
        if strip.roots.is_empty() {
            return false;
        }
        // SAFETY: MINIT runs on the booting thread with the engine's global tables populated; every function
        // table entry is an IS_PTR to a zend_function and every class table entry an IS_PTR (IS_ALIAS_PTR for an
        // alias) to a zend_class_entry, both living for the process. Only internal entries are read as such.
        unsafe {
            let cg = ext_php_rs_compiler_globals();
            strip.functions = owned_names((*cg).function_table, |ptr| {
                let function = ptr.cast::<zend_function>();
                (*function).type_ == INTERNAL_FUNCTION
                    && module_number_of((*function).internal_function.module) == Some(module_number)
            });
            strip.classes = owned_names((*cg).class_table, |ptr| {
                let class = ptr.cast::<zend_class_entry>();
                i32::from((*class).type_) == INTERNAL_CLASS
                    && module_number_of((*class).info.internal.module) == Some(module_number)
            });
        }
        true
    });
    if !enabled {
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

/// The module number of `module`, if there is one.
///
/// # Safety
/// `module` is NULL or a live `zend_module_entry`.
unsafe fn module_number_of(module: *mut ext_php_rs::ffi::zend_module_entry) -> Option<c_int> {
    // SAFETY: the caller's contract.
    unsafe { module.as_ref().map(|m| m.module_number) }
}

/// The lower-cased keys of `table` whose entry `owned` accepts.
///
/// # Safety
/// `table` is a live function or class table, and `owned` may dereference each entry's pointer.
unsafe fn owned_names(
    table: *mut HashTable,
    owned: impl Fn(*mut std::ffi::c_void) -> bool,
) -> HashSet<Vec<u8>> {
    let mut names = HashSet::new();
    // SAFETY: the caller's contract: the table is live and not modified while it is read.
    let Some(table) = (unsafe { table.cast::<ZendHashTable>().as_ref() }) else {
        return names;
    };
    for (key, value) in table.iter() {
        // SAFETY: the type byte of a live zval in the table.
        let ty = unsafe { value.u1.v.type_ } as u32;
        if ty != IS_PTR && ty != IS_ALIAS_PTR {
            continue;
        }
        // SAFETY: an IS_PTR or IS_ALIAS_PTR zval holds a pointer.
        let entry = unsafe { value.value.ptr };
        if !entry.is_null() && owned(entry) {
            names.insert(key.to_string().to_ascii_lowercase().into_bytes());
        }
    }
    names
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
        let strip = s.borrow();
        if !strip.roots.iter().any(|root| file.starts_with(root)) {
            return;
        }
        // SAFETY: the caller's contract: the AST is live and only this compile touches it.
        unsafe {
            if (*ast).kind == AST_STMT_LIST {
                strip_list(ast.cast(), &mut Vec::new(), &strip);
            }
        }
    });
}

/// Drops the owned declarations of a statement list, following nested statement lists and namespace blocks only.
/// `namespace` is the lower-cased current namespace (empty for the global one); `namespace Name;` changes it for
/// the statements after it.
///
/// # Safety
/// `list` is a live statement list of the AST being compiled.
unsafe fn strip_list(list: *mut ZendAstList, namespace: &mut Vec<u8>, strip: &Strip) {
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
                AST_STMT_LIST => strip_list(node.cast(), &mut namespace.clone(), strip),
                AST_NAMESPACE => {
                    let base = ptr::addr_of_mut!((*node).child).cast::<*mut ZendAst>();
                    let name = namespace_name(*base);
                    let body = *base.add(1);
                    if body.is_null() {
                        *namespace = name;
                    } else if (*body).kind == AST_STMT_LIST {
                        strip_list(body.cast(), &mut name.clone(), strip);
                    }
                }
                kind @ (AST_FUNC_DECL | AST_CLASS) => {
                    let owned = if kind == AST_FUNC_DECL {
                        &strip.functions
                    } else {
                        &strip.classes
                    };
                    if let Some(short) = zend_string_bytes((*node.cast::<ZendAstDecl>()).name)
                        && owned.contains(&qualified(namespace, short))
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
