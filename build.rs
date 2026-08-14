use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is not set by cargo");
    // The Go module root is two levels above the crate dir (rust/d9e9).
    let go_root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"))
        .join("../..");

    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else if cfg!(target_os = "windows") {
        "dll"
    } else {
        "so"
    };
    let lib_path = Path::new(&out_dir).join(format!("libd9e9.{ext}"));

    let status = Command::new("go")
        .env("CGO_ENABLED", "1")
        .args(["build", "-buildmode=c-shared", "-o"])
        .arg(&lib_path)
        .arg(&go_root)
        .status()
        .unwrap_or_else(|e| {
            panic!(
                "failed to run the Go toolchain: {e}\n\
                 building d9e9 needs Go (https://go.dev/dl) because the Rust library \
                 wraps a Go c-shared library"
            )
        });
    assert!(status.success(), "`go build -buildmode=c-shared` failed");

    println!("cargo:rustc-link-search=native={out_dir}");
    println!("cargo:rustc-link-lib=d9e9");

    rerun_if_changed(&go_root.join("main.go"));
    for dir in ["cmd", "internal", "pkg"] {
        rerun_if_changed(&go_root.join(dir));
    }
}

fn rerun_if_changed(path: &Path) {
    let Ok(entries) = std::fs::read_dir(path) else {
        println!("cargo:rerun-if-changed={}", path.display());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rerun_if_changed(&path);
        } else {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}