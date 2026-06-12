//! 应用状态：工作区 + 渲染管线单例（Mutex 串行化访问）。
//! Pipeline 单例语义对等旧 WorkspaceManager 单例（文本盒缓存跨卡累积）。

use arkham_core::Workspace;
use arkham_render::pipeline::Pipeline;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct AppState {
    pub inner: Mutex<Inner>,
}

pub struct Inner {
    pub workspace: Option<Workspace>,
    pub pipeline: Pipeline,
}

// 安全性论证：Pipeline 内含 FreeType/raqm FFI 裸指针，编译器无法自动推导 Send。
// FreeType 对象无线程局部存储依赖，跨线程"移动"安全；并发访问由外层 Mutex 互斥
// 保证（FT 官方文档要求单 library 多线程使用需外部同步，Mutex 正是该同步）。
unsafe impl Send for Inner {}

impl AppState {
    pub fn new(assets_dir: PathBuf) -> Self {
        Self {
            inner: Mutex::new(Inner {
                workspace: None,
                pipeline: Pipeline::new(&assets_dir),
            }),
        }
    }
}

/// 解析资产目录：打包后用资源目录，开发模式回退仓库 assets/
pub fn resolve_assets_dir(handle: &tauri::AppHandle) -> PathBuf {
    use tauri::Manager;
    if let Ok(dir) = handle.path().resource_dir() {
        let packed = dir.join("assets");
        if packed.join("fonts").is_dir() {
            return packed;
        }
    }
    // 开发模式：CARGO_MANIFEST_DIR/../assets
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets")
}
