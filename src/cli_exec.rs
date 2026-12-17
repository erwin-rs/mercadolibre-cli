use crate::output::{self, CliError, OutputFormat};
use std::fs;
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use clap::Args;
use rmcp::model::{JsonObject, Tool};
use serde_json::{Map, Value, json};

use crate::server::Server;

const STRIP_PREFIX: &str = "meli_";

#[derive(Args)]
pub struct ToolsArgs {
    /// Filtra las columnas del catálogo.
    #[arg(long)]
    pub fields: Option<String>,
    #[arg(long)]
    pub limit: Option<usize>,
    #[arg(long)]
    pub cursor: Option<String>,
    #[arg(long, value_enum)]
    pub format: Option<OutputFormat>,
    /// Filtra herramientas por texto en nombre, comando o descripción.
    #[arg(short, long)]
    pub search: Option<String>,
    /// Máximo de bytes de salida. Si se supera devuelve un sobre truncado con size_hint.
    #[arg(long)]
    pub max_bytes: Option<usize>,
    /// Omite el límite --max-bytes.
    #[arg(long)]
    pub full: bool,
    /// Diagnóstico adicional en stderr (nunca en stdout).
    #[arg(short, long)]
    pub verbose: bool,
    /// Suprime diagnósticos no esenciales en stderr.
    #[arg(short, long)]
    pub quiet: bool,
    /// Compatibilidad con agentes sin terminal interactiva.
    #[arg(long, hide = true)]
    pub no_input: bool,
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
    #[arg(long, visible_alias = "yes")]
    pub confirm: bool,
    /// Lee un objeto JSON por tubería.
    #[arg(long, conflicts_with_all=["params","params_file"])]
    pub stdin: bool,
    #[arg(long)]
    pub json: bool,
    #[arg(long, value_enum)]
    pub format: Option<OutputFormat>,
    /// Muestra el esquema y las opciones del comando sin ejecutarlo.
    #[arg(long)]
    pub describe: bool,
    /// Máximo de bytes de salida. Si se supera devuelve un sobre truncado con size_hint.
    #[arg(long)]
    pub max_bytes: Option<usize>,
    /// Omite el límite --max-bytes.
    #[arg(long)]
    pub full: bool,
    /// Diagnóstico adicional en stderr (nunca en stdout).
    #[arg(short, long)]
    pub verbose: bool,
    /// Suprime diagnósticos no esenciales en stderr.
    #[arg(short, long)]
    pub quiet: bool,
    /// Cantidad de elementos a mostrar cuando el resultado es una lista.
    #[arg(long)]
    pub page_size: Option<usize>,
    /// Desplazamiento local en una lista de resultados.
    #[arg(long, default_value_t = 0)]
    pub offset: usize,
    /// Compatibilidad con agentes sin terminal interactiva.
    #[arg(long, hide = true)]
    pub no_input: bool,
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

pub(crate) fn resolve_tool<'a>(tools: &'a [Tool], reference: &str) -> Result<&'a Tool> {
    if let Some(exact) = tools.iter().find(|t| t.name.as_ref() == reference) {
        return Ok(exact);
    }
    let norm = reference
        .trim()
        .replace(['_', '.'], "-")
        .trim_matches('-')
        .to_ascii_lowercase();
    let norm = norm.strip_prefix("meli-").unwrap_or(&norm);
    if let Some(by_slug) = tools.iter().find(|t| slugify(t.name.as_ref()) == norm) {
        return Ok(by_slug);
    }
    Err(CliError::not_found(
        "COMMAND_NOT_FOUND",
        format!(
            "Herramienta desconocida '{reference}'. Usá `mercadolibre tools --search <texto>` para ver las disponibles."
        ),
    )
    .into())
}

fn dump_json(value: &Value, pretty: bool) -> Result<String> {
    if pretty {
        Ok(serde_json::to_string_pretty(value)?)
    } else {
        Ok(serde_json::to_string(value)?)
    }
}

