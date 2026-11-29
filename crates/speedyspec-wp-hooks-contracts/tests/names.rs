//! Hook names and priorities are PHP array keys, hashed as PHP hashes them.

use speedyspec_wp_hooks_contracts::{ArrayKey, HookKey, HookName, HookValue, php_string_hash};

fn k(s: &str) -> ArrayKey {
    ArrayKey::from_str_key(s)
}

#[test]
fn string_keys_follow_php() {
    assert_eq!(k("5"), ArrayKey::Int(5));
    assert_eq!(k("-5"), ArrayKey::Int(-5));
    assert_eq!(k("05"), ArrayKey::Str("05".into()));
    assert_eq!(k("-0"), ArrayKey::Str("-0".into()));
    assert_eq!(k(" 7"), ArrayKey::Str(" 7".into()));
    assert_eq!(
        k("9223372036854775808"),
        ArrayKey::Str("9223372036854775808".into())
    );
    assert_eq!(k("-9223372036854775808"), ArrayKey::Int(i64::MIN));
    assert_eq!(
        ArrayKey::from_value(&HookValue::Float(1.5)).unwrap(),
        ArrayKey::Int(1)
    );
    assert_eq!(
        ArrayKey::from_value(&HookValue::Null).unwrap(),
        ArrayKey::Str(String::new())
    );
    assert_eq!(
        ArrayKey::from_value(&HookValue::Bool(true)).unwrap(),
        ArrayKey::Int(1)
    );
}

#[test]
fn hook_keys_hash_as_php_does() {
    // zend_inline_hash_func(""), as PHP 8 computes it on 64-bit. That Rust-made keys find hooks PHP names (and
    // the other way round) is shown end to end by the PHP tests.
    assert_eq!(php_string_hash(b""), 5381 | 0x8000_0000_0000_0000);
    assert_eq!(
        php_string_hash(b"a"),
        (5381 * 33 + 97) | 0x8000_0000_0000_0000
    );
    assert_eq!(HookKey::new(ArrayKey::Int(7)).hash(), 7);
    assert_eq!(
        HookKey::new(k("init")),
        HookKey::prehashed(k("init"), php_string_hash(b"init"))
    );
    assert!(HookName::new(HookValue::Array(Vec::new())).key().is_err());
}

/// `"\u{e9}"`'s bytes (0xC3 0xA9) as C's `char` adds them: signed on x86_64 and Apple arm64, unsigned on Linux arm64.
#[cfg(any(
    target_arch = "x86_64",
    all(
        target_arch = "aarch64",
        any(target_vendor = "apple", target_os = "linux")
    )
))]
#[test]
fn non_ascii_bytes_hash_as_php_does() {
    const HIGH: u64 = 0x8000_0000_0000_0000;
    let as_char: [i64; 2] = if cfg!(all(target_arch = "aarch64", target_os = "linux")) {
        [0xc3, 0xa9]
    } else {
        [0xc3 - 256, 0xa9 - 256]
    };
    let step = |hash: u64, byte: i64| hash.wrapping_mul(33).wrapping_add(byte as u64);
    // The bytes left over after the 8-byte blocks are always `char`s.
    let tail = as_char.into_iter().chain([0x78]).fold(5381, step);
    assert_eq!(php_string_hash("\u{e9}x".as_bytes()), tail | HIGH);
    // In a whole block they are `char`s too, except on aarch64, where PHP reads the block unsigned.
    let in_block = if cfg!(target_arch = "aarch64") {
        [0xc3, 0xa9]
    } else {
        as_char
    };
    let block = in_block.into_iter().chain([0x61; 6]).fold(5381, step);
    assert_eq!(php_string_hash("\u{e9}aaaaaa".as_bytes()), block | HIGH);
}
