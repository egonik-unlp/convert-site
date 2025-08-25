fn main() {
    println!("cargo:warning=HOLA");
    let ld_lib_path = std::env::var("LD_LIBRARY_PATH").unwrap();
    println!("cargo:warning=LD_LIBRARY_PATH = {ld_lib_path}");
}
