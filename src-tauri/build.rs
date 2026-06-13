//! Tauri 构建脚本 + 字体库 RPATH。
//! rustc-link-arg 不跨 crate 传播（见 crates/arkham-cli/build.rs 同款配置）：
//! 本 bin 必须自带 RPATH，否则回落系统 FreeType/HarfBuzz，
//! 'tt' 连字与重音字形出现像素级偏差，破坏渲染对等。
//! - Linux：RPATH 指向 vendor/pillow-libs 里与 golden 同源的 FreeType/HarfBuzz。
//! - macOS：libraqm/freetype 由 Homebrew 提供，RPATH 指向其库目录（渲染不保证
//!   与 Linux golden 逐像素一致，仅用于本机功能演示）。
use std::path::Path;

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "macos" {
        link_macos();
    } else {
        link_linux("../vendor/pillow-libs");
    }
    tauri_build::build()
}

/// macOS：加 Homebrew 库目录 RPATH，运行时定位 libraqm/freetype/harfbuzz
fn link_macos() {
    for dir in ["/opt/homebrew/lib", "/usr/local/lib"] {
        if Path::new(dir).exists() {
            println!("cargo:rustc-link-arg=-Wl,-rpath,{dir}");
            break;
        }
    }
}

/// Linux：RPATH 指向 vendor/pillow-libs（--disable-new-dtags 用 RPATH 而非 RUNPATH）
fn link_linux(rel_vendor: &str) {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let vendor = Path::new(&manifest_dir).join(rel_vendor);
    let vendor = vendor.canonicalize().expect("vendor/pillow-libs 不存在");
    println!("cargo:rustc-link-arg=-Wl,--disable-new-dtags");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", vendor.display());
}
