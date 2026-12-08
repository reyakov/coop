fn main() {
    // ONNX Runtime's CoreML objects call clang's availability helper, which release LTO drops from std.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg-bins=-fapple-link-rtlib");
    }
}
