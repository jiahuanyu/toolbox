use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::{DateTime, Local, NaiveDateTime, TimeZone, Utc};

pub fn text_to_hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn hex_to_text(value: &str) -> Result<String, &'static str> {
    let normalized: String = value
        .replace("0x", "")
        .replace("0X", "")
        .chars()
        .filter(|character| !character.is_whitespace() && !",;:_-".contains(*character))
        .collect();
    if normalized.is_empty() {
        return Ok(String::new());
    }
    if normalized.len() % 2 != 0
        || !normalized
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err("INVALID_HEX");
    }
    let bytes = (0..normalized.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&normalized[index..index + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "INVALID_HEX")?;
    String::from_utf8(bytes).map_err(|_| "INVALID_HEX")
}

pub fn text_to_base64(value: &str) -> String {
    STANDARD.encode(value)
}

pub fn base64_to_text(value: &str) -> Result<String, &'static str> {
    let normalized: String = value
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    if normalized.is_empty() {
        return Ok(String::new());
    }
    let bytes = STANDARD.decode(normalized).map_err(|_| "INVALID_BASE64")?;
    String::from_utf8(bytes).map_err(|_| "INVALID_BASE64")
}

pub fn parse_timestamp(value: &str) -> Result<DateTime<Local>, &'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || trimmed.len() > 17
        || !trimmed
            .trim_start_matches('-')
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return Err("INVALID_TIMESTAMP");
    }
    let numeric: i64 = trimmed.parse().map_err(|_| "INVALID_TIMESTAMP")?;
    let milliseconds = if numeric.unsigned_abs() < 100_000_000_000 {
        numeric.checked_mul(1000).ok_or("INVALID_TIMESTAMP")?
    } else {
        numeric
    };
    Local
        .timestamp_millis_opt(milliseconds)
        .single()
        .ok_or("INVALID_TIMESTAMP")
}

pub fn timestamp_summary(value: &str) -> Result<(i64, i64, String, String), &'static str> {
    let local = parse_timestamp(value)?;
    let milliseconds = local.timestamp_millis();
    let utc: DateTime<Utc> = local.into();
    Ok((
        milliseconds.div_euclid(1000),
        milliseconds,
        local.format("%Y-%m-%d %H:%M:%S").to_string(),
        utc.to_rfc3339(),
    ))
}

pub fn local_datetime_value(date: DateTime<Local>) -> String {
    date.format("%Y-%m-%dT%H:%M:%S").to_string()
}

pub fn local_datetime_to_timestamp(value: &str) -> Result<(i64, i64), &'static str> {
    let date = NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%dT%H:%M"))
        .map_err(|_| "INVALID_DATE")?;
    let local = Local
        .from_local_datetime(&date)
        .single()
        .ok_or("INVALID_DATE")?;
    Ok((local.timestamp(), local.timestamp_millis()))
}

pub fn ascii_rows(query: &str) -> Vec<(u8, String, String, String, String, String)> {
    const CONTROL: [&str; 32] = [
        "NUL 空字符",
        "SOH 标题开始",
        "STX 正文开始",
        "ETX 正文结束",
        "EOT 传输结束",
        "ENQ 请求",
        "ACK 确认",
        "BEL 响铃",
        "BS 退格",
        "HT 水平制表",
        "LF 换行",
        "VT 垂直制表",
        "FF 换页",
        "CR 回车",
        "SO 移出",
        "SI 移入",
        "DLE 数据链路转义",
        "DC1 设备控制 1",
        "DC2 设备控制 2",
        "DC3 设备控制 3",
        "DC4 设备控制 4",
        "NAK 否定确认",
        "SYN 同步空闲",
        "ETB 传输块结束",
        "CAN 取消",
        "EM 介质结束",
        "SUB 替换",
        "ESC 转义",
        "FS 文件分隔",
        "GS 组分隔",
        "RS 记录分隔",
        "US 单元分隔",
    ];
    let needle = query.trim().to_lowercase();
    (0u8..=127)
        .filter_map(|decimal| {
            let character = if decimal == 32 {
                "空格".to_string()
            } else if (32..=126).contains(&decimal) {
                (decimal as char).to_string()
            } else {
                "—".to_string()
            };
            let name = if decimal < 32 {
                CONTROL[decimal as usize].to_string()
            } else if decimal == 127 {
                "DEL 删除".to_string()
            } else {
                String::new()
            };
            let row = (
                decimal,
                character,
                name,
                format!("{decimal:02X}"),
                format!("{decimal:03o}"),
                format!("{decimal:08b}"),
            );
            let haystack = format!(
                "{} {} {} {} {} {}",
                row.0, row.1, row.2, row.3, row.4, row.5
            )
            .to_lowercase();
            (needle.is_empty() || haystack.contains(&needle)).then_some(row)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding_round_trips_utf8() {
        let text = "你好 Toolbox";
        assert_eq!(hex_to_text(&text_to_hex(text)).unwrap(), text);
        assert_eq!(base64_to_text(&text_to_base64(text)).unwrap(), text);
    }

    #[test]
    fn rejects_bad_encoding() {
        assert!(hex_to_text("0x0").is_err());
        assert!(base64_to_text("%%%=").is_err());
    }

    #[test]
    fn ascii_table_has_128_rows() {
        assert_eq!(ascii_rows("").len(), 128);
    }
}
