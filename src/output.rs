//! Compatibility with JSON, NDJSON, plain and TOON output formats plus Cli-craft 0.3 errors and truncation.
use crate::cli_exec::ToolsArgs;
use anyhow::Result;
use clap::ValueEnum;
use serde_json::{Value, json};
use std::{fmt, io::Write, path::Path};

const CLI_NAME: &str = "mercadolibre";

#[derive(Debug)]
pub struct CliError {
    pub exit: u8,
    pub code: String,
    pub category: &'static str,
    pub message: String,
    pub hint: String,
    pub next_actions: Vec<String>,
}

impl CliError {
    pub fn new(exit: u8, code: &str, category: &'static str, message: impl Into<String>) -> Self {
        Self {
            exit,
            code: code.to_owned(),
            category,
            message: message.into(),
            hint: format!(
                "Ejecutá '{CLI_NAME} schema' o '{CLI_NAME} --help' para consultar el uso válido."
            ),
            next_actions: vec![format!("{CLI_NAME} schema")],
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(3, "INVALID_INPUT", "validation", message)
    }

    pub fn invalid_code(code: &str, message: impl Into<String>) -> Self {
        Self::new(3, code, "validation", message)
    }

    pub fn not_found(code: &str, message: impl Into<String>) -> Self {
        Self::new(6, code, "not_found", message)
    }

    pub fn operational(message: impl Into<String>) -> Self {
        Self::new(1, "OPERATIONAL_ERROR", "operational", message)
    }

    pub fn to_rfc9457_envelope(&self) -> Value {
        json!({
            "ok": false,
            "error": {
                "type": format!("urn:{CLI_NAME}:error:{}", self.category),
                "code": self.code,
                "category": self.category,
                "message": self.message,
                "retryable": self.exit == 5,
                "retry_after_ms": if self.exit == 5 { Value::from(1000) } else { Value::Null },
                "recovery_hint": self.hint,
                "next_actions": self.next_actions,
            }
        })
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CliError {}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Ndjson,
    Plain,
    Toon,
}

fn format(explicit: Option<OutputFormat>, json: bool) -> OutputFormat {
    if json {
        OutputFormat::Json
    } else {
        explicit.unwrap_or(OutputFormat::Json)
    }
}

pub fn save(path: &Path, text: &str) -> Result<()> {
    let target = std::path::absolute(path)?;
    let parent = target
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Falta la carpeta de destino"))?;
    let name = target
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("Falta el nombre de archivo"))?;
    let lock = crate::state::private_options()
        .write(true)
        .create(true)
        .open(target.with_file_name(format!(".{}.lock", name.to_string_lossy())))?;
    lock.lock()?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    crate::state::restrict(file.path(), 0o600)?;
    writeln!(file, "{text}")?;
    file.as_file().sync_all()?;
    file.persist(&target)?;
    Ok(())
}

pub fn format_truncated_array(items: &[Value], max_bytes: usize, full_bytes: usize) -> String {
    let total = items.len();
    let hint = "Usá --fields, reducí --limit/--page-size o aumentá --max-bytes.";
    let mut kept = Vec::new();
    for item in items {
        kept.push(item.clone());
        let candidate = json!({
            "items": kept,
            "shown_items": kept.len(),
            "total": total,
            "truncated": true,
            "bytes": full_bytes,
            "size_hint": { "max_bytes": max_bytes, "full_bytes": full_bytes },
            "recovery_hint": hint,
            "hint": hint,
        })
        .to_string();
        if candidate.len() > max_bytes {
            kept.pop();
            break;
        }
    }
    json!({
        "items": kept,
        "shown_items": kept.len(),
        "total": total,
        "truncated": true,
        "bytes": full_bytes,
        "size_hint": { "max_bytes": max_bytes, "full_bytes": full_bytes },
        "recovery_hint": hint,
        "hint": hint,
    })
    .to_string()
}

pub fn truncate_ndjson(items: &[Value], max_bytes: usize) -> String {
    let all_lines: Vec<String> = items.iter().map(Value::to_string).collect();
    let full = all_lines.join("\n");
    if full.len() <= max_bytes {
        return full;
    }
    let mut lines = Vec::new();
    let mut used = 0usize;
    for line in &all_lines {
        let next_len = if lines.is_empty() {
            line.len()
        } else {
            used + 1 + line.len()
        };
        if next_len > max_bytes {
            break;
        }
        used = next_len;
        lines.push(line.clone());
    }
    let meta = json!({
        "truncated": true,
        "shown_items": lines.len(),
        "total": items.len(),
        "size_hint": { "max_bytes": max_bytes, "full_bytes": full.len() },
        "recovery_hint": "Usá --fields, reducí --limit/--page-size o aumentá --max-bytes."
    })
    .to_string();
    lines.push(meta);
    lines.join("\n")
}

pub fn truncate_object_notice(max_bytes: usize, full_bytes: usize) -> String {
    let hint = "Usá --fields o aumentá --max-bytes.";
    json!({
        "truncated": true,
        "bytes": full_bytes,
        "size_hint": { "max_bytes": max_bytes, "full_bytes": full_bytes },
        "recovery_hint": hint,
        "hint": hint,
    })
    .to_string()
}

pub fn value(
    data: &Value,
    explicit: Option<OutputFormat>,
    json: bool,
    pretty: bool,
) -> Result<String> {
    Ok(match format(explicit, json) {
        OutputFormat::Json if pretty => serde_json::to_string_pretty(data)?,
        OutputFormat::Json => serde_json::to_string(data)?,
        OutputFormat::Ndjson => match data {
            Value::Array(items) if items.is_empty() => json!({"items": [], "total": 0}).to_string(),
            Value::Array(items) => items
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n"),
            other => serde_json::to_string(other)?,
        },
        OutputFormat::Plain => encode_plain_object(data),
        OutputFormat::Toon => encode_toon_object(data),
    })
}

pub fn catalog(args: ToolsArgs, rows: &[Value]) -> Result<String> {
    let limit = args.limit.unwrap_or(100);
    if !(1..=200).contains(&limit) {
        return Err(
            CliError::invalid_code("INVALID_LIMIT", "--limit debe estar entre 1 y 200").into(),
        );
    }
    let offset = match args.cursor {
        None => 0,
        Some(cursor) => cursor
            .strip_prefix("offset:")
            .ok_or_else(|| CliError::invalid_code("INVALID_CURSOR", "Cursor inválido"))?
            .parse::<usize>()
            .map_err(|_| CliError::invalid_code("INVALID_CURSOR", "Cursor inválido"))?,
    };
    let fields: Vec<_> = args
        .fields
        .as_deref()
        .unwrap_or("command,tool,description")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    if fields.is_empty()
        || !fields.iter().all(|s| {
            matches!(
                s.as_str(),
                "command" | "tool" | "description" | "summary" | "destructive"
            )
        })
    {
        return Err(
            CliError::invalid_code("INVALID_FIELD_MASK", "Campo desconocido en --fields").into(),
        );
    }
    let page: Vec<_> = rows
        .iter()
        .skip(offset)
        .take(limit)
        .map(|row| Value::Object(fields.iter().map(|k| (k.clone(), row[k].clone())).collect()))
        .collect();
    let next = offset + page.len();
    let more = next < rows.len();
    let cursor = more.then(|| format!("offset:{next}"));
    let chosen = format(args.format, args.json);
    let rendered = match chosen {
        OutputFormat::Json => value(
            &json!({
                "name": CLI_NAME,
                "total": rows.len(),
                "count": rows.len(),
                "items": page,
                "tools": page,
                "next_cursor": cursor,
                "has_more": more,
            }),
            None,
            true,
            args.pretty,
        )?,
        OutputFormat::Ndjson => {
            if page.is_empty() {
                json!({"items": [], "total": 0}).to_string()
            } else if let Some(max_bytes) = args.max_bytes
                && !args.full
            {
                return Ok(truncate_ndjson(&page, max_bytes));
            } else {
                page.iter()
                    .map(Value::to_string)
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        OutputFormat::Toon => {
            encode_toon_list("items", &fields, &page, rows.len(), more, cursor.as_deref())
        }
        OutputFormat::Plain if page.is_empty() => "items: 0 (empty)".into(),
        OutputFormat::Plain => std::iter::once(fields.join("\t"))
            .chain(page.iter().map(|row| {
                fields
                    .iter()
                    .map(|key| format_scalar_plain(&row[key]))
                    .collect::<Vec<_>>()
                    .join("\t")
            }))
            .collect::<Vec<_>>()
            .join("\n"),
    };
    if let Some(max_bytes) = args.max_bytes
        && !args.full
        && rendered.len() > max_bytes
    {
        return Ok(match chosen {
            OutputFormat::Json => format_truncated_array(&page, max_bytes, rendered.len()),
            OutputFormat::Ndjson => truncate_ndjson(&page, max_bytes),
            OutputFormat::Plain | OutputFormat::Toon => {
                let mut end = max_bytes.min(rendered.len());
                while end > 0 && !rendered.is_char_boundary(end) {
                    end -= 1;
                }
                format!(
                    "{}\n[truncated: full_bytes={}, max_bytes={}]",
                    &rendered[..end],
                    rendered.len(),
                    max_bytes
                )
            }
        });
    }
    Ok(rendered)
}

// TOON and plain scalar formatting adapted from Cli-craft 0.3 (Apache-2.0).
/// Encode a uniform array of objects in TOON (Token-Oriented Object Notation).
#[must_use]
pub fn encode_toon_list(
    name: &str,
    columns: &[String],
    items: &[Value],
    total: usize,
    has_more: bool,
    next_cursor: Option<&str>,
) -> String {
    let mut lines = Vec::new();
    lines.push(format!("{name}[{}]{{{}}}:", items.len(), columns.join(",")));
    for item in items {
        if let Value::Object(map) = item {
            let cells: Vec<String> = columns
                .iter()
                .map(|col| map.get(col).map(format_toon_cell).unwrap_or_default())
                .collect();
            lines.push(format!("  {}", cells.join(",")));
        }
    }
    lines.push(format!("total: {total}"));
    lines.push(format!("has_more: {has_more}"));
    match next_cursor {
        Some(c) => lines.push(format!("next_cursor: {c}")),
        None => lines.push("next_cursor: null".to_string()),
    }
    lines.join("\n")
}

#[must_use]
pub fn encode_toon_object(value: &Value) -> String {
    match value {
        Value::Object(map) => map
            .iter()
            .map(|(k, v)| format!("{k}: {}", format_toon_cell(v)))
            .collect::<Vec<_>>()
            .join("\n"),
        other => format_toon_cell(other),
    }
}

#[must_use]
pub fn encode_plain_object(value: &Value) -> String {
    match value {
        Value::Object(map) => map
            .iter()
            .map(|(k, v)| format!("{k}: {}", format_scalar_plain(v)))
            .collect::<Vec<_>>()
            .join("\n"),
        other => format_scalar_plain(other),
    }
}

fn format_toon_cell(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => {
            if s.contains(',') || s.contains('\n') || s.contains('"') {
                format!("\"{}\"", s.replace('"', "\\\"").replace('\n', "\\n"))
            } else {
                s.clone()
            }
        }
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn format_scalar_plain(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.replace(['\n', '\t'], " "),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}
