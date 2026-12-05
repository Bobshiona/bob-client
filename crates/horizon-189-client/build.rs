//! Build the BSD MediaRemote bridge, embedded in the client executable. The
//! bridge is not linked into Rust: macOS requires an Apple-signed host.
use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=platform/mediaremote");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let root =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("platform/mediaremote");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("BobMediaRemote.dylib");
    let arch = if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64") {
        "arm64"
    } else {
        "x86_64"
    };
    let mut cmd = Command::new("xcrun");
    cmd.args([
        "clang",
        "-dynamiclib",
        "-fobjc-arc",
        "-fvisibility=default",
        "-O2",
        "-arch",
        arch,
        "-mmacosx-version-min=12.0",
    ])
    .arg("-I")
    .arg(root.join("include"))
    .arg("-I")
    .arg(root.join("src"));
    for dir in ["adapter", "private", "utility"] {
        let mut files: Vec<_> = std::fs::read_dir(root.join("src").join(dir))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "m"))
            .collect();
        files.sort();
        cmd.args(files);
    }
    let status = cmd
        .args([
            "-framework",
            "Foundation",
            "-framework",
            "AppKit",
            "-framework",
            "UniformTypeIdentifiers",
            "-o",
        ])
        .arg(&out)
        .status()
        .expect("macOS compiler");
    assert!(status.success(), "MediaRemote bridge did not build");
}
