//! Native functions written as plain Rust closures over [`Value`]s.
//!
//! [`function`] builds a PHP function whose arguments arrive converted (objects and closures as `Value::Opaque`) and
//! whose result or [`NativeError`] goes back to PHP. [`raw_function`] builds one that gets its arguments unconverted
//! ([`Args`]): it converts only what it reads and passes the rest through as the zvals PHP gave it, for functions on
//! a hot path. Every one runs through the same dispatcher, which finds the handler by the called function (by name
//! the first time, then by the function itself) and goes through `boundary::native_entry`, so bailouts and panics
//! never cross Rust frames. An area uses them from [`crate::NativeArea::functions`].
//!
//! ## Named arguments
//!
//! PHP resolves a named argument by the parameter names in the function's argument info. [`function_with_params`]
//! and [`raw_function_with_params`] declare those names ([`Param`]), the way the WordPress function they replace
//! declares them, so `load_plugin_textdomain( 'x', plugin_rel_path: 'lang' )` reaches the handler as
//! `['x', false, 'lang']`: the engine puts each named argument at its parameter's position and fills a skipped
//! optional parameter with its declared default. Arguments past the declared parameters still reach the handler
//! positionally, as `func_get_args()` sees them in WordPress.
//!
//! A named argument that matches no declared parameter throws an `Error` naming it, as for a userland function,
//! instead of being dropped: PHP throws "Unknown named parameter" itself, except where a variadic parameter would
//! collect it, which the dispatcher refuses. A function built by [`function`] or [`raw_function`] declares no names
//! (it is `name(mixed ...$args)`), so every named argument it is given throws.
//!
//! ## By-reference parameters
//!
//! A parameter declared [`Param::by_reference`] is `&$name` in the argument info, so PHP passes the caller's variable
//! and refuses a literal with the same `Error` as for a userland function. A [`raw_function_with_params`] handler
//! gets it with [`Args::reference`] and assigns to it with [`Value::assign_through`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;
use std::rc::Rc;

use ext_php_rs::args::Arg;
use ext_php_rs::builders::FunctionBuilder;
use ext_php_rs::ffi::{
    IS_ARRAY, IS_FALSE, IS_LONG, IS_OBJECT, ext_php_rs_executor_globals, zend_ce_exception,
    zend_class_entry, zend_hash_index_find, zend_hash_str_find, zend_throw_exception, zval,
};
use ext_php_rs::flags::DataType;
use ext_php_rs::types::Zval;
use ext_php_rs::zend::ExecuteData;
use speedyspec_hooks::Value;

use crate::boundary;
use crate::convert;

/// How a native function fails in PHP.
#[derive(Clone, Debug, PartialEq)]
pub enum NativeError {
    /// Throws `new $class($message)`; `\Exception` when the class is not declared.
    Throw { class: String, message: String },
    /// Rethrows a PHP exception object (a `Value::Opaque` from [`crate::call_catching`]).
    Rethrow(Value),
    /// PHP is unwinding (a bailout or `exit()`); throw nothing.
    Silent,
}

impl NativeError {
    pub fn throw(class: &str, message: impl Into<String>) -> NativeError {
        NativeError::Throw {
            class: class.to_owned(),
            message: message.into(),
        }
    }
}

/// A native function's body: the arguments it was given, converted.
pub type Handler = Rc<dyn Fn(&[Value]) -> Result<Value, NativeError>>;

/// A native function's body that reads its arguments itself ([`Args`]).
pub type RawHandler = Rc<dyn Fn(&Args<'_>) -> Result<Value, NativeError>>;

#[derive(Clone)]
enum Body {
    Converted(Handler),
    Raw(RawHandler),
}

/// A registered handler and whether its function declares parameter names.
#[derive(Clone)]
struct Entry {
    body: Body,
    named: bool,
}

thread_local! {
    static HANDLERS: RefCell<HashMap<String, Entry>> = RefCell::new(HashMap::new());
    /// The handlers already found, by the called `zend_function` (internal functions live as long as the process).
    static BY_FUNCTION: RefCell<HashMap<usize, Entry>> = RefCell::new(HashMap::new());
}

/// One parameter of a native function as PHP sees it: its name, and the default PHP uses when a call leaves it out.
/// Parameters are untyped, like WordPress's, so the handler sees whatever was passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    name: String,
    default: Option<String>,
    variadic: bool,
    by_reference: bool,
}

impl Param {
    /// `$name`, which every call must pass (by position or by name).
    pub fn required(name: &str) -> Param {
        Param {
            name: name.to_owned(),
            default: None,
            variadic: false,
            by_reference: false,
        }
    }

