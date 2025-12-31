fn main() {
    // Tell rustc where to find libimpeller.so
    let lib_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/third_party/flutter/engine/src/out/host_debug"
    );
    println!("cargo:rustc-link-search=native={}", lib_path);
    println!("cargo:rustc-link-lib=dylib=impeller");
    
    // Re-run if libimpeller changes
    println!("cargo:rerun-if-changed={}/libimpeller.so", lib_path);
    
    // Set rpath so the binary can find libimpeller.so at runtime
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_path);
}
