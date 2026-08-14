use std::os::raw::c_char;

// Mirrors the exported C API in main.go.
unsafe extern "C" {
    pub(crate) fn Generate(hostName: *const c_char, extID: *const c_char) -> *mut c_char;
    pub(crate) fn Encode(
        hostName: *const c_char,
        extID: *const c_char,
        pubKey: *const c_char,
        plaintext: *const c_char,
    ) -> *mut c_char;
    pub(crate) fn Decode(
        hostName: *const c_char,
        extID: *const c_char,
        pubKey: *const c_char,
        ciphertext: *const c_char,
    ) -> *mut c_char;
    pub(crate) fn FreeMemory(str: *mut c_char);
}