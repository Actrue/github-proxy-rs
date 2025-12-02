# GitHub 代理服务器

一个使用 Rust 编写的 GitHub 文件下载代理服务器，支持加速访问 GitHub 上的文件。

## 功能特性

- ✅ 支持两种代理方式
  - 路径式代理：`http://domain/owner/repo/branch/file`
  - 查询参数式代理：`http://domain/github?url=<github_url>`
- ✅ 自定义监听端口
- ✅ 详细的日志输出
- ✅ 自动保留原始文件的 Content-Type
- ✅ 完善的错误处理

## 快速开始

### 编译项目

```bash
cargo build --release
```

### 启动服务器

**使用默认端口（3000）：**
```bash
RUST_LOG=info cargo run
```

**使用自定义端口：**
```bash
RUST_LOG=info cargo run -- --port 8080
```

**查看帮助信息：**
```bash
cargo run -- --help
```

输出：
```
GitHub 文件下载代理服务器

Usage: github-proxy-rs [OPTIONS]

Options:
  -p, --port <PORT>  监听端口 [default: 3000]
  -h, --help         Print help
  -V, --version      Print version
```

## 使用方法

### 方式一：路径式代理

**原始 GitHub URL：**
```
https://raw.githubusercontent.com/owner/repo/branch/file.txt
```

**代理 URL：**
```
http://localhost:3000/owner/repo/branch/file.txt
```

**示例：**
```bash
# 原始地址
https://raw.githubusercontent.com/BlueSkyXN/AdGuardHomeRules/master/all.txt

# 代理地址
curl http://localhost:3000/BlueSkyXN/AdGuardHomeRules/master/all.txt
```

### 方式二：查询参数式代理

**格式：**
```
http://localhost:3000/github?url=<完整的GitHub URL>
```

**示例：**
```bash
curl "http://localhost:3000/github?url=https://raw.githubusercontent.com/BlueSkyXN/AdGuardHomeRules/master/all.txt"
```

## 日志输出

启用 `RUST_LOG=info` 后，服务器会输出详细的日志信息：

```
2025-12-02T10:05:41.117943Z  INFO github_proxy_rs: GitHub 代理服务器启动在 http://0.0.0.0:3000
2025-12-02T10:05:49.660583Z  INFO github_proxy_rs: ✓ 接受到对 all.txt 文件的请求（查询参数式）
2025-12-02T10:05:49.660621Z  INFO github_proxy_rs: ⏳ 正在下载 all.txt 文件（URL: ...）
2025-12-02T10:05:50.197020Z  INFO github_proxy_rs: ⏳ 正在读取 all.txt 文件内容
2025-12-02T10:05:53.329928Z  INFO github_proxy_rs: ⏳ all.txt 文件下载完成，大小: 34155312 字节
2025-12-02T10:05:53.330008Z  INFO github_proxy_rs: ✓ 已正确返回 all.txt 文件请求
```

## 测试

使用提供的测试脚本：

```bash
# 测试默认端口 3000
./test_proxy.sh

# 测试指定端口 8080
./test_proxy.sh 8080
```

## 技术栈

- **Axum** - 高性能异步 Web 框架
- **Tokio** - 异步运行时
- **Reqwest** - HTTP 客户端
- **Clap** - 命令行参数解析
- **Tracing** - 结构化日志

## 配置选项

| 参数 | 说明 | 默认值 |
|------|------|--------|
| `-p, --port` | 监听端口 | 3000 |

## 开发

### 项目结构

```
github-proxy-rs/
├── src/
│   └── main.rs          # 主程序代码
├── Cargo.toml           # 项目配置
├── 功能树.md             # 功能架构文档
├── test_proxy.sh        # 测试脚本
└── README.md            # 本文档
```

### 运行测试

```bash
# 启动服务器（终端 1）
RUST_LOG=info cargo run -- --port 3000

# 运行测试（终端 2）
./test_proxy.sh 3000
```

## License

MIT
