use axum::{
    extract::{Path, Query},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use clap::Parser;
use serde::Deserialize;
use std::net::SocketAddr;
use tracing::info;

/// GitHub 文件下载代理服务器
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 监听端口
    #[arg(short, long, default_value_t = 3000)]
    port: u16,
}

#[derive(Deserialize)]
struct ProxyQuery {
    url: String,
}

#[tokio::main]
async fn main() {
    // 初始化日志
    tracing_subscriber::fmt::init();

    // 解析命令行参数
    let args = Args::parse();

    // 构建路由
    let app = Router::new()
        .route("/github", get(proxy_with_query))
        .route("/*path", get(proxy_with_path));

    // 设置监听地址
    let addr = SocketAddr::from(([0, 0, 0, 0], args.port));
    info!("GitHub 代理服务器启动在 http://{}", addr);

    // 启动服务器
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// 方式一：路径式代理 - /owner/repo/branch/file
async fn proxy_with_path(Path(path): Path<String>) -> Result<Response, ProxyError> {
    // 构建 GitHub raw 内容 URL
    let github_url = format!("https://raw.githubusercontent.com/{}", path);
    info!("✓ 接受到对 {} 文件的请求（路径式代理）", path);
    
    match fetch_and_return(&github_url, &path).await {
        Ok(response) => {
            info!("✓ 已正确返回 {} 文件请求", path);
            Ok(response)
        }
        Err(e) => {
            info!("✗ 错误返回 {} 文件请求: {:?}", path, e);
            Err(e)
        }
    }
}

// 方式二：查询参数式代理 - /github?url=...
async fn proxy_with_query(Query(params): Query<ProxyQuery>) -> Result<Response, ProxyError> {
    let url = &params.url;
    
    // 提取文件路径用于日志显示
    let file_display = url.split('/').last().unwrap_or("未知文件");
    info!("✓ 接受到对 {} 文件的请求（查询参数式）", file_display);
    
    // 验证 URL 是否来自 GitHub
    if !url.starts_with("https://raw.githubusercontent.com/") 
        && !url.starts_with("https://github.com/") {
        info!("✗ 错误返回 {} 文件请求: 无效的 URL 来源", file_display);
        return Err(ProxyError::InvalidUrl);
    }
    
    match fetch_and_return(url, file_display).await {
        Ok(response) => {
            info!("✓ 已正确返回 {} 文件请求", file_display);
            Ok(response)
        }
        Err(e) => {
            info!("✗ 错误返回 {} 文件请求: {:?}", file_display, e);
            Err(e)
        }
    }
}

// 通用的获取和返回函数
async fn fetch_and_return(url: &str, file_name: &str) -> Result<Response, ProxyError> {
    info!("⏳ 正在下载 {} 文件（URL: {}）", file_name, url);
    
    // 创建 HTTP 客户端
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; GitHubProxy/1.0)")
        .build()
        .map_err(|e| {
            info!("✗ 客户端创建失败: {}", e);
            ProxyError::ClientError
        })?;

    // 发送请求
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| {
            info!("✗ 请求发送失败: {}", e);
            ProxyError::FetchError
        })?;

    // 检查响应状态
    let status = response.status();
    if !status.is_success() {
        info!("✗ 上游服务器返回错误状态码: {}", status.as_u16());
        return Err(ProxyError::UpstreamError(status.as_u16()));
    }

    info!("⏳ 正在读取 {} 文件内容", file_name);

    // 获取内容类型
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();

    // 获取响应体
    let bytes = response
        .bytes()
        .await
        .map_err(|e| {
            info!("✗ 读取响应失败: {}", e);
            ProxyError::ReadError
        })?;

    info!("⏳ {} 文件下载完成，大小: {} 字节", file_name, bytes.len());

    // 构建响应
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, content_type)],
        bytes,
    )
        .into_response())
}

// 错误处理
#[derive(Debug)]
enum ProxyError {
    InvalidUrl,
    ClientError,
    FetchError,
    ReadError,
    UpstreamError(u16),
}

impl IntoResponse for ProxyError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ProxyError::InvalidUrl => (StatusCode::BAD_REQUEST, "无效的 URL"),
            ProxyError::ClientError => (StatusCode::INTERNAL_SERVER_ERROR, "客户端创建失败"),
            ProxyError::FetchError => (StatusCode::BAD_GATEWAY, "无法获取上游内容"),
            ProxyError::ReadError => (StatusCode::BAD_GATEWAY, "读取响应失败"),
            ProxyError::UpstreamError(code) => {
                return (StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY), 
                        format!("上游服务器返回错误: {}", code)).into_response();
            }
        };
        (status, message).into_response()
    }
}
