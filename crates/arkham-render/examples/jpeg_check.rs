//! 临时：对比 image crate 解码与 PIL 解码
fn main() {
    let raw = std::fs::read("/tmp/raw_112.bin").unwrap();
    let img = image::load_from_memory(&raw).unwrap().to_rgb8();
    img.save("/tmp/rust_decode_112.png").unwrap();
    println!("{}x{}", img.width(), img.height());
}
