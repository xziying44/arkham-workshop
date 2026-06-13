//! 阿卡姆制卡渲染引擎命令行：渲染语料 / SSIM 对比。
//! 这是无人值守验收的唯一入口：render 渲染候选图，compare 出具 report.json。

mod compare_cmd;
mod export_cmd;
mod render_cmd;
mod ssim;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "阿卡姆制卡渲染引擎命令行")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 渲染语料目录中的全部 .card 到输出目录
    Render {
        /// 语料目录（*.card，文件名前三位为卡牌 id）
        #[arg(long)]
        corpus: String,
        /// 资产目录（fonts/images/cardback）
        #[arg(long)]
        assets: String,
        /// 候选图输出目录
        #[arg(long)]
        out: String,
        /// 工作区目录（解析 .card 中 @ 相对图片路径）
        #[arg(long)]
        workspace: Option<String>,
        /// 文本盒缓存种子文件（复刻 golden 生成环境的持久化缓存起点）
        #[arg(long)]
        cache_seed: Option<String>,
    },
    /// 按导出参数渲染 .card 出血成品图（镜像出血导出链验收入口）
    Export {
        /// 语料目录（*.card）
        #[arg(long)]
        corpus: String,
        /// 资产目录
        #[arg(long)]
        assets: String,
        /// 成品输出目录
        #[arg(long)]
        out: String,
        /// 工作区目录
        #[arg(long)]
        workspace: Option<String>,
        /// 文本盒缓存种子文件
        #[arg(long)]
        cache_seed: Option<String>,
        /// 导出参数 JSON（format/size/dpi/bleed/bleed_mode/bleed_model 等）
        #[arg(long, default_value = "{}")]
        params: String,
        /// 仅导出指定卡牌 id 前缀（逗号分隔，如 000,093）
        #[arg(long)]
        only: Option<String>,
    },
    /// 与 golden 逐卡 SSIM 对比，输出 report.json 与差异高亮图
    Compare {
        /// 黄金基准目录（冻结，只读）
        #[arg(long)]
        golden: String,
        /// 候选图目录
        #[arg(long)]
        candidate: String,
        /// 逐卡判定阈值
        #[arg(long, default_value_t = 0.98)]
        threshold: f64,
        /// 机器可读报告输出路径
        #[arg(long)]
        report: String,
        /// 差异高亮图输出目录
        #[arg(long)]
        diff_dir: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Render { corpus, assets, out, workspace, cache_seed } => {
            let code = render_cmd::run(
                &corpus, &assets, &out, workspace.as_deref(), cache_seed.as_deref(),
            )?;
            std::process::exit(code);
        }
        Cmd::Export { corpus, assets, out, workspace, cache_seed, params, only } => {
            let code = export_cmd::run(
                &corpus, &assets, &out, workspace.as_deref(), cache_seed.as_deref(),
                &params, only.as_deref(),
            )?;
            std::process::exit(code);
        }
        Cmd::Compare { golden, candidate, threshold, report, diff_dir } => {
            let code = compare_cmd::run(&golden, &candidate, threshold, &report, &diff_dir)?;
            std::process::exit(code);
        }
    }
}
