#[cfg(not(target_os = "ios"))]
use std::env;
use std::ffi::c_char;
#[cfg(not(target_os = "ios"))]
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[cfg(not(target_os = "ios"))]
use libloading::Library;

use crate::error::FfiError;

pub(crate) type GenerateFn = unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_char;
pub(crate) type CryptoFn =
    unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *const c_char) -> *mut c_char;
pub(crate) type FreeFn = unsafe extern "C" fn(*mut c_char);

pub(crate) struct Raw {
    pub(crate) generate: GenerateFn,
    pub(crate) encode: CryptoFn,
    pub(crate) decode: CryptoFn,
    pub(crate) free_memory: FreeFn,
    #[cfg(not(target_os = "ios"))]
    _library: Library,
}

static RAW: OnceLock<Result<Raw, FfiError>> = OnceLock::new();

pub(crate) fn raw() -> Result<&'static Raw, FfiError> {
    RAW.get_or_init(load).as_ref().map_err(FfiError::clone)
}

// Linux and Android: load a prebuilt shared object at runtime via dlopen.
// Search order: $D9E9_LIB_DIR, the local d9e9-ffi build directory, next to
// the executable, then the loader default (LD_LIBRARY_PATH / system
// directories / Android app lib dir).
#[cfg(not(target_os = "ios"))]
fn load() -> Result<Raw, FfiError> {
    let mut errors = Vec::new();

    let mut paths: Vec<PathBuf> = Vec::new();
    if let Some(dir) = env::var_os("D9E9_LIB_DIR") {
        add_library_candidates(&mut paths, Path::new(&dir));
    }
    add_library_candidates(
        &mut paths,
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../build"),
    );
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            add_library_candidates(&mut paths, dir);
        }
    }
    for path in paths {
        if !path.is_file() {
            continue;
        }
        match unsafe { load_library(&path.to_string_lossy()) } {
            Ok(raw) => return Ok(raw),
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }

    match unsafe { load_library("libd9e9.so") } {
        Ok(raw) => Ok(raw),
        Err(default_err) => Err(FfiError::LibraryNotFound(format!(
            "{} (also tried the loader default: {default_err})",
            if errors.is_empty() {
                "no candidate files found".to_string()
            } else {
                errors.join("; ")
            }
        ))),
    }
}

#[cfg(not(target_os = "ios"))]
fn add_library_candidates(paths: &mut Vec<PathBuf>, directory: &Path) {
    paths.extend(library_file_names().iter().map(|name| directory.join(name)));
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const fn library_file_names() -> &'static [&'static str] {
    &["libd9e9.so", "d9e9_linux_amd64.so"]
}

#[cfg(all(target_os = "android", target_arch = "aarch64"))]
const fn library_file_names() -> &'static [&'static str] {
    &["libd9e9.so", "d9e9_android_arm64-v8a.so"]
}

#[cfg(all(target_os = "android", target_arch = "arm"))]
const fn library_file_names() -> &'static [&'static str] {
    &["libd9e9.so", "d9e9_android_armeabi-v7a.so"]
}

#[cfg(all(
    not(target_os = "ios"),
    not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "android", target_arch = "aarch64"),
        all(target_os = "android", target_arch = "arm"),
    )),
))]
const fn library_file_names() -> &'static [&'static str] {
    &["libd9e9.so"]
}

#[cfg(not(target_os = "ios"))]
pub(crate) unsafe fn load_library(path: &str) -> Result<Raw, FfiError> {
    let library = unsafe { Library::new(path) }
        .map_err(|e| FfiError::LibraryNotFound(format!("{path}: {e}")))?;
    let generate = unsafe { library.get::<GenerateFn>(b"Generate\0") }
        .map_err(|e| FfiError::SymbolNotFound(format!("Generate: {e}")))?;
    let encode = unsafe { library.get::<CryptoFn>(b"Encode\0") }
        .map_err(|e| FfiError::SymbolNotFound(format!("Encode: {e}")))?;
    let decode = unsafe { library.get::<CryptoFn>(b"Decode\0") }
        .map_err(|e| FfiError::SymbolNotFound(format!("Decode: {e}")))?;
    let free_memory = unsafe { library.get::<FreeFn>(b"FreeMemory\0") }
        .map_err(|e| FfiError::SymbolNotFound(format!("FreeMemory: {e}")))?;
    let generate: GenerateFn = *generate;
    let encode: CryptoFn = *encode;
    let decode: CryptoFn = *decode;
    let free_memory: FreeFn = *free_memory;

    Ok(Raw {
        generate,
        encode,
        decode,
        free_memory,
        _library: library,
    })
}

// iOS: no dlopen. The Go c-archive is linked statically by build.rs and the
// symbols below resolve at link time, so loading cannot fail.
#[cfg(target_os = "ios")]
mod ios {
    use super::*;

    extern "C" {
        pub(crate) fn Generate(host_name: *const c_char, ext_id: *const c_char) -> *mut c_char;
        pub(crate) fn Encode(
            host_name: *const c_char,
            ext_id: *const c_char,
            pub_key: *const c_char,
            plaintext: *const c_char,
        ) -> *mut c_char;
        pub(crate) fn Decode(
            host_name: *const c_char,
            ext_id: *const c_char,
            pub_key: *const c_char,
            ciphertext: *const c_char,
        ) -> *mut c_char;
        pub(crate) fn FreeMemory(ptr: *mut c_char);
    }
}

#[cfg(target_os = "ios")]
fn load() -> Result<Raw, FfiError> {
    Ok(Raw {
        generate: ios::Generate,
        encode: ios::Encode,
        decode: ios::Decode,
        free_memory: ios::FreeMemory,
    })
}
