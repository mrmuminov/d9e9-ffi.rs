mod error;
mod ffi;

pub use error::D9e9Error;

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

pub fn generate(host_name: impl AsRef<str>, ext_id: impl AsRef<str>) -> Result<String, D9e9Error> {
    let host = cstr(host_name.as_ref()).map_err(D9e9Error::from_ffi)?;
    let ext = cstr(ext_id.as_ref()).map_err(D9e9Error::from_ffi)?;
    run(|raw| unsafe { (raw.generate)(host.as_ptr(), ext.as_ptr()) })
}

pub fn encode(
    host_name: impl AsRef<str>,
    ext_id: impl AsRef<str>,
    public_key: impl AsRef<str>,
    plaintext: impl AsRef<str>,
) -> Result<String, D9e9Error> {
    let host = cstr(host_name.as_ref()).map_err(D9e9Error::from_ffi)?;
    let ext = cstr(ext_id.as_ref()).map_err(D9e9Error::from_ffi)?;
    let key = cstr(public_key.as_ref()).map_err(D9e9Error::from_ffi)?;
    let text = cstr(plaintext.as_ref()).map_err(D9e9Error::from_ffi)?;
    run(|raw| unsafe { (raw.encode)(host.as_ptr(), ext.as_ptr(), key.as_ptr(), text.as_ptr()) })
}

pub fn decode(
    host_name: impl AsRef<str>,
    ext_id: impl AsRef<str>,
    public_key: impl AsRef<str>,
    ciphertext: impl AsRef<str>,
) -> Result<String, D9e9Error> {
    let host = cstr(host_name.as_ref()).map_err(D9e9Error::from_ffi)?;
    let ext = cstr(ext_id.as_ref()).map_err(D9e9Error::from_ffi)?;
    let key = cstr(public_key.as_ref()).map_err(D9e9Error::from_ffi)?;
    let text = cstr(ciphertext.as_ref()).map_err(D9e9Error::from_ffi)?;
    run(|raw| unsafe { (raw.decode)(host.as_ptr(), ext.as_ptr(), key.as_ptr(), text.as_ptr()) })
}

fn cstr(s: &str) -> Result<CString, error::FfiError> {
    CString::new(s).map_err(|_| error::FfiError::InputContainsNul)
}

