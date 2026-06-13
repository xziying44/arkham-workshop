//! GitHub 图床（bin/gitHub_image.py GitHubImageHost 对等）——接口 + mock 实现。
//!
//! 重要约束：本模块**不内置任何真实网络调用**。所有 HTTP 通过注入的
//! [`ImageHostTransport`] 完成；生产环境可注入真实传输，测试与当前无人值守构建
//! 一律使用 [`MockTransport`]，杜绝对 GitHub 的真实请求。
//!
//! 复刻要点：token 鉴权（GET /user 取 login）、上传走 PUT contents（base64 内容、
//! UUID 文件名、命中冲突重生成一次）、201 解析 download_url、各类错误信息中文化。

use base64::Engine;
use serde_json::{json, Value};

/// 传输层响应（仅保留状态码与响应体文本）
pub struct TransportResponse {
    pub status: u16,
    pub body: String,
}

/// HTTP 传输抽象：实现方负责真实/模拟请求（注入式，便于 mock）
pub trait ImageHostTransport {
    /// 带 token 的 GET 请求；query 为查询参数
    fn get(&self, url: &str, token: &str, query: &[(&str, &str)]) -> Result<TransportResponse, String>;
    /// 带 token 的 PUT JSON 请求
    fn put_json(&self, url: &str, token: &str, body: &Value) -> Result<TransportResponse, String>;
}

const VALID_EXTENSIONS: &[&str] = &[".jpg", ".jpeg", ".png", ".gif", ".bmp", ".webp"];

/// GitHub 图床主体
pub struct GitHubImageHost {
    base_url: String,
    token: Option<String>,
    username: Option<String>,
    is_authenticated: bool,
    last_error: String,
}

impl Default for GitHubImageHost {
    fn default() -> Self {
        Self::new()
    }
}

impl GitHubImageHost {
    pub fn new() -> Self {
        Self {
            base_url: "https://api.github.com".to_string(),
            token: None,
            username: None,
            is_authenticated: false,
            last_error: String::new(),
        }
    }

    pub fn last_error(&self) -> &str {
        &self.last_error
    }

    /// 静默登录：校验 token（GET /user），成功则记录 username（silent_login）
    pub fn silent_login<T: ImageHostTransport>(&mut self, transport: &T, token: &str) -> bool {
        self.token = Some(token.to_string());
        match transport.get(&format!("{}/user", self.base_url), token, &[]) {
            Ok(resp) if resp.status == 200 => {
                let login = serde_json::from_str::<Value>(&resp.body)
                    .ok()
                    .and_then(|v| v.get("login").and_then(Value::as_str).map(str::to_string));
                self.username = login;
                self.is_authenticated = true;
                self.last_error = String::new();
                true
            }
            Ok(resp) => {
                self.is_authenticated = false;
                self.last_error = format!("登录失败: HTTP {}", resp.status);
                false
            }
            Err(e) => {
                self.is_authenticated = false;
                self.last_error = format!("登录请求错误: {e}");
                false
            }
        }
    }

    /// 当前状态（get_status）
    pub fn get_status(&self) -> Value {
        json!({
            "is_authenticated": self.is_authenticated,
            "username": self.username,
            "has_token": self.token.is_some(),
            "last_error": self.last_error,
        })
    }

    /// 图床连通性检测：在已鉴权前提下 GET 仓库根，200 视为可用。
    /// 返回 (可用, 状态码或 0)。
    pub fn check<T: ImageHostTransport>(
        &self,
        transport: &T,
        repo_name: &str,
        branch: &str,
    ) -> (bool, u16) {
        let Some(token) = self.token.as_deref() else {
            return (false, 0);
        };
        let repo = self.normalize_repo(repo_name);
        match transport.get(
            &format!("{}/repos/{repo}", self.base_url),
            token,
            &[("ref", branch)],
        ) {
            Ok(resp) => (resp.status == 200, resp.status),
            Err(_) => (false, 0),
        }
    }

