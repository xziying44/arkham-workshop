//! arkham-core：工作区管理库（文件树扫描、文件 CRUD、配置与最近项目）。
//!
//! 与渲染引擎（arkham-render）解耦：本库不涉及渲染对等口径，按 Rust 习惯实现，
//! 行为对等旧栈 server.py 的工作区语义（路径越界校验、.card 卡型识别等）。

pub mod arkhamdb;
pub mod config;
pub mod encounter;
pub mod file_tree;
pub mod image_host;
pub mod numbering;
pub mod package;
pub mod recent;
pub mod tts;
pub mod workspace;

pub use file_tree::FileNode;
pub use workspace::Workspace;