// Runs the raw call, always frees the returned string, and turns an in-band
// "ERROR:<code>:<message>" result into Err.
fn run<F>(f: F) -> Result<String, D9e9Error>
where
    F: FnOnce(&ffi::Raw) -> *mut c_char,
{
    let raw = ffi::raw().map_err(D9e9Error::from_ffi)?;

    struct Guard {
        ptr: *mut c_char,
        free: ffi::FreeFn,
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            unsafe { (self.free)(self.ptr) }
        }
    }

    let ptr = f(raw);
    if ptr.is_null() {
        return Err(D9e9Error::from_ffi(error::FfiError::NullResponse));
    }
    let guard = Guard {
        ptr,
        free: raw.free_memory,
    };
    let s = unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned();
    drop(guard);

    match s
        .strip_prefix("ERROR:")
        .and_then(|rest| rest.split_once(':'))
    {
        Some((code, message)) => match code.parse::<i32>() {
            Ok(code) => Err(D9e9Error::from_ffi(error::FfiError::InBand {
                code,
                message: message.to_string(),
            })),
            // Malformed error string: report it as an error rather than
            // silently passing it through as a success.
            Err(_) => Err(D9e9Error::from_ffi(error::FfiError::InBand {
                code: -1,
                message: s,
            })),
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
    fn missing_library_is_an_error() {
        let result = unsafe { ffi::load_library("/nonexistent/d9e9/libd9e9.so") };
        let err = match result {
            Ok(_) => panic!("load should fail"),
            Err(e) => e,
        };
        assert!(matches!(err, error::FfiError::LibraryNotFound(_)));
    }

    #[test]
    fn roundtrip_generate_encode_decode() {
        let host = HOST.to_owned();
        let ext_id = EXT.to_owned();
        let public_key = generate(&host, &ext_id).expect("generate should succeed");
        let plaintext = String::from("hello from rust");
        let ciphertext =
            encode(&host, &ext_id, &public_key, &plaintext).expect("encode should succeed");
        let decoded =
            decode(&host, &ext_id, &public_key, &ciphertext).expect("decode should succeed");
        assert_eq!(decoded, plaintext);
    }

    #[test]
    fn empty_ext_id_is_an_error() {
        let err = generate(HOST, "").expect_err("generate should fail");
        assert_eq!(err, D9e9Error::ExternalIdentificationRequired);
    }

    #[test]
    fn every_known_go_error_code_has_a_named_variant() {
        let cases = [
            (1, D9e9Error::General),
            (2, D9e9Error::ShellBuiltinMisuse),
            (64, D9e9Error::CommandLineUsage),
            (65, D9e9Error::DataFormat),
            (66, D9e9Error::InputFileNotFound),
            (69, D9e9Error::PermissionDenied),
            (70, D9e9Error::Internal),
            (74, D9e9Error::Io),
            (75, D9e9Error::Temporary),
            (78, D9e9Error::Configuration),
            (100, D9e9Error::RequiredFieldMissing),
            (101, D9e9Error::TooManyArguments),
            (102, D9e9Error::TooFewArguments),
            (103, D9e9Error::ExternalIdentificationRequired),
            (104, D9e9Error::PublicKeyRequired),
            (105, D9e9Error::ClientVersionUnsupported),
            (106, D9e9Error::TokenNotFound),
            (130, D9e9Error::ConfigurationLoadFailed),
            (131, D9e9Error::InvalidEnvironmentVariable),
            (132, D9e9Error::StandardInputReadFailed),
            (133, D9e9Error::LogFileCreationFailed),
            (134, D9e9Error::InvalidMachineIdentifier),
            (135, D9e9Error::EmptyHardwareIdentifier),
            (136, D9e9Error::TokenFileNotFound),
            (137, D9e9Error::EmptyTokenFile),
            (138, D9e9Error::InvalidTokenFormat),
            (139, D9e9Error::InvalidTokenHash),
            (140, D9e9Error::InvalidDateFormat),
            (141, D9e9Error::SubscriptionExpired),
            (142, D9e9Error::TokenFileWriteFailed),
            (160, D9e9Error::KeyGenerationFailed),
            (163, D9e9Error::IvGenerationFailed),
            (164, D9e9Error::InvalidChecksum),
            (165, D9e9Error::AesDecryptionFailed),
            (166, D9e9Error::HkdfDerivationFailed),
            (167, D9e9Error::DecryptionFailed),
        ];

        for (code, expected) in cases {
            let actual = D9e9Error::from_ffi(error::FfiError::InBand {
                code,
                message: String::new(),
            });
            assert_eq!(actual, expected, "Go error code {code}");
        }

        assert_eq!(
            D9e9Error::from_ffi(error::FfiError::InBand {
                code: 161,
                message: "Cannot decode base64 data".into(),
            }),
            D9e9Error::Base64DecodingFailed,
        );
        assert_eq!(
            D9e9Error::from_ffi(error::FfiError::InBand {
                code: 161,
                message: "Cannot generate shared keys".into(),
            }),
            D9e9Error::KeyExchangeFailed,
        );
        assert_eq!(
            D9e9Error::from_ffi(error::FfiError::InBand {
                code: 162,
                message: "Failed to initialize AES cipher: provider rejected key".into(),
            }),
            D9e9Error::AesInitializationFailed {
                detail: Some("provider rejected key".into()),
            },
        );
    }

    #[test]
    fn nul_byte_in_input_is_invalid() {
        let err = generate("host\0name", EXT).expect_err("NUL byte should be rejected");
        assert_eq!(err, D9e9Error::InputContainsNul);
    }

    #[test]
    fn decode_of_error_prefixed_plaintext_is_reported_as_error() {
        // Documented protocol limitation: the Go side reports errors in-band
        // as "ERROR:<code>:<message>", so decrypted plaintext that starts
        // with that prefix is indistinguishable from an error.
        let public_key = generate(HOST, EXT).expect("generate should succeed");
        let plaintext = "ERROR:123:not-an-error";
        let ciphertext = encode(HOST, EXT, &public_key, plaintext).expect("encode should succeed");
        let err = decode(HOST, EXT, &public_key, &ciphertext)
            .expect_err("decode should report the prefix as an error");
        assert!(matches!(err, D9e9Error::UnknownCode { code: 123, .. }));
    }
}
