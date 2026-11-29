use std::path::Path;

fn main() {
    let mut root = Path::new("../../README.md");
    if !root.exists() {
        root = Path::new("../README.md");
    }
    if !root.exists() {
        root = Path::new("README.md");
    }
    println!("cargo:rerun-if-changed={}", root.display());
    std::fs::copy(
        root,
        Path::new(&format!(
            "{}/README.md",
            std::env::var("OUT_DIR").expect("OUT_DIR not set")
        )),
    )
    .expect("Failed to copy README.md");
}
