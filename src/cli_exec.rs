use cli_craft::core::{
    output::{self, OutputFormat, OutputOptions},
    storage::atomic_write_bytes,
};
use std::fs;
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, anyhow, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use clap::Args;
use rmcp::model::{JsonObject, Tool};
use serde_json::{Map, Value, json};

use crate::server::Server;

const STRIP_PREFIX: &str = "meli_";
const APP_TAG: &str = "mercadolibre";

#[derive(Args)]
pub struct ToolsArgs {
    /// Filtra las columnas del catálogo.
    #[arg(long)]
    pub fields: Option<String>,
    #[arg(long, default_value_t = 100)]
    pub limit: usize,
    #[arg(long)]
    pub cursor: Option<String>,
    #[arg(long, value_enum)]
    pub format: Option<OutputFormat>,
    /// Filtra herramientas por texto en nombre, comando o descripción.
    #[arg(short, long)]
    pub search: Option<String>,
    /// Devuelve JSON compacto para agentes y scripts.
    #[arg(long)]
    pub json: bool,
    /// Indenta la salida JSON para lectura humana.
    #[arg(long)]
    pub pretty: bool,
}

#[derive(Args)]
pub struct DescribeArgs {
    #[arg(long)]
    pub json: bool,
    /// Nombre exacto de la herramienta (ej. meli_status) o alias corto (ej. status).
    pub tool: String,
    /// Indenta la salida JSON para lectura humana.
    #[arg(long)]
    pub pretty: bool,
}

#[derive(Args)]
pub struct ExecArgs {
    /// Valida los argumentos sin consultar la cuenta ni guardar cambios.
    #[arg(long, conflicts_with = "confirm")]
    pub dry_run: bool,
    /// Confirma una escritura autorizada.
    #[arg(long)]
    pub confirm: bool,
    /// Lee un objeto JSON por tubería.
    #[arg(long, conflicts_with_all=["params","params_file"])]
    pub stdin: bool,
    #[arg(long)]
    pub json: bool,
    #[arg(long, value_enum)]
    pub format: Option<OutputFormat>,
    /// Nombre exacto de la herramienta (ej. meli_my_items) o alias corto (ej. my-items).
    pub tool: String,
    /// Objeto JSON con argumentos de la herramienta.
    #[arg(long)]
    pub params: Option<String>,
    /// Ruta a un archivo JSON con argumentos de la herramienta.
    #[arg(long = "params-file")]
    pub params_file: Option<PathBuf>,
    /// Argumento clave=valor (repetible; valores JSON válidos se parsean automáticamente).
    #[arg(long = "arg")]
    pub args: Vec<String>,
    /// Campos a proyectar separados por coma (soporta rutas con punto, ej. id,title,shipping.status).
    #[arg(long)]
    pub fields: Option<String>,
    /// Guarda la salida completa en un archivo y devuelve solo un resumen compacto.
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Si la salida supera N caracteres, la guarda en disco y devuelve un resumen acotado (0 = sin límite).
    #[arg(long = "max-chars", default_value_t = 0)]
    pub max_chars: usize,
    /// Incluye base64 en bloques de imagen en lugar de solo la ruta guardada.
    #[arg(long = "include-base64")]
    pub include_base64: bool,
    /// Devuelve el sobre estructurado para integraciones CLI (ok/result).
    #[arg(long, hide = true)]
    pub envelope: bool,
    /// Indenta la salida JSON para lectura humana (por defecto: JSON compacto).
    #[arg(long)]
    pub pretty: bool,
}

pub fn slugify(tool_name: &str) -> String {
    let stripped = tool_name.strip_prefix(STRIP_PREFIX).unwrap_or(tool_name);
    stripped
        .replace(['_', '.'], "-")
        .trim_matches('-')
        .to_ascii_lowercase()
}

fn resolve_tool<'a>(tools: &'a [Tool], reference: &str) -> Result<&'a Tool> {
    if let Some(exact) = tools.iter().find(|t| t.name.as_ref() == reference) {
        return Ok(exact);
    }
    let norm = reference
        .trim()
        .replace(['_', '.'], "-")
        .trim_matches('-')
        .to_ascii_lowercase();
    if let Some(by_slug) = tools.iter().find(|t| slugify(t.name.as_ref()) == norm) {
        return Ok(by_slug);
    }
    bail!(
        "Herramienta desconocida '{reference}'. Usá `mercadolibre-mcp tools --search <texto>` para ver las disponibles."
    )
}

