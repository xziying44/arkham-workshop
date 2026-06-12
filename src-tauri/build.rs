//! Tauri 构建脚本 + vendor 字体库 RPATH。
//! rustc-link-arg 不跨 crate 传播（见 crates/arkham-cli/build.rs 同款配置）：
//! 本 bin 必须自带 RPATH，否则回落系统 FreeType/HarfBuzz，
//! 'tt' 连字与重音字形出现像素级偏差，破坏渲染对等。
use std::path::Path;

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let vendor = Path::new(&manifest_dir).join("../vendor/pillow-libs");
    let vendor = vendor.canonicalize().expect("vendor/pillow-libs 不存在");
    println!("cargo:rustc-link-arg=-Wl,--disable-new-dtags");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", vendor.display());
    tauri_build::build()
}
