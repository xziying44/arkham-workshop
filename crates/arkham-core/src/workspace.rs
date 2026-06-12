//! 工作区：根目录持有 + 相对路径解析（越界校验）+ 文件 CRUD。

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

/// 文件元信息（对等旧 /api/file-info 返回字段）
#[derive(Debug, serde::Serialize)]
pub struct FileInfo {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    /// 修改时间（UNIX 秒）
    pub modified: Option<u64>,
}

pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    /// 打开工作区：目录必须存在
    pub fn open(dir: &Path) -> Result<Self> {
        let root = dir
            .canonicalize()
            .with_context(|| format!("工作区目录不存在或不可访问: {}", dir.display()))?;
        if !root.is_dir() {
            bail!("工作区路径不是目录: {}", root.display());
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 解析相对路径并校验仍在工作区内（防越界，对等旧 server.py 路径校验）。
    /// 目标可以尚不存在（创建场景）——校验已存在的最深父目录。
    pub fn resolve(&self, rel: &str) -> Result<PathBuf> {
        let rel_path = Path::new(rel);
        if rel_path.is_absolute() {
            bail!("仅允许工作区内相对路径: {rel}");
        }
        let joined = self.root.join(rel_path);
        // 已存在 → 直接 canonicalize 校验；不存在 → 校验其最深存在的祖先
        let check = if joined.exists() {
            joined.canonicalize()?
        } else {
            let mut anc = joined.clone();
            while !anc.exists() {
                anc = match anc.parent() {
                    Some(p) => p.to_path_buf(),
                    None => bail!("路径非法: {rel}"),
                };
            }
            // 祖先实际位置 + 未存在的尾部（尾部不得含 ..）
            if rel_path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                bail!("路径越界: {rel}");
            }
            anc.canonicalize()?
        };
        if !check.starts_with(&self.root) {
            bail!("路径越界: {rel}");
        }
        Ok(joined)
    }

    pub fn create_directory(&self, parent: &str, name: &str) -> Result<()> {
        validate_name(name)?;
        let dir = self.resolve(parent)?.join(name);
        if dir.exists() {
            bail!("目录已存在: {name}");
        }
        std::fs::create_dir_all(&dir)?;
        Ok(())
    }

    pub fn create_file(&self, parent: &str, name: &str, content: &str) -> Result<()> {
        validate_name(name)?;
        let file = self.resolve(parent)?.join(name);
        if file.exists() {
            bail!("文件已存在: {name}");
        }
        if let Some(p) = file.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(&file, content)?;
        Ok(())
    }

    pub fn rename(&self, old_rel: &str, new_name: &str) -> Result<()> {
        validate_name(new_name)?;
        let old = self.resolve(old_rel)?;
        if !old.exists() {
            bail!("源路径不存在: {old_rel}");
        }
        let new = old
            .parent()
            .context("源路径无父目录")?
            .join(new_name);
        if new.exists() {
            bail!("目标名称已存在: {new_name}");
        }
        std::fs::rename(&old, &new)?;
        Ok(())
    }

    pub fn delete(&self, rel: &str) -> Result<()> {
        let path = self.resolve(rel)?;
        if path == self.root {
            bail!("禁止删除工作区根目录");
        }
        if !path.exists() {
            bail!("路径不存在: {rel}");
        }
        if path.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
        Ok(())
    }

    pub fn read_to_string(&self, rel: &str) -> Result<String> {
        let path = self.resolve(rel)?;
        std::fs::read_to_string(&path).with_context(|| format!("读取文件失败: {rel}"))
    }

    pub fn write_string(&self, rel: &str, content: &str) -> Result<()> {
        let path = self.resolve(rel)?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(&path, content).with_context(|| format!("写入文件失败: {rel}"))
    }

    pub fn read_bytes(&self, rel: &str) -> Result<Vec<u8>> {
        let path = self.resolve(rel)?;
        std::fs::read(&path).with_context(|| format!("读取文件失败: {rel}"))
    }

    pub fn file_info(&self, rel: &str) -> Result<FileInfo> {
        let path = self.resolve(rel)?;
        let meta = std::fs::metadata(&path).with_context(|| format!("路径不存在: {rel}"))?;
        Ok(FileInfo {
            name: path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path: rel.to_string(),
            is_dir: meta.is_dir(),
            size: meta.len(),
            modified: meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs()),
        })
    }
}

/// 名称校验：非空、不含路径分隔符与 ..
fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("名称不能为空");
    }
    if name.contains('/') || name.contains('\\') || name == ".." || name == "." {
        bail!("名称含非法字符: {name}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Workspace) {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir(tmp.path().join("sub")).unwrap();
        std::fs::write(tmp.path().join("sub/x.card"), "{\"type\":\"技能卡\"}").unwrap();
        let ws = Workspace::open(tmp.path()).unwrap();
        (tmp, ws)
    }

    #[test]
    fn resolve_拒绝越界与绝对路径() {
        let (_tmp, ws) = setup();
        assert!(ws.resolve("../escape").is_err());
        assert!(ws.resolve("/etc/passwd").is_err());
        assert!(ws.resolve("sub/../../escape").is_err());
        assert!(ws.resolve("sub/x.card").is_ok());
        // 尚不存在的合法目标允许（创建场景）
        assert!(ws.resolve("sub/new.card").is_ok());
    }

    #[test]
    fn 文件crud全流程() {
        let (_tmp, ws) = setup();
        ws.create_directory("", "d1").unwrap();
        ws.create_file("d1", "a.card", "{}").unwrap();
        assert!(ws.create_file("d1", "a.card", "{}").is_err()); // 重复创建
        assert_eq!(ws.read_to_string("d1/a.card").unwrap(), "{}");
        ws.write_string("d1/a.card", "{\"x\":1}").unwrap();
        ws.rename("d1/a.card", "b.card").unwrap();
        assert!(ws.rename("d1/b.card", "../bad").is_err()); // 非法名
        let info = ws.file_info("d1/b.card").unwrap();
        assert!(!info.is_dir);
        assert_eq!(info.size, 7);
        ws.delete("d1").unwrap();
        assert!(ws.read_to_string("d1/b.card").is_err());
        assert!(ws.delete("").is_err()); // 根目录禁删
    }
}
