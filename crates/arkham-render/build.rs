//! 链接 libraqm：系统只有运行时 libraqm.so.0（无 -dev 的 .so 符号链接），
//! 在 OUT_DIR 创建符号链接后按常规方式链接。

use std::path::Path;

fn main() {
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
    println!("cargo:rerun-if-changed=build.rs");
}
