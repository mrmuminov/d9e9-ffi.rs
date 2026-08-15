use std::env;
use std::path::{Path, PathBuf};

// Only iOS needs a build script: it links the Go c-archive statically,
// because dlopen is not available on iOS. Linux and Android load the
// prebuilt .so at runtime instead.
fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        ios_main();
    }
}

fn ios_main() {
    let target = env::var("TARGET").expect("TARGET is not set by cargo");
    let archive_name = if target.contains("sim") {
        "d9e9_sim_arm64.a"
    } else if target == "aarch64-apple-ios" {
        "d9e9_device_arm64.a"
    } else {
        panic!("unsupported iOS target: {target}");
    };

    let src = find_archive(archive_name).unwrap_or_else(|| {
        panic!(
            "prebuilt iOS archive not found: expected `{archive_name}`\n\
             build it first with `make ios` on macOS (produces build/ios/*.a), or point \
             D9E9_LIB_DIR at a directory containing `{archive_name}`"
        )
    });

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is not set by cargo");
    let lib_path = Path::new(&out_dir).join("libd9e9_ios.a");
    std::fs::copy(&src, &lib_path).expect("failed to copy the iOS archive into OUT_DIR");

    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-env-changed=D9E9_LIB_DIR");
    println!("cargo:rustc-link-search=native={out_dir}");
    println!("cargo:rustc-link-lib=static=d9e9_ios");
}

// Search order: $D9E9_LIB_DIR, then the repo's build/ios/ directory.
fn find_archive(file_name: &str) -> Option<PathBuf> {
    if let Some(dir) = env::var_os("D9E9_LIB_DIR") {
        let candidate = PathBuf::from(dir).join(file_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    let repo_build =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"))
            .join("../../build/ios");
    let candidate = repo_build.join(file_name);
    candidate.is_file().then_some(candidate)
}