fn dump_json(value: &Value, pretty: bool) -> Result<String> {
    if pretty {
        Ok(serde_json::to_string_pretty(value)?)
    } else {
        output::to_compact_json(value).map_err(|e| anyhow!(e.message.clone()))
    }
}

fn save_temp(kind: &str, suffix: &str, bytes: &[u8]) -> Result<PathBuf> {
    let dir = dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("cli-craft")
        .join(APP_TAG)
        .join(kind);
    fs::create_dir_all(&dir)?;
    let mut f = tempfile::Builder::new().suffix(suffix).tempfile_in(dir)?;
    f.write_all(bytes)?;
    Ok(f.keep()?.1)
}

fn options(format: Option<OutputFormat>, json: bool) -> OutputOptions {
    OutputOptions {
        format: output::resolve_format(json || format.is_none(), format),
        fields: None,
        limit: 100,
        cursor: None,
        max_bytes: None,
        full: true,
        quiet: false,
        verbose: false,
    }
}

fn get_dotted<'a>(item: &'a Map<String, Value>, path: &str) -> Option<&'a Value> {
    let mut parts = path.split('.');
    let first = parts.next()?;
    let mut cur = item.get(first)?;
    for part in parts {
        cur = cur.as_object()?.get(part)?;
    }
    Some(cur)
}

fn project_object(item: &Map<String, Value>, fields: &[&str]) -> Value {
    let mut out = Map::new();
    for &field in fields {
        if field.contains('.') {
            if let Some(val) = get_dotted(item, field) {
                out.insert(field.to_owned(), val.clone());
            }
        } else if let Some(val) = item.get(field) {
            out.insert(field.to_owned(), val.clone());
        }
    }
    Value::Object(out)
}

fn project_fields(data: &Value, fields_csv: &str) -> Value {
    let fields: Vec<&str> = fields_csv
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if fields.is_empty() {
        return data.clone();
    }
    match data {
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|el| match el {
                    Value::Object(map) => project_object(map, &fields),
                    other => other.clone(),
                })
                .collect(),
        ),
        Value::Object(map) => {
            let direct = project_object(map, &fields);
            if direct.as_object().is_some_and(|m| !m.is_empty()) {
                return direct;
            }
            let mut out = Map::new();
            let mut projected_list = false;
            for (k, v) in map {
                if let Value::Array(list) = v
                    && list.first().is_some_and(Value::is_object)
                {
                    let projected: Vec<Value> = list
                        .iter()
                        .map(|el| match el {
                            Value::Object(m) => project_object(m, &fields),
                            other => other.clone(),
                        })
                        .collect();
                    out.insert(k.clone(), Value::Array(projected));
                    projected_list = true;
                } else if (!v.is_object() && !v.is_array())
                    || matches!(k.as_str(), "paging" | "pagination" | "meta" | "summary")
                {
                    out.insert(k.clone(), v.clone());
                }
            }
            if projected_list {
                Value::Object(out)
            } else {
                direct
            }
        }
        other => other.clone(),
    }
}

fn summarize_saved(path: &Path, raw_text: &str, data: &Value) -> Value {
    let mut summary = Map::new();
    summary.insert(
        "saved".to_owned(),
        Value::String(path.display().to_string()),
    );
    summary.insert("bytes".to_owned(), json!(raw_text.len()));
    summary.insert("chars".to_owned(), json!(raw_text.chars().count()));
    match data {
        Value::Array(items) => {
            summary.insert("type".to_owned(), json!("list"));
            summary.insert("count".to_owned(), json!(items.len()));
            if let Some(Value::Object(first)) = items.first() {
                let keys: Vec<Value> = first.keys().take(12).map(|k| json!(k)).collect();
                summary.insert("sample_keys".to_owned(), Value::Array(keys));
            }
        }
        Value::Object(map) => {
            summary.insert("type".to_owned(), json!("dict"));
            let keys: Vec<Value> = map.keys().take(16).map(|k| json!(k)).collect();
            summary.insert("keys".to_owned(), Value::Array(keys));
            for (k, v) in map {
                if let Value::Array(list) = v {
                    summary.insert(format!("{k}_count"), json!(list.len()));
                }
            }
        }
        _ => {
            summary.insert("type".to_owned(), json!("scalar"));
        }
    }
    Value::Object(summary)
}