    /// `$name = default`. `default` is the PHP constant expression the WordPress function declares (`false`,
    /// `null`, `''`, `array()`, `PHP_INT_MAX`, …); PHP evaluates it when a named call skips the parameter.
    pub fn optional(name: &str, default: &str) -> Param {
        Param {
            name: name.to_owned(),
            default: Some(default.to_owned()),
            variadic: false,
            by_reference: false,
        }
    }

    /// `...$name`, the last parameter. Its positional arguments reach the handler one by one; a named argument
    /// PHP would collect into it with a string key throws instead, as the handler's list has no keys.
    pub fn variadic(name: &str) -> Param {
        Param {
            name: name.to_owned(),
            default: None,
            variadic: true,
            by_reference: false,
        }
    }

    /// This parameter taken by reference (`&$name`), as a userland function declares it: PHP passes the caller's
    /// variable (creating it when undefined) and refuses anything that is not one, as for a userland `&$param`. A
    /// [`raw_function_with_params`] handler reads it with [`Args::reference`] and assigns to the variable with
    /// [`Value::assign_through`].
    pub fn by_reference(mut self) -> Param {
        self.by_reference = true;
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

fn register(name: &str, params: Option<&[Param]>, body: Body) -> FunctionBuilder<'static> {
    if let Some(params) = params {
        check_params(name, params);
    }
    let entry = Entry {
        body,
        named: params.is_some(),
    };
    HANDLERS.with(|h| h.borrow_mut().insert(name.to_ascii_lowercase(), entry));
    BY_FUNCTION.with(|h| h.borrow_mut().clear());
    let builder = FunctionBuilder::new(name, dispatch).returns(DataType::Mixed, false, true);
    let Some(params) = params else {
        return builder.arg(Arg::new("args", DataType::Mixed).is_variadic());
    };
    // As in PHP, a parameter is optional only when every parameter after it is too.
    let required = params
        .iter()
        .rposition(|p| p.default.is_none() && !p.variadic)
        .map_or(0, |last| last + 1);
    let mut builder = builder;
    for param in params {
        let mut arg = Arg::untyped(param.name.as_str());
        if let Some(default) = &param.default {
            arg = arg.default(default.as_str());
        }
        if param.variadic {
            arg = arg.is_variadic();
        }
        if param.by_reference {
            arg = arg.as_ref();
        }
        builder = builder.arg(arg);
    }
    // ext-php-rs takes one off the count for a trailing variadic parameter, which `required` never counts.
    let variadic = params.last().is_some_and(|p| p.variadic);
    builder.required_args(required + usize::from(variadic))
}

/// Refuses a parameter list PHP could not declare: a name that is no PHP variable name or is used twice, or a
/// variadic parameter before the last. These are fixed at compile time, so a mistake is a bug in the area.
fn check_params(function: &str, params: &[Param]) {
    for (i, param) in params.iter().enumerate() {
        let mut chars = param.name.chars();
        let valid = chars
            .next()
            .is_some_and(|c| c == '_' || c.is_ascii_alphabetic() || !c.is_ascii())
            && chars.all(|c| c == '_' || c.is_ascii_alphanumeric() || !c.is_ascii());
        assert!(
            valid,
            "{function}(): `{}` is no PHP parameter name",
            param.name
        );
        assert!(
            !params[..i].iter().any(|p| p.name == param.name),
            "{function}(): parameter ${} is declared twice",
            param.name
        );
        assert!(
            !param.variadic || i + 1 == params.len(),
            "{function}(): only the last parameter can be variadic (${} is not last)",
            param.name
        );
    }
}

/// A PHP function `name` (namespaced names allowed) that takes any arguments and runs `handler`. It declares no
/// parameter names, so named arguments throw; [`function_with_params`] declares them.
pub fn function(
    name: &str,
    handler: impl Fn(&[Value]) -> Result<Value, NativeError> + 'static,
) -> FunctionBuilder<'static> {
    register(name, None, Body::Converted(Rc::new(handler)))
}

/// A PHP function `name` with the parameters `params`, which runs `handler`. Named arguments reach the handler at
/// their parameters' positions, a skipped optional parameter as its default (see the module docs).
pub fn function_with_params(
    name: &str,
    params: &[Param],
    handler: impl Fn(&[Value]) -> Result<Value, NativeError> + 'static,
) -> FunctionBuilder<'static> {
    register(name, Some(params), Body::Converted(Rc::new(handler)))
}

