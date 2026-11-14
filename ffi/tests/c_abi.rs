//! The exported C functions, called as a C caller would: C strings in, a heap string out, freed once.

use registry_ffi::{lpr_call, lpr_free};
use std::ffi::{CStr, CString, c_char};
use std::ptr;
use std::sync::Once;

fn env() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let d = tempfile::tempdir().expect("tempdir").keep();
        // SAFETY: runs once, before any test body reads the environment.
        unsafe {
            std::env::set_var("XDG_CONFIG_HOME", d.join("config"));
            std::env::set_var("XDG_CACHE_HOME", d.join("cache"));
        }
    });
}

/// Call through the ABI and free the reply.
fn ffi(method: Option<&str>, json: Option<&str>) -> String {
    env();
    let (m, j) = (
        method.map(|s| CString::new(s).unwrap()),
        json.map(|s| CString::new(s).unwrap()),
    );
    let p = |c: &Option<CString>| c.as_ref().map_or(ptr::null(), |c| c.as_ptr());
    // SAFETY: both pointers are null or valid C strings that outlive the call; the reply is freed once.
    unsafe {
        let r = lpr_call(p(&m), p(&j));
        assert!(!r.is_null());
        let s = CStr::from_ptr(r).to_str().unwrap().to_owned();
        lpr_free(r);
        s
    }
}

#[test]
fn config_methods_through_the_abi() {
    let r = ffi(Some("getConfig"), None);
    assert!(r.starts_with('{') && r.contains("sequencer_url"), "{r}");
    let r = ffi(Some("setConfig"), Some(r#"{"allow_git":true}"#));
    assert!(r.contains(r#""allow_git":true"#), "{r}");
}

#[test]
fn every_method_name_is_routed_and_answers_a_string() {
    for m in registry_ffi::METHODS {
        // empty arguments: each reply is JSON or an "error: " string, never a crash or a null
        let r = ffi(Some(m), Some("{}"));
        assert!(r.starts_with('{') || r.starts_with("error: "), "{m}: {r}");
        assert!(!r.contains("unknown method"), "{m} is not routed");
    }
}

#[test]
fn bad_method_null_and_bad_input() {
    assert_eq!(
        ffi(Some("nope"), Some("{}")),
        "error: unknown method `nope`"
    );
    assert_eq!(ffi(None, Some("{}")), "error: method is null");
    assert!(ffi(Some("getConfig"), Some("{")).starts_with("error: bad JSON"));
    // invalid UTF-8 in the arguments
    let bad: [c_char; 3] = [0xC3u8 as c_char, 0x28, 0];
    let m = CString::new("getConfig").unwrap();
    // SAFETY: valid NUL-terminated byte strings; the reply is freed once.
    let s = unsafe {
        let r = lpr_call(m.as_ptr(), bad.as_ptr());
        let s = CStr::from_ptr(r).to_str().unwrap().to_owned();
        lpr_free(r);
        s
    };
    assert_eq!(s, "error: arguments must be UTF-8");
    // freeing null is a no-op
    // SAFETY: documented as accepted.
    unsafe { lpr_free(ptr::null_mut()) };
}
