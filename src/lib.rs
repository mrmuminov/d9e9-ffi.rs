mod error;
mod ffi;

pub use error::FfiError;

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

pub fn generate(host_name: &str, ext_id: &str) -> Result<String, FfiError> {
    let host = cstr(host_name);
    let ext = cstr(ext_id);
    run(|| unsafe { ffi::Generate(host.as_ptr(), ext.as_ptr()) })
}

pub fn encode(
    host_name: &str,
    ext_id: &str,
    public_key: &str,
    plaintext: &str,
) -> Result<String, FfiError> {
    let host = cstr(host_name);
    let ext = cstr(ext_id);
    let key = cstr(public_key);
    let text = cstr(plaintext);
    run(|| unsafe { ffi::Encode(host.as_ptr(), ext.as_ptr(), key.as_ptr(), text.as_ptr()) })
}

pub fn decode(
    host_name: &str,
    ext_id: &str,
    public_key: &str,
    ciphertext: &str,
) -> Result<String, FfiError> {
    let host = cstr(host_name);
    let ext = cstr(ext_id);
    let key = cstr(public_key);
    let text = cstr(ciphertext);
    run(|| unsafe { ffi::Decode(host.as_ptr(), ext.as_ptr(), key.as_ptr(), text.as_ptr()) })
}

fn cstr(s: &str) -> CString {
    CString::new(s).expect("argument contains a NUL byte")
}

// Runs the raw call, always frees the returned string, and turns an in-band
// "ERROR:<code>:<message>" result into Err.
fn run<F>(f: F) -> Result<String, FfiError>
where
    F: FnOnce() -> *mut c_char,
{
    struct Guard(*mut c_char);
    impl Drop for Guard {
        fn drop(&mut self) {
            unsafe { ffi::FreeMemory(self.0) }
        }
    }

    let raw = f();
    if raw.is_null() {
        return Err(FfiError {
            code: -1,
            message: "null pointer returned by the Go library".to_string(),
        });
    }
    let _guard = Guard(raw);
    let s = unsafe { CStr::from_ptr(raw) }
        .to_string_lossy()
        .into_owned();

    match s.strip_prefix("ERROR:").and_then(|rest| rest.split_once(':')) {
        Some((code, message)) => match code.parse::<i32>() {
            Ok(code) => Err(FfiError {
                code,
                message: message.to_string(),
            }),
            Err(_) => Ok(s),
        },
        None => Ok(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST: &str = "test-host";
    const EXT: &str = "test-ext";

    #[test]
    fn roundtrip_generate_encode_decode() {
        let public_key = generate(HOST, EXT).expect("generate should succeed");
        let plaintext = "hello from rust";
        let ciphertext = encode(HOST, EXT, &public_key, plaintext).expect("encode should succeed");
        let decoded = decode(HOST, EXT, &public_key, &ciphertext).expect("decode should succeed");
        assert_eq!(decoded, plaintext);
    }

    #[test]
    fn empty_ext_id_is_an_error() {
        let err = generate(HOST, "").expect_err("generate should fail");
        assert_ne!(err.code, 0);
        assert!(!err.message.is_empty());
    }
}