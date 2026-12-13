//! Compatibility with the 0.4 JSON, NDJSON, plain and TOON output formats.
use crate::cli_exec::ToolsArgs;
use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde_json::{Value, json};
use std::{io::Write, path::Path};

#[derive(Clone, Copy, ValueEnum)]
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
    let parent = target.parent().context("Falta la carpeta de destino")?;
    let name = target.file_name().context("Falta el nombre de archivo")?;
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

pub fn value(
    data: &Value,
    explicit: Option<OutputFormat>,
    json: bool,
    pretty: bool,
) -> Result<String> {
    Ok(match format(explicit, json) {
        OutputFormat::Json if pretty => serde_json::to_string_pretty(data)?,
        OutputFormat::Json | OutputFormat::Ndjson => serde_json::to_string(data)?,
        OutputFormat::Plain => encode_plain_object(data),
        OutputFormat::Toon => encode_toon_object(data),
    })
}

pub fn catalog(args: ToolsArgs, rows: &[Value]) -> Result<String> {
    let limit = args.limit.unwrap_or(100);
    ensure!(
        (1..=200).contains(&limit),
        "--limit debe estar entre 1 y 200"
    );
    let offset = match args.cursor {
        None => 0,
        Some(cursor) => cursor
            .strip_prefix("offset:")
            .context("Cursor inválido")?
            .parse::<usize>()?,
    };
    let fields: Vec<_> = args
        .fields
        .as_deref()
        .unwrap_or("command,tool,description")
        .split(',')
        .map(str::trim)
        .map(str::to_owned)
        .collect();
    ensure!(
        fields
            .iter()
            .all(|s| matches!(s.as_str(), "command" | "tool" | "description")),
        "Campo desconocido en --fields"
    );
    let page: Vec<_> = rows
        .iter()
        .skip(offset)
        .take(limit)
        .map(|row| Value::Object(fields.iter().map(|k| (k.clone(), row[k].clone())).collect()))
        .collect();
    let next = offset + page.len();
    let more = next < rows.len();
    let cursor = more.then(|| format!("offset:{next}"));
    Ok(match format(args.format, args.json) {
        OutputFormat::Json => value(
            &json!({"name":"mercadolibre","count":rows.len(),"tools":page,"next_cursor":cursor,"has_more":more}),
            None,
            true,
            args.pretty,
        )?,
        OutputFormat::Ndjson => page
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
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
    })
}

// TOON and plain scalar formatting adapted from Cli-craft 0.2 (Apache-2.0).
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
