//! Compatibility with JSON, NDJSON, plain and TOON output formats plus Cli-craft 0.5.0 errors and truncation.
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
    pub details: Option<Value>,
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
            details: None,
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
        let mut envelope = json!({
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
        });
        if let Some(details) = &self.details {
            envelope["error"]["details"] = details.clone();
        }
        envelope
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

pub fn check_budget(limit: Option<usize>) -> Result<()> {
    if limit.is_some_and(|n| n < 19) {
        return Err(CliError::invalid_code(
            "OUTPUT_BUDGET_TOO_SMALL",
            "Usá al menos 19 bytes para el aviso JSON.",
        )
        .into());
    }
    Ok(())
}

pub fn receipt(data: &Value) -> Value {
    let mut receipt = json!({"backend_succeeded":true,"retryable":false});
    if let Some(id) = data
        .get("id")
        .filter(|v| v.is_number() || v.as_str().is_some_and(|s| s.len() <= 128))
    {
        receipt["id"] = id.clone();
    }
    receipt
}

pub fn truncated_receipt(receipt: &Value, data: &Value, limit: usize) -> String {
    let mut short = receipt.clone();
    short["truncated"] = json!(true);
    if short.to_string().len() >= limit {
        short.as_object_mut().unwrap().remove("id");
    }
    for key in [
        "cursor",
        "nextCursor",
        "next_cursor",
        "next",
        "nextPageToken",
        "pagination",
    ] {
        if let Some(cursor) = data.get(key) {
            short[key] = cursor.clone();
            if short.to_string().len() >= limit {
                short.as_object_mut().unwrap().remove(key);
            }
        }
    }
    short.to_string()
}

pub fn bounded(
    rendered: String,
    list: Option<&[Value]>,
    ndjson: bool,
    limit: Option<usize>,
) -> Result<String> {
    let Some(max) = limit.filter(|&max| rendered.len() >= max) else {
        return Ok(rendered);
    };
    check_budget(limit)?;
    let mut meta = json!({"truncated":true,"size_hint":{"full_bytes":rendered.len()+1,"max_bytes":max},"recovery_hint":"Reducí --fields o aumentá --max-bytes."});
    if let Some(items) = list {
        let mut best = None;
        let (mut lo, mut hi) = (0, items.len());
        while lo <= hi {
            let mid = lo + (hi - lo) / 2;
            let mut info = meta.clone();
            info["total"] = json!(items.len());
            info["shown_items"] = json!(mid);
            let candidate = if ndjson {
                let mut lines = items[..mid]
                    .iter()
                    .map(Value::to_string)
                    .collect::<Vec<_>>();
                lines.push(info.to_string());
                lines.join("\n")
            } else {
                info["items"] = json!(&items[..mid]);
                info.to_string()
            };
            if candidate.len() < max {
                best = Some(candidate);
                lo = mid + 1;
            } else if mid == 0 {
                break;
            } else {
                hi = mid - 1;
            }
        }
        if let Some(s) = best {
            return Ok(s);
        }
    }
    if meta.to_string().len() < max {
        return Ok(meta.to_string());
    }
    meta["recovery_hint"] = json!("Subí --max-bytes.");
    if meta.to_string().len() < max {
        return Ok(meta.to_string());
    }
    meta["size_hint"] = json!({"max_bytes": max});
    meta["recovery_hint"] = json!("Subí límite");
    for key in ["recovery_hint", "size_hint"] {
        let s = meta.to_string();
        if s.len() < max {
            return Ok(s);
        }
        meta.as_object_mut().unwrap().remove(key);
    }
    Ok(meta.to_string())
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
    bounded(
        rendered,
        Some(&page),
        matches!(chosen, OutputFormat::Ndjson),
        args.max_bytes.filter(|_| !args.full),
    )
}

#[test]
fn agent_budget_includes_truncation_metadata() {
    let items = vec![json!({"id":"ñ"}); 1000];
    for nd in [false, true] {
        for n in [19, 80, 120, 140, 512] {
            let s = bounded(json!(&items).to_string(), Some(&items), nd, Some(n)).unwrap();
            assert!(s.len() < n);
            for line in s.lines() {
                serde_json::from_str::<Value>(line).unwrap();
            }
        }
    }
    let at_120: Value = serde_json::from_str(
        &bounded(json!(&items).to_string(), Some(&items), false, Some(120)).unwrap(),
    )
    .unwrap();
    assert_eq!(at_120["truncated"], true);
    assert!(at_120["size_hint"]["full_bytes"].is_u64());
    assert_eq!(at_120["size_hint"]["max_bytes"], 120);
    assert!(
        at_120["recovery_hint"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    assert!(check_budget(Some(10)).is_err());
}

// TOON and plain scalar formatting adapted from Cli-craft 0.5.0 (Apache-2.0).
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
