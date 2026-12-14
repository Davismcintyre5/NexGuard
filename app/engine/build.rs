fn main() {
    // If the 'yara' feature is enabled, we need to tell the linker to link the C++ standard library
    #[cfg(feature = "yara")]
    {
        if cfg!(target_os = "linux") || cfg!(target_os = "macos") {
            println!("cargo:rustc-link-lib=dylib=stdc++");
        } else if cfg!(target_os = "windows") {
            // Windows MSVC links C++ automatically, but we add this for safety
            println!("cargo:rustc-link-lib=dylib=msvcprt");
        }
    }
    
    // Tauri/Rust build info
    println!("cargo:rerun-if-changed=build.rs");
}