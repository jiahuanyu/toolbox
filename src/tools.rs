#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolCategory {
    Document,
    Image,
    Developer,
    Reference,
}

#[derive(Debug, Clone, Copy)]
pub struct ToolManifest {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub badge: &'static str,
    pub category: ToolCategory,
    pub input_formats: &'static [&'static str],
    pub output_extension: Option<&'static str>,
}

pub const TOOL_REGISTRY: &[ToolManifest] = &[
    ToolManifest {
        id: "pdf-to-word",
        name: "PDF 转 Word",
        description: "将文字型或扫描型 PDF 转换为可编辑的 DOCX 文档",
        badge: "文档转换",
        category: ToolCategory::Document,
        input_formats: &["pdf"],
        output_extension: Some("docx"),
    },
    ToolManifest {
        id: "pdf-to-markdown",
        name: "PDF 转 Markdown",
        description: "提取标题、段落、表格和图片，生成结构清晰的 Markdown",
        badge: "内容提取",
        category: ToolCategory::Document,
        input_formats: &["pdf"],
        output_extension: Some("md"),
    },
    ToolManifest {
        id: "image-to-text",
        name: "图片文字提取",
        description: "使用本地 OCR 提取图片中的中英文文字并保存为 TXT",
        badge: "图片 OCR",
        category: ToolCategory::Image,
        input_formats: &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"],
        output_extension: Some("txt"),
    },
    ToolManifest {
        id: "hex-to-text",
        name: "16 进制转字符",
        description: "将 UTF-8 十六进制字节还原为可读文本",
        badge: "编码转换",
        category: ToolCategory::Developer,
        input_formats: &[],
        output_extension: None,
    },
    ToolManifest {
        id: "text-to-hex",
        name: "字符转 16 进制",
        description: "将文本编码为 UTF-8 十六进制字节",
        badge: "编码转换",
        category: ToolCategory::Developer,
        input_formats: &[],
        output_extension: None,
    },
    ToolManifest {
        id: "json-formatter",
        name: "JSON 格式化美化",
        description: "校验、缩进和压缩 JSON 数据",
        badge: "开发工具",
        category: ToolCategory::Developer,
        input_formats: &["json"],
        output_extension: None,
    },
    ToolManifest {
        id: "timestamp-converter",
        name: "时间戳转换",
        description: "Unix 秒/毫秒时间戳与本地日期时间互转",
        badge: "时间工具",
        category: ToolCategory::Developer,
        input_formats: &[],
        output_extension: None,
    },
    ToolManifest {
        id: "ascii-table",
        name: "ASCII 表查询",
        description: "按字符、十进制、十六进制或名称查询 ASCII 码",
        badge: "速查表",
        category: ToolCategory::Reference,
        input_formats: &[],
        output_extension: None,
    },
    ToolManifest {
        id: "base64-codec",
        name: "Base64 编解码",
        description: "将 UTF-8 文本编码为 Base64，或将 Base64 还原为文本",
        badge: "编码转换",
        category: ToolCategory::Developer,
        input_formats: &[],
        output_extension: None,
    },
];

pub fn tool(id: &str) -> Option<&'static ToolManifest> {
    TOOL_REGISTRY.iter().find(|tool| tool.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn tool_ids_are_unique() {
        let ids: HashSet<_> = TOOL_REGISTRY.iter().map(|tool| tool.id).collect();
        assert_eq!(ids.len(), TOOL_REGISTRY.len());
    }
}