fn parse_arguments(args: &ExecArgs, tool: &Tool) -> Result<JsonObject> {
    let mut map = JsonObject::new();
    if args.stdin {
        if std::io::stdin().is_terminal() {
            bail!("Pasá JSON por una tubería para usar --stdin");
        }
        let mut input = String::new();
        std::io::stdin()
            .take(16 * 1024 * 1024 + 1)
            .read_to_string(&mut input)?;
        if input.len() > 16 * 1024 * 1024 {
            bail!("Entrada mayor a 16 MiB");
        }
        map = serde_json::from_str(input.trim_start_matches('\u{feff}'))
            .context("--stdin requiere un objeto JSON")?;
    }
    if let Some(path) = &args.params_file {
        let content = fs::read_to_string(path)
            .with_context(|| format!("No se pudo leer {}", path.display()))?;
        let parsed: Value = serde_json::from_str(&content)
            .with_context(|| format!("JSON inválido en {}", path.display()))?;
        let obj = parsed
            .as_object()
            .ok_or_else(|| anyhow!("--params-file debe contener un objeto JSON"))?;
        for (k, v) in obj {
            map.insert(k.clone(), v.clone());
        }
    }
    if let Some(raw) = &args.params {
        let parsed: Value = serde_json::from_str(raw).context("JSON inválido en --params")?;
        let obj = parsed
            .as_object()
            .ok_or_else(|| anyhow!("--params debe ser un objeto JSON"))?;
        for (k, v) in obj {
            map.insert(k.clone(), v.clone());
        }
    }
    for kv in &args.args {
        let Some((k, v)) = kv.split_once('=') else {
            bail!("Formato inválido en --arg: se esperaba clave=valor");
        };
        let value = if tool
            .input_schema
            .get("properties")
            .and_then(|p| p.get(k))
            .is_some_and(|p| p["type"] == "string")
        {
            json!(v)
        } else {
            serde_json::from_str::<Value>(v).unwrap_or_else(|_| Value::String(v.to_owned()))
        };
        map.insert(k.to_owned(), value);
    }
    if let Some(props) = tool
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        && map.keys().any(|key| !props.contains_key(key))
    {
        bail!("Campo desconocido. Consultá describe para ver los parámetros válidos.");
    }
    Ok(map)
}

impl ToolsArgs {
    pub fn run(self) -> Result<ExitCode> {
        let server = Server::new(true)?;
        let filter = self.search.as_deref().map(str::to_ascii_lowercase);
        let mut rows = Vec::new();
        for tool in server.tools() {
            let name = tool.name.as_ref();
            let slug = slugify(name);
            let desc = tool
                .description
                .as_deref()
                .and_then(|d| d.lines().next())
                .unwrap_or_default();
            if let Some(ref q) = filter {
                let hay = format!("{name} {slug} {desc}").to_ascii_lowercase();
                if !hay.contains(q) {
                    continue;
                }
            }
            let short: String = desc.chars().take(100).collect();
            rows.push(json!({
                "command": slug,
                "tool": name,
                "description": short,
            }));
        }
        let mut opts = options(self.format, self.json);
        opts.limit = self.limit;
        opts.cursor = self.cursor;
        opts.fields = output::parse_fields(self.fields.as_deref());
        let rendered = output::render_paginated_list(
            &rows,
            &["command", "tool", "description"],
            "tools",
            &opts,
        )
        .map_err(|e| anyhow!(e.message.clone()))?;
        if opts.format == OutputFormat::Json {
            let page: Value = serde_json::from_str(&rendered)?;
            let result = json!({"name":APP_TAG,"count":page["total"],"tools":page["items"],"next_cursor":page["next_cursor"],"has_more":page["has_more"]});
            println!("{}", dump_json(&result, self.pretty)?);
        } else {
            println!("{rendered}");
        }
        Ok(ExitCode::SUCCESS)
    }
}

