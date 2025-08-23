fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    println!("cargo:warning=TARGET={target}");
    let path = std::env::current_dir().unwrap();
    println!("cargo:warning=HOLAAAA corri. {path:?}");
    if target.contains("wasm32") {
        return;
    }

    let command = std::process::Command::new("zig")
        .args(["build"])
        .current_dir("./convert-songs/")
        .status()
        .expect("Problems creating zig process");
    if !command.success() {
        panic!("Problemas con la compilacion del modulo en zig")
    }

    use std::env;
    use std::fs;
    use std::path::PathBuf;

    // Get the output directory for the final executable
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    // This will be something like target/debug/build/convert-main-c12345/out
    // We want to get to target/debug/
    let profile = env::var("PROFILE").unwrap();
    let target_dir = out_dir.ancestors().nth(4).unwrap().join(profile);

    // Define the source and destination for our .so file
    let lib_source = PathBuf::from("./convert-songs/zig-out/lib/libconvert-rs.so");
    let lib_dest = target_dir.join("libconvert-rs.so");

    // Copy the file
    if lib_source.exists() {
        fs::copy(&lib_source, &lib_dest).expect("Failed to copy .so file");
        println!(
            "cargo:warning=Copied {} to {}",
            lib_source.display(),
            lib_dest.display()
        );
    }
    println!("cargo:rerun-if-changed=./convert-songs/build.zig");
    println!("cargo:rerun-if-changed=./convert-songs/src/root.zig");
    println!("cargo:rerun-if-changed=./convert-songs/src/main.zig");
    println!("cargo:rustc-link-search=./convert-songs/zig-out/lib/");
    println!("cargo:rustc-link-arg=-Wl,-rpath=./convert-songs/zig-out/lib/");
    println!("cargo:rustc-link-lib=dylib=convert-rs");
}
