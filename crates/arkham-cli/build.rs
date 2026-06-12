//! 运行时优先加载 vendor/pillow-libs 里与 golden 同源的 FreeType + harfbuzz
//! （取自 Pillow 12.1.1 wheel）。rustc-link-arg 不跨 crate 传播，
//! arkham-render 的 RPATH 配置对本 bin 无效，必须在此重复设置；
//! 否则 cli 回落系统 FreeType/HarfBuzz，'tt' 连字与重音字形出现像素级偏差。
use std::path::Path;

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let vendor = Path::new(&manifest_dir).join("../../vendor/pillow-libs");
    let vendor = vendor.canonicalize().expect("vendor/pillow-libs 不存在");
    println!("cargo:rustc-link-arg=-Wl,--disable-new-dtags");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", vendor.display());
    println!("cargo:rerun-if-changed=build.rs");
}
