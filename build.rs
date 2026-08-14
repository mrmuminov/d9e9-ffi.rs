use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is not set by cargo");

    let file_name = lib_file_name();
    let src = find_lib(&file_name).unwrap_or_else(|| {
        panic!(
            "prebuilt d9e9 library not found: expected `{file_name}`\n\
             point D9E9_LIB_DIR at a directory containing it, put it next to the \
             executable being built, or install `libd9e9.so` into a system library \
             directory (see `make build` for how to produce it)"
        )
    });

    let ext = lib_ext();
    let lib_path = Path::new(&out_dir).join(format!("libd9e9.{ext}"));
    std::fs::copy(&src, &lib_path).expect("failed to copy the d9e9 library into OUT_DIR");

    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rustc-link-search=native={out_dir}");
    println!("cargo:rustc-link-lib=d9e9");
    if !cfg!(target_os = "windows") {
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
    }
}

fn lib_file_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "d9e9_windows_amd64.dll"
    } else if cfg!(target_os = "macos") {
        "d9e9_darwin_amd64.dylib"
    } else {
        "d9e9_linux_amd64.so"
    }
}

fn lib_ext() -> &'static str {
    if cfg!(target_os = "windows") {
        "dll"
    } else if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    }
}

// Search order:
//   1. $D9E9_LIB_DIR
//   2. next to the execution binary (when building this package's own
//      binaries/examples/tests)
//   3. system library directories (via ldconfig cache, then standard dirs)
fn find_lib(file_name: &str) -> Option<PathBuf> {
    if let Some(dir) = env::var_os("D9E9_LIB_DIR") {
        let candidate = PathBuf::from(dir).join(file_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    for (key, value) in env::vars() {
        if key.starts_with("CARGO_BIN_EXE_") {
            if let Some(bin_dir) = Path::new(&value).parent() {
                for name in [file_name, &format!("libd9e9.{}", lib_ext())] {
                    let candidate = bin_dir.join(name);
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
            }
        }
    }

    if let Some(path) = ldconfig_lookup() {
        return Some(path);
    }

    let sys_name = format!("libd9e9.{}", lib_ext());
    for dir in system_lib_dirs() {
        let candidate = Path::new(dir).join(&sys_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

// Looks up libd9e9.so in the dynamic linker cache. The cache knows every
// library directory the OS considers standard, whatever the distro.
fn ldconfig_lookup() -> Option<PathBuf> {
    let output = Command::new("ldconfig").arg("-p").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    stdout.lines().find_map(|line| {
        let path = line.split("=> ").nth(1)?.trim();
        let name = Path::new(path).file_name()?.to_str()?;
        (name == "libd9e9.so").then(|| PathBuf::from(path))
    })
}

fn system_lib_dirs() -> Vec<&'static str> {
    if cfg!(target_os = "windows") {
        vec![]
    } else if cfg!(target_os = "macos") {
        vec!["/usr/local/lib", "/opt/homebrew/lib", "/usr/lib"]
    } else {
        vec![
            "/lib",
            "/usr/lib",
            "/usr/local/lib",
            "/lib/x86_64-linux-gnu",
            "/usr/lib/x86_64-linux-gnu",
            "/lib64",
            "/usr/lib64",
        ]
    }
}