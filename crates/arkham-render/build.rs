//! 链接 libraqm（Pillow raqm 文本布局对等所需），按平台分别处理：
//! - Linux：系统只有运行时 libraqm.so.0（无 -dev 的 .so 符号链接），在 OUT_DIR
//!   创建符号链接后按常规方式链接；运行时经 RPATH 指向 vendor/pillow-libs 里与
//!   golden 同源的 FreeType/harfbuzz（--disable-new-dtags 用 RPATH 而非 RUNPATH）。
//! - macOS：用 Homebrew 安装的 libraqm.dylib；freetype-sys 经 pkg-config 动态链接
//!   同一份 Homebrew freetype（与 libraqm 共用，避免 FT_Face 跨库 ABI 不一致）。
//!   不使用 Linux 的 vendored .so，也不使用 GNU ld 专属的 --disable-new-dtags。
//!   注意：本机 Homebrew FreeType/harfbuzz 版本与 golden 生成环境不同，渲染结果
//!   不保证与 Linux golden 逐像素一致（仅用于本机功能演示/开发）。

use std::path::Path;

fn main() {
    // build 脚本编译为 host，需读 CARGO_CFG_TARGET_OS 取得真实目标平台
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    match target_os.as_str() {
        "macos" => build_macos(),
        _ => build_linux(),
    }
    println!("cargo:rerun-if-changed=build.rs");
}

/// macOS：链接 Homebrew 的 libraqm.dylib
fn build_macos() {
    // Homebrew 库目录：Apple Silicon 为 /opt/homebrew，Intel 为 /usr/local
    let dir = ["/opt/homebrew/lib", "/usr/local/lib"]
        .into_iter()
        .find(|d| Path::new(d).join("libraqm.dylib").exists())
        .unwrap_or_else(|| {
            panic!("未找到 libraqm.dylib，请先执行 `brew install libraqm`");
        });
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=dylib=raqm");
    // 覆盖 @rpath 形式的安装名，使运行时能定位 libraqm 及其 freetype/harfbuzz 依赖
    println!("cargo:rustc-link-arg=-Wl,-rpath,{dir}");
}

/// Linux：链接运行时 libraqm.so.0 + RPATH 指向 golden 同源的 vendored 库
fn build_linux() {
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR 未设置");
    // 常见的多架构库目录
    let candidates = [
        "/lib/x86_64-linux-gnu/libraqm.so.0",
        "/usr/lib/x86_64-linux-gnu/libraqm.so.0",
        "/usr/lib/libraqm.so.0",
    ];
    let target = candidates.iter().find(|p| Path::new(p).exists());
    let Some(target) = target else {
        panic!("未找到 libraqm.so.0（Pillow raqm 文本布局对等所需）");
    };
    let link = Path::new(&out_dir).join("libraqm.so");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(target, &link).expect("创建 libraqm.so 符号链接失败");
    println!("cargo:rustc-link-search=native={out_dir}");
    println!("cargo:rustc-link-lib=dylib=raqm");

    // 运行时优先加载 vendor/pillow-libs 里与 golden 同源的 FreeType 2.14.1 +
    // harfbuzz 12.3.0（取自 Pillow 12.1.1 wheel）。用 RPATH（非 RUNPATH，
    // --disable-new-dtags）使 libraqm.so.0 的依赖解析也走这里。
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let vendor = Path::new(&manifest_dir).join("../../vendor/pillow-libs");
    let vendor = vendor.canonicalize().expect("vendor/pillow-libs 不存在");
    println!("cargo:rustc-link-arg=-Wl,--disable-new-dtags");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", vendor.display());
}