fn save_temp(kind: &str, suffix: &str, bytes: &[u8]) -> Result<PathBuf> {
    let dir = dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join(crate::state::CLI)
        .join(kind);
    fs::create_dir_all(&dir)?;
    let mut f = tempfile::Builder::new().suffix(suffix).tempfile_in(dir)?;
    f.write_all(bytes)?;
    Ok(f.keep()?.1)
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
            return Err(CliError::invalid("Pasá JSON por una tubería para usar --stdin").into());
        }
        let mut input = String::new();
        std::io::stdin()
            .take(16 * 1024 * 1024 + 1)
            .read_to_string(&mut input)?;
        if input.len() > 16 * 1024 * 1024 {
            return Err(CliError::invalid("Entrada mayor a 16 MiB").into());
        }
        map = serde_json::from_str(input.trim_start_matches('\u{feff}'))
            .map_err(|e| CliError::invalid(format!("--stdin requiere un objeto JSON: {e}")))?;
    }
    if let Some(path) = &args.params_file {
        let content = fs::read_to_string(path).map_err(|e| {
            CliError::invalid_code(
                "PARAMS_FILE_ERROR",
                format!("No se pudo leer {}: {e}", path.display()),
            )
        })?;
        let parsed: Value = serde_json::from_str(&content)
            .map_err(|e| CliError::invalid(format!("JSON inválido en {}: {e}", path.display())))?;
        let obj = parsed
            .as_object()
            .ok_or_else(|| CliError::invalid("--params-file debe contener un objeto JSON"))?;
        for (k, v) in obj {
            map.insert(k.clone(), v.clone());
        }
    }
    if let Some(raw) = &args.params {
        let parsed: Value = serde_json::from_str(raw)
            .map_err(|e| CliError::invalid(format!("JSON inválido en --params: {e}")))?;
        let obj = parsed
            .as_object()
            .ok_or_else(|| CliError::invalid("--params debe ser un objeto JSON"))?;
        for (k, v) in obj {
            map.insert(k.clone(), v.clone());
        }
    }
    for kv in &args.args {
        let Some((k, v)) = kv.split_once('=') else {
            return Err(
                CliError::invalid("Formato inválido en --arg: se esperaba clave=valor").into(),
            );
        };
        let value = if tool
            .input_schema
            .get("properties")
            .and_then(|p| p.get(k))
            .is_some_and(|p| crate::commands::field_type(p) == "string")
        {
            json!(v)
        } else {
            serde_json::from_str::<Value>(v).unwrap_or_else(|_| Value::String(v.to_owned()))
        };
        if map.insert(k.to_owned(), value).is_some() {
            return Err(
                CliError::invalid_code("DUPLICATE_OPTION", format!("Campo repetido: {k}")).into(),
            );
        }
    }
    if let Some(props) = tool
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        && map.keys().any(|key| !props.contains_key(key))
    {
        return Err(CliError::invalid(
            "Campo desconocido. Consultá `mercadolibre schema` para ver los parámetros válidos.",
        )
        .into());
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
            let destructive = tool
                .annotations
                .as_ref()
                .and_then(|a| a.destructive_hint)
                .unwrap_or(false);
            rows.push(json!({
                "command": slug,
                "tool": name,
                "description": short,
                "summary": short,
                "destructive": destructive,
            }));
        }
        if self.verbose && !self.quiet {
            eprintln!("[mercadolibre] listing {} commands", rows.len());
        }
        println!("{}", output::catalog(self, &rows)?);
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
    pub async fn run(self, reference: &str) -> Result<ExitCode> {
        let server = Server::new(true)?;
        let tool = resolve_tool(server.tools(), reference)?;
        if self.describe {
            return crate::commands::schema(tool);
        }
        let tool_name = tool.name.to_string();
        let slug = slugify(&tool_name);
        let raw = parse_arguments(&self, tool)?;
        let args = server.arguments(&tool_name, Some(raw)).map_err(|e| {
            CliError::invalid(e.to_string()).with_hint(format!(
                "Consultá `mercadolibre schema {slug}` para ver los parámetros."
            ))
        })?;
        let write = if tool_name == "meli_api_request" {
            crate::client::checked_path(args["path"].as_str().unwrap_or_default())
                .map_err(|e| CliError::invalid_code("INVALID_PATH", e.to_string()))?;
            args["method"] != "GET"
        } else {
            !tool
                .annotations
                .as_ref()
                .and_then(|a| a.read_only_hint)
                .unwrap_or(false)
        };
        if self.dry_run {
            let mut action = json!({
                "op": "native",
                "command": slug,
                "tool": tool_name,
                "requires_confirmation": write,
            });
            if tool_name == "meli_api_request" {
                action["method"] = args["method"].clone();
                action["path"] = args["path"].clone();
            }
            println!(
                "{}",
                json!({
                    "ok": true,
                    "dry_run": true,
                    "backend": "native",
                    "command": slug,
                    "tool": tool_name,
                    "requires_confirmation": write,
                    "fields": args.as_object().map(|m| m.keys().collect::<Vec<_>>()),
                    "planned_actions": [action],
                })
            );
            return Ok(ExitCode::SUCCESS);
        }
        if write && !self.confirm {
            return Err(CliError::invalid_code(
                "CONFIRMATION_REQUIRED",
                "La operación requiere --confirm. Revisá la solicitud con --dry-run y confirmá con el vendedor.",
            )
            .with_hint(format!(
                "Simulá primero con `mercadolibre {slug} --dry-run` y agregá `--confirm` (o `--yes`) tras autorización."
            ))
            .into());
        }
        if self.verbose && !self.quiet {
            eprintln!("[mercadolibre] executing '{slug}'");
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
        if let Some(list) = data.as_array_mut() {
            let count = self.page_size.unwrap_or(list.len());
            *list = std::mem::take(list)
                .into_iter()
                .skip(self.offset)
                .take(count)
                .collect();
        }
        if let Some(ref fields_csv) = self.fields {
            data = project_fields(&data, fields_csv);
        }

        let rendered = output::value(&data, self.format, self.json, self.pretty)?;
        if let Some(ref out_path) = self.out {
            if let Some(parent) = out_path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            output::save(out_path, &rendered)?;
            let summary = summarize_saved(out_path, &rendered, &data);
            println!("{}", dump_json(&summary, self.pretty)?);
            return Ok(ExitCode::SUCCESS);
        }

        if let Some(max_bytes) = self.max_bytes
            && !self.full
            && rendered.len() > max_bytes
        {
            if self.format == Some(OutputFormat::Ndjson)
                && let Some(items) = data.as_array()
            {
                println!("{}", output::truncate_ndjson(items, max_bytes));
            } else if let Some(items) = data.as_array() {
                println!(
                    "{}",
                    output::format_truncated_array(items, max_bytes, rendered.len())
                );
            } else {
                println!(
                    "{}",
                    output::truncate_object_notice(max_bytes, rendered.len())
                );
            }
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
