# Toolbox Desktop

面向 Windows 和 Linux 的本地优先工具箱。首个工具将文字型和扫描型
PDF 转换为可编辑的 DOCX，所有文件处理均在用户电脑上完成。

## 技术栈

- Tauri 2、Rust：桌面生命周期、最小权限、串行任务队列和 sidecar 管理
- React 19、TypeScript、Vite、Tailwind CSS、Zustand：可扩展工具界面
- Python 3.12、pdf2docx、PyMuPDF、Tesseract、python-docx：PDF 转换

项目整体采用 `AGPL-3.0-only`。PyMuPDF 同样受 AGPL 约束；闭源分发前
必须替换转换引擎或取得 Artifex 商业授权。

## 开发

### 前端

```bash
npm install
npm run dev
npm test
npm run build
```

浏览器开发模式可查看和测试界面；文件选择与真实转换只在 Tauri 桌面
运行时启用。

### 转换引擎

使用 Python 3.12：

```bash
python -m venv converter/.venv
converter/.venv/Scripts/python -m pip install -r converter/requirements.lock
$env:PYTHONPATH = "converter"
converter/.venv/Scripts/python -m unittest discover -s converter/tests -v
```

Windows 构建 sidecar：

```powershell
./scripts/build-sidecar.ps1
```

Linux：

```bash
bash ./scripts/build-sidecar.sh
```

脚本会下载固定版本的 `eng`、`chi_sim` OCR 模型并验证 SHA-256，然后生成
Tauri 所需的目标三元组命名二进制。

### 桌面应用

安装 Rust stable、Windows C++ Build Tools 或 Linux WebKitGTK 依赖后：

```bash
npm run tauri dev
npm run tauri build
```

发布产物：

- Windows 10/11 x64：NSIS `setup.exe`
- Ubuntu 22.04/24.04 x64：AppImage、`.deb`

## 目录

```text
src/                 React 应用壳、工具注册表、任务与设置
src-tauri/           Rust 队列、Tauri 命令、权限和打包配置
converter/           Python JSONL sidecar、OCR/DOCX 转换
scripts/             可复现的 sidecar 构建脚本
tests/golden/        质量验收语料清单
docs/                架构决策与协议说明
```

## 当前产品边界

- 扫描件以可编辑文字优先，不承诺原字体、复杂表格、公式、手写体和多栏
  排版的像素级还原。
- 首版不支持云端转换、ARM64、macOS、PDF 编辑、Word 预览或动态插件。
- 任务默认串行执行。应用异常退出时，未完成任务会标记为中断并允许重试。

详细设计见 [架构说明](docs/architecture.md)。
