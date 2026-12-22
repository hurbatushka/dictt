fn main() {
    link_clang_runtime();
    tauri_build::build()
}

/// GigaAM's Metal code checks the macOS version with `@available`, which calls
/// `__isPlatformVersionAtLeast` from clang's runtime. rustc links without that runtime; Rust's own
/// copy of the function is lost in release builds (LTO), so the link fails there and only there.
fn link_clang_runtime() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let out = std::process::Command::new("clang")
        .arg("--print-resource-dir")
        .output()
        .expect("clang (Xcode command line tools) is needed to build on macOS");
    let dir = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let lib = format!("{dir}/lib/darwin/libclang_rt.osx.a");
    assert!(
        std::path::Path::new(&lib).exists(),
        "clang runtime not found: {lib}"
    );
    println!("cargo:rustc-link-arg={lib}");
}