/// A PHP function `name` that takes any arguments and runs `handler` over them unconverted. What it returns goes
/// back to PHP; a value it passed through ([`Args::pass`]) goes back as the very same zval. It declares no parameter
/// names, so named arguments throw; [`raw_function_with_params`] declares them.
pub fn raw_function(
    name: &str,
    handler: impl Fn(&Args<'_>) -> Result<Value, NativeError> + 'static,
) -> FunctionBuilder<'static> {
    register(name, None, Body::Raw(Rc::new(handler)))
}

/// [`raw_function`] with the parameters `params`, as [`function_with_params`] declares them.
pub fn raw_function_with_params(
    name: &str,
    params: &[Param],
    handler: impl Fn(&Args<'_>) -> Result<Value, NativeError> + 'static,
) -> FunctionBuilder<'static> {
    register(name, Some(params), Body::Raw(Rc::new(handler)))
}

/// The arguments of a [`raw_function`] call, as PHP passed them. Each accessor reads one argument; nothing is
/// converted unless asked for.
pub struct Args<'a> {
    ex: &'a ExecuteData,
    count: usize,
}

impl Args<'_> {
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// The `i`th argument's zval, references followed; `None` past the last argument.
    fn slot(&self, i: usize) -> Option<*const zval> {
        if i >= self.count {
            return None;
        }
        // SAFETY: `i < num_args`, so the slot is inside the live frame.
        let zv = unsafe { self.ex.zend_call_arg(i) }?;
        // SAFETY: a live argument slot.
        Some(unsafe { convert::deref(&raw const *zv) })
    }

    /// The `i`th argument converted, for Rust to read (`Value::Null` when it was not passed).
    pub fn value(&self, i: usize) -> Result<Value, NativeError> {
        let Some(zv) = self.slot(i) else {
            return Ok(Value::Null);
        };
        // SAFETY: a live argument slot; the conversion takes its own references.
        unsafe { convert::to_value(zv) }.map_err(|why| {
            NativeError::throw(
                "TypeError",
                format!(
                    "{}(): Argument #{} cannot be passed to Rust: {why}",
                    frame(self.ex).0,
                    i + 1
                ),
            )
        })
    }

    /// The `i`th argument passed through unconverted (`Value::Null` when it was not passed).
    pub fn pass(&self, i: usize) -> Value {
        match self.slot(i) {
            // SAFETY: a live argument slot; the handle takes its own reference.
            Some(zv) => unsafe { convert::pass_through(zv) },
            None => Value::Null,
        }
    }

    /// The `i`th argument as the caller's variable, for a parameter declared [`Param::by_reference`]: a
    /// `Value::Opaque` holding the PHP reference, which [`Value::assign_through`] assigns to and [`Value::read`]
    /// reads. An argument that is no reference (a by-value parameter) comes back as [`Args::pass`] gives it, which
    /// `assign_through` leaves alone; `Value::Null` when it was not passed.
    pub fn reference(&self, i: usize) -> Value {
        if i >= self.count {
            return Value::Null;
        }
        // SAFETY: `i < num_args`, so the slot is inside the live frame.
        match unsafe { self.ex.zend_call_arg(i) } {
            // SAFETY: a live argument slot; the handle takes its own reference to the PHP reference.
            Some(zv) => unsafe { convert::pass_through_slot(&raw const *zv) },
            None => Value::Null,
        }
    }

    /// Every argument from the `i`th on, passed through.
    pub fn pass_from(&self, i: usize) -> Vec<Value> {
        (i..self.count).map(|i| self.pass(i)).collect()
    }

    /// The elements of the `i`th argument, an array, each passed through, in order (empty when it is not an
    /// array). An element that is a PHP reference (`array( &$var )`) stays one, so a callback given it changes the
    /// variable.
    pub fn items(&self, i: usize) -> Vec<Value> {
        let Some(zv) = self.slot(i) else {
            return Vec::new();
        };
        // SAFETY: a live argument slot; an array zval's `arr` is its live table.
        unsafe {
            if u32::from(convert::type_of(zv)) != IS_ARRAY {
                return Vec::new();
            }
            convert::array_values((*zv).value.arr)
                .into_iter()
                .map(|slot| convert::pass_through_slot(slot))
                .collect()
        }
    }

    /// The hash PHP keeps for the `i`th argument, a string; `None` for anything else.
    pub fn string_hash(&self, i: usize) -> Option<u64> {
        // SAFETY: a live argument slot.
        self.slot(i)
            .and_then(|zv| unsafe { convert::string_hash(zv) })
    }

    /// The `i`th argument if it is an integer.
    pub fn int(&self, i: usize) -> Option<i64> {
        let zv = self.slot(i)?;
        // SAFETY: a live argument slot.
        unsafe { (u32::from(convert::type_of(zv)) == IS_LONG).then(|| (*zv).value.lval) }
    }

    /// True when the `i`th argument is `false`.
    pub fn is_false(&self, i: usize) -> bool {
        // SAFETY: a live argument slot.
        self.slot(i)
            .is_some_and(|zv| unsafe { u32::from(convert::type_of(zv)) == IS_FALSE })
    }

    /// The object of an `i`th argument that is `[$object]` (an array of one object, at key 0).
    pub fn single_object(&self, i: usize) -> Option<Value> {
        let zv = self.slot(i)?;
        // SAFETY: a live argument slot; an array zval's `arr` is its live table, whose slot at index 0 is live.
        unsafe {
            if u32::from(convert::type_of(zv)) != IS_ARRAY {
                return None;
            }
            let ht = (*zv).value.arr;
            if (*ht).nNumOfElements != 1 {
                return None;
            }
            let first = zend_hash_index_find(ht, 0);
            if first.is_null() {
                return None;
            }
            let first = convert::deref(first);
            (u32::from(convert::type_of(first)) == IS_OBJECT).then(|| convert::pass_through(first))
        }
    }
}

