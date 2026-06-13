//! arkham-render：阿卡姆制卡渲染引擎
//!
//! 旧 Python/Pillow 引擎的 Rust 复刻。算法数值逻辑逐行照抄旧实现
//! （含 magic number 与取整方式——它们就是兼容性本身），代码结构按
//! 职责重组为以下模块。渲染对等契约：render-parity-fixtures 语料
//! 154 张逐卡 SSIM ≥ 0.98。

pub mod card;
pub mod card_types;
pub mod compose;
pub mod effects;
pub mod export;
pub mod jpeg;
pub mod json;
pub mod layout;
pub mod parser;
pub mod pipeline;
pub mod raster;
pub mod resources;
pub mod rich_text;
