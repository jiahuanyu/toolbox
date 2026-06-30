# ADR-001：桌面壳与 PDF 转换栈

- 状态：已接受
- 日期：2026-06-29

## 背景

产品需要在 Windows、Linux 上提供可持续扩展的工具箱界面，首个能力是
离线 PDF 转 Word，并支持中英文扫描件。

## 决策

采用 Tauri 2 + React/TypeScript + Rust 编排层，以及 Python 3.12
转换 sidecar。文字型 PDF 使用 pdf2docx/PyMuPDF，扫描型 PDF 使用
PyMuPDF 集成的 Tesseract OCR。整个应用按 AGPL-3.0-only 发布。

## 后果

- 相比 Electron，应用壳不携带完整 Chromium；Python 引擎仍会构成安装包
  的主要体积。
- Linux 依赖系统 WebKitGTK，必须在目标发行版上原生构建和冒烟测试。
- pdf2docx 不再由 Artifex 主动维护，因此版本固定、测试覆盖并保持协议隔离。
- AGPL 不适合未来闭源发行；届时必须购买商业授权或替换 PDF 引擎。
- 本地 OCR 保护隐私，但扫描件只能承诺可编辑性，不能承诺原版式。
