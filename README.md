# Toolbox Desktop

面向 Windows 和 Linux 的本地优先工具箱。界面使用 GPUI 和 Rust 实现，
不依赖 WebView；PDF、图片与 OCR 转换仍由隔离的 Python sidecar 完成。

## 技术栈

- GPUI 0.2.2、gpui-component 0.5.1：GPU 加速桌面界面
- Rust、Tokio：应用状态、串行任务队列、持久化与 sidecar 管理
- Python 3.12、pdf2docx、PyMuPDF、Tesseract、python-docx：文档转换
- cargo-packager：Windows NSIS、Linux AppImage 与 `.deb`

项目采用 `AGPL-3.0-only`。PyMuPDF 同样受 AGPL 约束；闭源分发前必须
替换转换引擎或取得 Artifex 商业授权。

## 开发

安装最新 Rust stable、Windows C++ Build Tools，或 Linux 的 X11/Wayland、
Fontconfig 与 XKB 开发依赖。

```bash
cargo test
cargo run
```

Windows 也可以运行 `scripts/dev-desktop.cmd`，它会自动加载 Visual Studio
编译环境和仓库内的 Rust 工具链。

构建转换 sidecar：

```powershell
./scripts/build-sidecar.ps1
```

```bash
bash ./scripts/build-sidecar.sh
```

开发时可用 `TOOLBOX_CONVERTER` 指向未打包的 sidecar。正式打包：

```bash
cargo build --release
cargo packager --release
```

## 目录

```text
src/app.rs            GPUI 应用壳、页面和平台交互
src/*.rs              设置、任务队列、工具模型和本地工具实现
converter/            Python JSONL sidecar、OCR/DOCX 转换
binaries/             按目标三元组命名的打包 sidecar
scripts/              sidecar 与开发构建脚本
tests/golden/         转换质量验收语料
docs/                 架构与协议说明
```

## 产品边界

- 扫描件以可编辑文字优先，不承诺复杂表格、公式、手写体与多栏排版的像素级还原。
- 首版支持 Windows/Linux x64，不支持云端转换、ARM64、macOS 或动态插件。
- 任务串行执行；异常退出时未完成任务会标记为中断并允许重试。