    /// 上传图片（upload_image）。image_bytes/ext 为图片内容与扩展名（含点，如 ".png"）；
    /// uuid_primary/uuid_fallback 为注入的 UUID hex（命中冲突时用 fallback），便于确定性测试。
    /// 成功返回 download_url。
    pub fn upload_image<T: ImageHostTransport>(
        &mut self,
        transport: &T,
        image_bytes: &[u8],
        ext: &str,
        repo_name: &str,
        branch: &str,
        folder: &str,
        uuid_primary: &str,
        uuid_fallback: &str,
    ) -> Result<String, String> {
        if !self.is_authenticated || self.token.is_none() {
            self.last_error = "未登录或 token 无效".to_string();
            return Err(self.last_error.clone());
        }
        let ext_lower = ext.to_lowercase();
        if !VALID_EXTENSIONS.iter().any(|e| ext_lower == *e) {
            self.last_error = format!("不支持的文件格式，支持的格式: {}", VALID_EXTENSIONS.join(", "));
            return Err(self.last_error.clone());
        }
        if repo_name.is_empty() {
            self.last_error = "请提供仓库名称".to_string();
            return Err(self.last_error.clone());
        }
        let token = self.token.clone().unwrap();
        let repo = self.normalize_repo(repo_name);
        let encoded = base64::engine::general_purpose::STANDARD.encode(image_bytes);

        let mut filename = format!("{uuid_primary}{ext}");
        let mut file_path = join_path(folder, &filename);

        // 冲突检测：已存在则换用 fallback UUID
        if let Ok(check) = transport.get(
            &format!("{}/repos/{repo}/contents/{file_path}", self.base_url),
            &token,
            &[("ref", branch)],
        ) {
            if check.status == 200 {
                filename = format!("{uuid_fallback}{ext}");
                file_path = join_path(folder, &filename);
            }
        }

        let body = json!({
            "message": format!("Upload image: {filename}"),
            "content": encoded,
            "branch": branch,
        });
        match transport.put_json(
            &format!("{}/repos/{repo}/contents/{file_path}", self.base_url),
            &token,
            &body,
        ) {
            Ok(resp) if resp.status == 201 => {
                let url = serde_json::from_str::<Value>(&resp.body)
                    .ok()
                    .and_then(|v| {
                        v.get("content")
                            .and_then(|c| c.get("download_url"))
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    });
                match url {
                    Some(u) => {
                        self.last_error = String::new();
                        Ok(u)
                    }
                    None => {
                        self.last_error = "上传成功但响应缺少 download_url".to_string();
                        Err(self.last_error.clone())
                    }
                }
            }
            Ok(resp) => {
                self.last_error = format!("上传失败: HTTP {} - {}", resp.status, resp.body);
                Err(self.last_error.clone())
            }
            Err(e) => {
                self.last_error = format!("上传图片错误: {e}");
                Err(self.last_error.clone())
            }
        }
    }

    /// 补全仓库名：无 "/" 时前缀当前用户名
    fn normalize_repo(&self, repo_name: &str) -> String {
        if repo_name.contains('/') {
            repo_name.to_string()
        } else if let Some(user) = &self.username {
            format!("{user}/{repo_name}")
        } else {
            repo_name.to_string()
        }
    }
}

