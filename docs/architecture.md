# Toolbox 架构说明

## 决策

Toolbox 使用 Tauri 2 + React，而不是 Electron 或 Qt。Tauri 的 WebView
应用壳负责跨平台窗口和权限隔离；Rust 是文件路径、任务状态和子进程的
唯一可信边界。React WebView 不具备 shell 权限，也不能直接启动转换器。

PDF 引擎被隔离为 JSON Lines sidecar。当前实现固定使用 `pdf2docx 0.5.13`
和 PyMuPDF；调用方只依赖协议，未来可在不重写 UI 和任务中心的情况下替换
为商业引擎。

```mermaid
flowchart LR
  UI["React 工具模块"] -->|"Tauri command"| Queue["Rust 串行任务队列"]
  Queue --> History["本地 jobs.json"]
  Queue -->|"stdin JSONL"| Engine["Python sidecar"]
  Engine --> Digital["pdf2docx"]
  Engine --> Scan["PyMuPDF + Tesseract OCR"]
  Digital --> DOCX["原子写入 DOCX"]
  Scan --> DOCX
  Engine -->|"stdout JSONL"| Queue
  Queue -->|"job://updated"| UI
```

## 扩展模型

前端工具由 `ToolManifest` 注册，包含稳定 ID、翻译键、分类、路由、输入输出
格式和执行器 ID。应用壳只读取注册表，不包含 PDF 特有导航逻辑。后续工具
沿用以下边界：

1. 注册工具清单和页面；
2. 在 Rust 中实现执行器及任务请求验证；
3. 复用 `JobSnapshot` 状态机和任务中心；
4. 高风险或非 Rust 依赖继续通过版本化 sidecar 协议隔离。

动态第三方插件不属于 v1 范围。

## 任务模型

状态机：

```text
queued → analyzing → converting | ocr → writing → completed
                                             ↘ failed | cancelled
```

Rust 按创建时间执行最早的等待任务。任务快照最多保留 100 条，并通过临时
文件加重命名的方式保存。应用启动时，之前的活动状态转换为
`failed/APP_INTERRUPTED`，用户可以重试。

输出文件在入队时预留。分配器同时检查磁盘和未完成任务，避免同一批次中两个
同名 PDF 争用输出；默认依次生成 `文件名 (1).docx`。

## Sidecar 协议

stdin 每行一个请求：

```json
{
  "protocolVersion": 1,
  "jobId": "uuid",
  "operation": "pdf-to-word",
  "inputPath": "/absolute/input.pdf",
  "outputPath": "/absolute/output.docx",
  "overwrite": false,
  "ocrMode": "auto",
  "ocrLanguages": ["chi_sim", "eng"],
  "password": null
}
```

stdout 只允许三类 JSON 行：

```json
{"type":"progress","jobId":"uuid","stage":"ocr","progress":42}
{"type":"completed","jobId":"uuid","outputPath":"/absolute/output.docx"}
{"type":"failed","jobId":"uuid","error":{"code":"INVALID_PDF","message":"..."}}
```

stderr 用于无文档内容的诊断。Rust 可以随时终止当前进程实现取消；sidecar
为每个任务使用可预测的 `.partial.docx`，取消后由 Rust 清理。

## 转换策略

- `auto`：按可提取字符数量和损坏字符比例逐页分类。
- `never`：全部交给 pdf2docx，扫描页可能仅保留为图片。
- `always`：全部以 300 DPI OCR 重建可编辑段落。
- 混合文档：把连续同类页面组成区段，分别转换后按原顺序合并。
- OCR 合并行时，中日韩字符不人为插入空格；拉丁文本处理行末连字符。
- 输出先写入隐藏临时 DOCX，成功后使用原子替换。

## 安全与隐私

- WebView capability 仅包含文件/目录选择和设置存储，不包含 shell。
- sidecar 只能由 Rust 通过声明过的 external binary 启动。
- 无网络转换、遥测或文档内容日志。
- 密码只保留在当前进程内存中；任务历史序列化时强制清除密码，任务完成、
  失败或取消后也立即从内存记录清除。应用重启后，加密任务需要重新输入密码
  再发起。
- 发布构建必须附带完整对应源码、第三方许可证和校验和。
