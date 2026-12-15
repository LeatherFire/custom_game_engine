fn main() {
    println!("cargo:rerun-if-env-changed=JOLT_LIB");
    let lib = std::env::var("JOLT_LIB").expect("run sh benchmarks/physics/build.sh");
    for name in ["trial", "Jolt"] {
        println!("cargo:rerun-if-changed={lib}/lib{name}.a");
        println!("cargo:rustc-link-search=native={lib}");
        println!("cargo:rustc-link-lib=static={name}");
    }
    println!("cargo:rustc-link-lib=c++");
}