/// 拼接 folder 与文件名（folder 为空时仅文件名）
fn join_path(folder: &str, filename: &str) -> String {
    if folder.is_empty() {
        filename.to_string()
    } else {
        format!("{folder}/{filename}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// 可编程模拟传输：按入队顺序返回响应，并记录每次调用
    struct MockTransport {
        responses: RefCell<Vec<TransportResponse>>,
        calls: RefCell<Vec<(String, String)>>, // (method, url)
    }

    impl MockTransport {
        fn new(responses: Vec<TransportResponse>) -> Self {
            Self {
                responses: RefCell::new(responses),
                calls: RefCell::new(Vec::new()),
            }
        }
        fn pop(&self) -> TransportResponse {
            self.responses
                .borrow_mut()
                .drain(0..1)
                .next()
                .unwrap_or(TransportResponse { status: 599, body: String::new() })
        }
    }

    impl ImageHostTransport for MockTransport {
        fn get(&self, url: &str, _t: &str, _q: &[(&str, &str)]) -> Result<TransportResponse, String> {
            self.calls.borrow_mut().push(("GET".into(), url.to_string()));
            Ok(self.pop())
        }
        fn put_json(&self, url: &str, _t: &str, _b: &Value) -> Result<TransportResponse, String> {
            self.calls.borrow_mut().push(("PUT".into(), url.to_string()));
            Ok(self.pop())
        }
    }

    fn resp(status: u16, body: &str) -> TransportResponse {
        TransportResponse { status, body: body.to_string() }
    }

    #[test]
    fn 登录成功记录用户名() {
        let mock = MockTransport::new(vec![resp(200, r#"{"login":"alice"}"#)]);
        let mut host = GitHubImageHost::new();
        assert!(host.silent_login(&mock, "tok"));
        assert_eq!(host.get_status()["username"], json!("alice"));
        assert_eq!(host.get_status()["is_authenticated"], json!(true));
    }

    #[test]
    fn 登录失败置错误() {
        let mock = MockTransport::new(vec![resp(401, "bad")]);
        let mut host = GitHubImageHost::new();
        assert!(!host.silent_login(&mock, "tok"));
        assert_eq!(host.get_status()["is_authenticated"], json!(false));
    }

    #[test]
    fn 上传成功返回直链() {
        // GET /user(200) → GET contents(404 不冲突) → PUT(201)
        let mock = MockTransport::new(vec![
            resp(200, r#"{"login":"alice"}"#),
            resp(404, "not found"),
            resp(201, r#"{"content":{"download_url":"https://raw/img.png"}}"#),
        ]);
        let mut host = GitHubImageHost::new();
        host.silent_login(&mock, "tok");
        let url = host
            .upload_image(&mock, b"data", ".png", "repo", "main", "images", "aaa", "bbb")
            .unwrap();
        assert_eq!(url, "https://raw/img.png");
        // 校验仓库补全 + 文件路径用 primary uuid
        let calls = mock.calls.borrow();
        assert!(calls[1].1.ends_with("/repos/alice/repo/contents/images/aaa.png?ref=main")
            || calls[1].1.ends_with("/repos/alice/repo/contents/images/aaa.png"));
        assert!(calls[2].1.contains("images/aaa.png"));
    }

    #[test]
    fn 文件名冲突改用备用uuid() {
        let mock = MockTransport::new(vec![
            resp(200, r#"{"login":"alice"}"#),
            resp(200, "exists"), // 冲突
            resp(201, r#"{"content":{"download_url":"https://raw/x.png"}}"#),
        ]);
        let mut host = GitHubImageHost::new();
        host.silent_login(&mock, "tok");
        host.upload_image(&mock, b"d", ".png", "u/repo", "main", "images", "aaa", "bbb")
            .unwrap();
        let calls = mock.calls.borrow();
        assert!(calls[2].1.contains("images/bbb.png"), "应使用 fallback uuid");
    }

    #[test]
    fn 非图片扩展名报错() {
        let mock = MockTransport::new(vec![resp(200, r#"{"login":"a"}"#)]);
        let mut host = GitHubImageHost::new();
        host.silent_login(&mock, "tok");
        let err = host
            .upload_image(&mock, b"d", ".txt", "repo", "main", "images", "aaa", "bbb")
            .unwrap_err();
        assert!(err.contains("不支持的文件格式"));
    }

    #[test]
    fn 未登录上传报错() {
        let mock = MockTransport::new(vec![]);
        let mut host = GitHubImageHost::new();
        let err = host
            .upload_image(&mock, b"d", ".png", "repo", "main", "images", "a", "b")
            .unwrap_err();
        assert!(err.contains("未登录"));
    }

    #[test]
    fn 检测连通200可用() {
        let mock = MockTransport::new(vec![
            resp(200, r#"{"login":"alice"}"#),
            resp(200, "{}"),
        ]);
        let mut host = GitHubImageHost::new();
        host.silent_login(&mock, "tok");
        assert_eq!(host.check(&mock, "repo", "main"), (true, 200));
    }
}
