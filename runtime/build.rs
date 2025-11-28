fn main() {
    println!(
        "cargo:rustc-env=COMPONENT_EXAMPLE_PATH={}",
        std::env::var("CARGO_CDYLIB_FILE_COMPONENT_EXAMPLE").unwrap()
    );
}
