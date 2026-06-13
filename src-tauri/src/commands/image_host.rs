//! GitHub 图床命令（接口 + mock）。
//!
//! 约束：当前无人值守构建**禁止真实调用外部服务**，因此命令注入
//! [`MockGitHubTransport`]——模拟 GitHub 应答，不发起任何网络请求，响应统一带
//! `mock: true` 标记。后续接入真实图床时，仅需用实现 `ImageHostTransport` 的真实
//! 传输替换此处的 transport，命令与前端无需改动。

use arkham_core::image_host::{GitHubImageHost, ImageHostTransport, TransportResponse};
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

/// 模拟 GitHub 传输：登录恒成功、无文件名冲突、上传恒成功并据 URL 合成直链
struct MockGitHubTransport {
    branch: String,
}

impl ImageHostTransport for MockGitHubTransport {
    fn get(&self, url: &str, _t: &str, _q: &[(&str, &str)]) -> Result<TransportResponse, String> {
        if url.ends_with("/user") {
            return Ok(TransportResponse {
                status: 200,
                body: json!({ "login": "mock-user" }).to_string(),
            });
        }
        if url.contains("/contents/") {
            // 模拟文件不存在（无冲突）
            return Ok(TransportResponse { status: 404, body: "not found".into() });
        }
        // 仓库根：可达
        Ok(TransportResponse { status: 200, body: "{}".into() })
    }

    fn put_json(&self, url: &str, _t: &str, _b: &Value) -> Result<TransportResponse, String> {
        // 据 contents API URL 合成 raw 直链：
        // .../repos/{owner}/{repo}/contents/{path} → raw.githubusercontent.com/{owner}/{repo}/{branch}/{path}
        let download_url = url
            .split("/repos/")
            .nth(1)
            .and_then(|rest| rest.split_once("/contents/"))
            .map(|(repo, path)| {
                let path = path.split('?').next().unwrap_or(path);
                format!("https://raw.githubusercontent.com/{repo}/{}/{path}", self.branch)
            })
            .unwrap_or_else(|| "https://raw.githubusercontent.com/mock/mock/main/images/mock.png".into());
        Ok(TransportResponse {
            status: 201,
            body: json!({ "content": { "download_url": download_url } }).to_string(),
        })
    }
}

/// 登录并返回状态（mock：任意 token 均成功）
#[tauri::command]
pub fn github_image_login(token: String) -> Result<Value, String> {
    let transport = MockGitHubTransport { branch: "main".into() };
    let mut host = GitHubImageHost::new();
    host.silent_login(&transport, &token);
    Ok(with_mock_flag(host.get_status()))
}

/// 图床连通性检测（mock：返回可达）
#[tauri::command]
pub fn github_image_check(token: String, repo: String, branch: String) -> Result<Value, String> {
    let transport = MockGitHubTransport { branch: branch.clone() };
    let mut host = GitHubImageHost::new();
    host.silent_login(&transport, &token);
    let (reachable, status) = host.check(&transport, &repo, &branch);
    Ok(with_mock_flag(json!({ "reachable": reachable, "status": status })))
}

/// 上传图片（mock：读取本地文件取扩展名，返回合成直链，不真正上传）
#[tauri::command]
pub fn github_upload_image(
    token: String,
    image_path: String,
    repo: String,
    branch: String,
    folder: Option<String>,
) -> Result<Value, String> {
    let folder = folder.unwrap_or_else(|| "images".to_string());
    let bytes = std::fs::read(&image_path).map_err(|e| format!("读取图片失败: {e}"))?;
    let ext = std::path::Path::new(&image_path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();

    let transport = MockGitHubTransport { branch: branch.clone() };
    let mut host = GitHubImageHost::new();
    host.silent_login(&transport, &token);

    let (uuid1, uuid2) = (uuid_hex(), uuid_hex());
    let url = host.upload_image(
        &transport, &bytes, &ext, &repo, &branch, &folder, &uuid1, &uuid2,
    )?;
    Ok(with_mock_flag(json!({ "download_url": url })))
}

/// 给响应附加 mock 标记，便于前端提示“模拟模式”
fn with_mock_flag(mut v: Value) -> Value {
    if let Some(obj) = v.as_object_mut() {
        obj.insert("mock".into(), json!(true));
    }
    v
}

/// 生成 32 位十六进制（对等 uuid4().hex）
fn uuid_hex() -> String {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E3779B97F4A7C15)
        | 1;
    let mut x = seed;
    const HEX: &[u8] = b"0123456789abcdef";
    (0..32)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            HEX[(x & 0xF) as usize] as char
        })
        .collect()
}