extern "C" fn dispatch(ex: &mut ExecuteData, retval: &mut Zval) {
    boundary::native_entry(ex, retval, dispatch_body);
}

/// The handler of the called function.
fn entry_of(ex: &ExecuteData) -> Result<Entry, String> {
    let func = ex.func as usize;
    if let Some(entry) = BY_FUNCTION.with(|h| h.borrow().get(&func).cloned()) {
        return Ok(entry);
    }
    let (name, _) = frame(ex);
    let entry = HANDLERS
        .with(|h| h.borrow().get(&name.to_ascii_lowercase()).cloned())
        .ok_or(name)?;
    BY_FUNCTION.with(|h| h.borrow_mut().insert(func, entry.clone()));
    Ok(entry)
}

/// `ZEND_CALL_HAS_EXTRA_NAMED_PARAMS`: the call carries named arguments that matched no declared parameter and went
/// to the variadic one, in `extra_named_params`.
const CALL_HAS_EXTRA_NAMED_PARAMS: u32 = 1 << 27;

/// The first named argument of this call that matched no declared parameter.
fn unmatched_named(ex: &ExecuteData) -> Option<String> {
    // SAFETY: PHP called us with a live frame; the call info is `This`'s type info, and `extra_named_params` is a
    // live array while the flag is set.
    unsafe {
        if ex.This.u1.type_info & CALL_HAS_EXTRA_NAMED_PARAMS == 0
            || ex.extra_named_params.is_null()
        {
            return None;
        }
        Some(convert::first_string_key(ex.extra_named_params).unwrap_or_default())
    }
}

fn dispatch_body(ex: &mut ExecuteData, retval: &mut Zval) {
    let Entry { body, named } = match entry_of(ex) {
        Ok(entry) => entry,
        Err(name) => {
            throw(NativeError::throw(
                "Error",
                format!("{name}() has no native handler"),
            ));
            return;
        }
    };
    if let Some(arg) = unmatched_named(ex) {
        let (name, _) = frame(ex);
        let message = if named {
            // Only a variadic parameter takes unmatched names; anything else the engine refuses before calling us.
            format!("{name}() cannot collect the named argument ${arg} into its variadic parameter")
        } else {
            format!(
                "{name}() declares no parameter names, so it cannot take the named argument ${arg}"
            )
        };
        throw(NativeError::throw("Error", message));
        return;
    }
    let result = match body {
        Body::Raw(handler) => {
            // SAFETY: all members of `This.u2` are the same u32.
            let count = unsafe { ex.This.u2.num_args } as usize;
            handler(&Args { ex, count })
        }
        Body::Converted(handler) => match converted_args(ex) {
            Ok(args) => handler(&args),
            Err(err) => Err(err),
        },
    };
    write_result(ex, retval, result);
}

