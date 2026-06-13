//! 运行时优先加载与 golden 同源的 FreeType + harfbuzz。rustc-link-arg 不跨 crate
//! 传播，arkham-render 的 RPATH 配置对本 bin 无效，必须在此重复设置；
//! 否则 cli 回落系统 FreeType/HarfBuzz，'tt' 连字与重音字形出现像素级偏差。
//! - Linux：RPATH 指向 vendor/pillow-libs（取自 Pillow 12.1.1 wheel）。
//! - macOS：libraqm/freetype 由 Homebrew 提供，RPATH 指向其库目录。
use std::path::Path;

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "macos" {
        // macOS：加 Homebrew 库目录 RPATH，运行时定位 libraqm/freetype/harfbuzz
        for dir in ["/opt/homebrew/lib", "/usr/local/lib"] {
            if Path::new(dir).exists() {
                println!("cargo:rustc-link-arg=-Wl,-rpath,{dir}");
                break;
            }
        }
    } else {
        // Linux：RPATH 指向 vendor/pillow-libs（--disable-new-dtags 用 RPATH 而非 RUNPATH）
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let vendor = Path::new(&manifest_dir).join("../../vendor/pillow-libs");
        let vendor = vendor.canonicalize().expect("vendor/pillow-libs 不存在");
        println!("cargo:rustc-link-arg=-Wl,--disable-new-dtags");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", vendor.display());
    }
    println!("cargo:rerun-if-changed=build.rs");
}