impl DescribeArgs {
    pub fn run(self) -> Result<ExitCode> {
        let server = Server::new(true)?;
        let tool = resolve_tool(server.tools(), &self.tool)?;
        let val = serde_json::to_value(tool)?;
        println!("{}", dump_json(&val, self.pretty)?);
        Ok(ExitCode::SUCCESS)
    }
}

impl ExecArgs {
    pub async fn run(self) -> Result<ExitCode> {
        let server = Server::new(true)?;
        let tool = resolve_tool(server.tools(), &self.tool)?;
        let tool_name = tool.name.to_string();
        let raw = parse_arguments(&self, tool)?;
        let args = server.arguments(&tool_name, Some(raw))?;
        let write = if tool_name == "meli_api_request" {
            crate::client::checked_path(args["path"].as_str().unwrap_or_default())?;
            args["method"] != "GET"
        } else {
            !tool
                .annotations
                .as_ref()
                .and_then(|a| a.read_only_hint)
                .unwrap_or(false)
        };
        if self.dry_run {
            println!(
                "{}",
                json!({"ok":true,"dry_run":true,"tool":tool_name,"requires_confirmation":write,"fields":args.as_object().map(|m|m.keys().collect::<Vec<_>>())})
            );
            return Ok(ExitCode::SUCCESS);
        }
        if write && !self.confirm {
            bail!(
                "La operación requiere --confirm. Revisá la solicitud con --dry-run y confirmá con el vendedor."
            );
        }
        let mut data = if tool_name == "meli_guia_imagen" {
            let bytes = crate::guidance::guide_image(args["numero"].as_i64().unwrap_or_default())?;
            let path = save_temp("images", ".png", bytes)?;
            let mut img =
                json!({"type":"image","path":path,"mimeType":"image/png","bytes":bytes.len()});
            if self.include_base64 {
                img["base64"] = json!(STANDARD.encode(bytes));
            }
            json!({"images":[img]})
        } else {
            server.execute(&tool_name, &args).await?
        };
        let failed = data["ok"] == false || data["complete"] == false;
        if self.envelope {
            data = json!({"ok":!failed,"result":{"isError":failed,"data":data}});
        }
        if failed {
            println!("{}", dump_json(&data, self.pretty)?);
            return Ok(ExitCode::FAILURE);
        }
        if let Some(ref fields_csv) = self.fields {
            data = project_fields(&data, fields_csv);
        }

        let opts = options(self.format, self.json);
        let rendered = if self.pretty && opts.format == OutputFormat::Json {
            dump_json(&data, true)?
        } else {
            output::render_value(&data, None, "describe", &opts)
                .map_err(|e| anyhow!(e.message.clone()))?
        };
        if let Some(ref out_path) = self.out {
            if let Some(parent) = out_path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            atomic_write_bytes(
                &std::path::absolute(out_path)?,
                format!("{rendered}\n").as_bytes(),
                true,
            )
            .map_err(|e| anyhow!(e.message.clone()))?;
            let summary = summarize_saved(out_path, &rendered, &data);
            println!("{}", dump_json(&summary, self.pretty)?);
            return Ok(ExitCode::SUCCESS);
        }

        let char_len = rendered.chars().count();
        if self.max_chars > 0 && char_len > self.max_chars {
            let spill = save_temp("outputs", ".txt", rendered.as_bytes())?;
            let preview: String = rendered.chars().take(self.max_chars.min(1200)).collect();
            let envelope = json!({
                "truncated": true,
                "saved_to": spill.display().to_string(),
                "total_chars": char_len,
                "max_chars": self.max_chars,
                "hint": "Use --fields or --out to filter before printing, or read saved_to.",
                "preview": preview,
            });
            println!("{}", dump_json(&envelope, self.pretty)?);
            return Ok(ExitCode::SUCCESS);
        }

        println!("{rendered}");
        Ok(ExitCode::SUCCESS)
    }
}