/// The arguments of a [`function`], converted.
fn converted_args(ex: &ExecuteData) -> Result<Vec<Value>, NativeError> {
    let (name, count) = frame(ex);
    let mut args = Vec::with_capacity(count);
    for i in 0..count {
        // SAFETY: `i < num_args`, so the slot is inside the live frame.
        let Some(zv) = (unsafe { ex.zend_call_arg(i) }) else {
            args.push(Value::Null);
            continue;
        };
        // SAFETY: a live argument slot, dereferenced; the conversion takes its own references.
        match unsafe { convert::to_value(convert::deref(&raw const *zv)) } {
            Ok(value) => args.push(value),
            Err(why) => {
                return Err(NativeError::throw(
                    "TypeError",
                    format!(
                        "{name}(): Argument #{} cannot be passed to Rust: {why}",
                        i + 1
                    ),
                ));
            }
        }
    }
    Ok(args)
}

/// Hands a handler's result (or error) to PHP.
fn write_result(ex: &ExecuteData, retval: &mut Zval, result: Result<Value, NativeError>) {
    match result {
        Ok(value) => {
            let out: *mut zval = retval;
            // SAFETY: the engine set `retval` to null before calling us.
            if unsafe { convert::write_without_engine(out, &value) } {
                return;
            }
            let written = boundary::guard(|| {
                // SAFETY: the engine set `retval` to null before calling us; `value` is owned by this frame.
                unsafe { convert::write_value(out, &value) }
            });
            if let Ok(Err(why)) = written {
                let (name, _) = frame(ex);
                throw(NativeError::throw(
                    "Error",
                    format!("{name}(): the result cannot be returned to PHP: {why}"),
                ));
            }
        }
        Err(err) => throw(err),
    }
}

/// The called function's name and argument count.
fn frame(ex: &ExecuteData) -> (String, usize) {
    // SAFETY: PHP called us with a live frame whose `func` is this function; all members of `This.u2` are the same
    // u32.
    unsafe {
        let func = ex.func;
        let mut name = String::new();
        if !func.is_null() {
            let fname = (*func).common.function_name;
            if !fname.is_null() {
                name = String::from_utf8_lossy(convert::str_bytes(fname)).into_owned();
            }
        }
        (name, ex.This.u2.num_args as usize)
    }
}

fn throw(err: NativeError) {
    let (class, message) = match err {
        NativeError::Throw { class, message } => (class, message),
        NativeError::Rethrow(object) => {
            if let Some(handle) = convert::handle_of(&object) {
                // SAFETY: a live handle; the copy takes its own reference, which the engine takes over.
                let copy = unsafe { convert::ZvalHandle::copy_of(handle.as_ptr()) };
                boundary::rethrow(copy);
            }
            return;
        }
        NativeError::Silent => return,
    };
    if !boundary::can_enter() {
        return;
    }
    let ce = find_class(&class);
    let message = CString::new(message.replace('\0', "\\0")).unwrap_or_default();
    let message_ptr = message.as_ptr();
    let _ = boundary::guard(|| {
        // SAFETY: throwing from inside a native function, with a message owned by the enclosing frame.
        unsafe { zend_throw_exception(ce, message_ptr, 0) };
    });
}

/// A declared class by name (no autoloading), or `\Exception`.
fn find_class(name: &str) -> *mut zend_class_entry {
    let key = name.trim_start_matches('\\').to_ascii_lowercase();
    // SAFETY: a request is open, so the class table is live; it holds class entries as IS_PTR zvals.
    unsafe {
        let table = (*ext_php_rs_executor_globals()).class_table;
        let zv = zend_hash_str_find(table, key.as_ptr().cast(), key.len());
        if zv.is_null() {
            zend_ce_exception
        } else {
            (*zv).value.ce
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declare(params: &[Param]) {
        let _ = function_with_params("ss_unit_probe", params, |_| Ok(Value::Null));
    }

    #[test]
    fn declares_wordpress_shaped_parameters() {
        declare(&[
            Param::required("domain"),
            Param::optional("deprecated", "false"),
            Param::variadic("args"),
        ]);
    }

    #[test]
    #[should_panic(expected = "only the last parameter can be variadic")]
    fn refuses_a_variadic_parameter_before_the_last() {
        declare(&[Param::variadic("args"), Param::required("domain")]);
    }

    #[test]
    #[should_panic(expected = "is declared twice")]
    fn refuses_a_name_used_twice() {
        declare(&[Param::required("domain"), Param::optional("domain", "null")]);
    }

    #[test]
    #[should_panic(expected = "is no PHP parameter name")]
    fn refuses_a_name_with_a_dollar() {
        declare(&[Param::required("$domain")]);
    }

    #[test]
    #[should_panic(expected = "is no PHP parameter name")]
    fn refuses_a_name_starting_with_a_digit() {
        declare(&[Param::required("1st")]);
    }
}
