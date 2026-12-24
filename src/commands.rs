//! Direct command and flag names aligned with Cli-craft 0.6.0.
//! The checked-in mapping dispatches to Rust in-process, without a transport.
use crate::{
    Cli, Command,
    cli_exec::{self, ExecArgs, ToolsArgs},
    server::Server,
};
use anyhow::Result;
use clap::{Arg, Args, CommandFactory, FromArgMatches};
use rmcp::model::Tool;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, ffi::OsString, process::ExitCode};

#[derive(Deserialize)]
struct Operation {
    tool: String,
    flags: BTreeMap<String, String>,
}

fn commands() -> BTreeMap<String, Operation> {
    serde_json::from_str(include_str!("data/commands.json")).expect("invalid command map")
}

pub(crate) fn field_type(field: &Value) -> &str {
    field["type"]
        .as_str()
        .or_else(|| field["anyOf"][0]["type"].as_str())
        .unwrap_or("json")
}

#[derive(Args)]
pub struct SchemaArgs {
    /// Nombre corto, por ejemplo shipment-history.
    command: Option<String>,
    #[command(flatten)]
    list: ToolsArgs,
}

impl SchemaArgs {
    pub fn run(self) -> Result<ExitCode> {
        if let Some(name) = self.command {
            let server = Server::new(true)?;
            return schema(cli_exec::resolve_tool(server.tools(), &name)?);
        }
        // Keep the paginated catalog envelope when callers request catalog options.
        if self.list.limit.is_some()
            || self.list.cursor.is_some()
            || self.list.format.is_some()
            || self.list.search.is_some()
            || self.list.fields.is_some()
            || self.list.max_bytes.is_some()
        {
            return self.list.run();
        }
        if self.list.verbose && !self.list.quiet {
            eprintln!("[mercadolibre] listing schema catalog");
        }
        let server = Server::new(true)?;
        let rows: Vec<_> = server
            .tools()
            .iter()
            .map(|tool| {
                let summary: String = tool
                    .description
                    .as_deref()
                    .unwrap_or_default()
                    .chars()
                    .take(155)
                    .collect();
                json!({
                    "command":cli_exec::slugify(&tool.name),
                    "summary":summary,
                    "destructive":tool.annotations.as_ref().and_then(|a|a.destructive_hint)
                })
            })
            .collect();
        println!(
            "{}",
            crate::output::value(&Value::Array(rows), None, true, self.list.pretty)?
        );
        Ok(ExitCode::SUCCESS)
    }
}

pub fn schema(tool: &Tool) -> Result<ExitCode> {
    let command = cli_exec::slugify(&tool.name);
    let op = &commands()[&command];
    let read_only = tool
        .annotations
        .as_ref()
        .and_then(|a| a.read_only_hint)
        .unwrap_or(false);
    // An undeclared effect stays null: `false` would tell an agent that it is safe.
    let destructive = tool.annotations.as_ref().and_then(|a| a.destructive_hint);
    let idempotent = tool
        .annotations
        .as_ref()
        .and_then(|a| a.idempotent_hint)
        .unwrap_or(read_only);
    let open_world = tool
        .annotations
        .as_ref()
        .and_then(|a| a.open_world_hint)
        .unwrap_or(true);
    let requires_confirmation = if tool.name.as_ref() == "meli_api_request" {
        true
    } else {
        !read_only
    };
    let example = if tool
        .input_schema
        .get("required")
        .and_then(Value::as_array)
        .is_some_and(|r| !r.is_empty())
    {
        format!("mercadolibre {command} --params '{{...}}' --dry-run --json")
    } else {
        format!("mercadolibre {command} --dry-run --json")
    };
    println!(
        "{}",
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "command": command,
            "tool": tool.name,
            "summary": tool.description,
            "flags": op.flags,
            "input_schema": tool.input_schema,
            "output_schema": {
                "type": ["object", "array", "string", "number", "boolean", "null"],
                "description": "JSON result returned by the Mercado Libre native backend."
            },
            "exit_codes": {
                "0": "Success",
                "1": "Operational or backend error",
                "2": "Usage error (unknown option, missing value, unknown command)",
                "3": "Validation error (schema mismatch, invalid field mask, missing --confirm/--yes)",
                "4": "Authentication or permission error",
                "5": "Transient transport or rate-limit error (retryable for reads; check the state before repeating a write)",
                "6": "Command or resource not found"
            },
            "input_examples": [example],
            "next_actions": [
                "mercadolibre schema",
                format!("mercadolibre {command} --help")
            ],
            "destructive": destructive,
            "annotations": {
                "read_only": read_only,
                "destructive": destructive,
                "idempotent": idempotent,
                "open_world": open_world,
                "requires_confirmation": requires_confirmation,
                "readOnlyHint": read_only,
                "destructiveHint": destructive,
                "idempotentHint": idempotent,
                "openWorldHint": open_world,
            }
        })
    );
    Ok(ExitCode::SUCCESS)
}

pub(super) fn parse(argv: Vec<OsString>) -> Command {
    let operations = commands();
    let first = argv[1].to_string_lossy();
    let show_all = matches!(first.as_ref(), "--help" | "-h" | "help");
    let mut cli = Cli::command();
    // Only assemble dynamic options for the selected operation or the help page.
    let mut contract = None;
    for (name, op) in &operations {
        let alias = op.tool.replace('_', "-");
        if !show_all && first != *name && first != op.tool && first != alias {
            continue;
        }
        let tools: &Value = contract.get_or_insert_with(|| {
            serde_json::from_str(include_str!("data/mcp_contract.json")).expect("invalid contract")
        });
        let tool = tools["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == op.tool)
            .expect("unmapped command");
        let schema = &tool["inputSchema"];
        let mut sub = ExecArgs::augment_args(
            clap::Command::new(name.clone())
                .alias(op.tool.clone())
                .alias(alias)
                .about(tool["description"].as_str().unwrap_or_default().to_owned()),
        );
        for (flag, key) in &op.flags {
            let field = &schema["properties"][key];
            let kind = field_type(field);
            let required = schema["required"]
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v == key));
            let mut arg = Arg::new(flag.clone())
                .long(flag.clone())
                .value_name(kind.to_owned())
                .help_heading("Parámetros")
                .help(if required { "Obligatorio" } else { "Opcional" })
                .conflicts_with_all(["params", "params_file", "stdin", "args"]);
            if kind == "boolean" {
                arg = arg.num_args(0..=1).default_missing_value("true");
            }
            sub = sub.arg(arg);
        }
        cli = cli.subcommand(sub);
    }
    let matches = match cli.try_get_matches_from(argv) {
        Ok(m) => m,
        Err(e) => {
            if matches!(
                e.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) {
                e.exit();
            }
            let code = match e.kind() {
                clap::error::ErrorKind::UnknownArgument => "UNKNOWN_OPTION",
                clap::error::ErrorKind::InvalidSubcommand => "UNKNOWN_COMMAND",
                _ => "USAGE_ERROR",
            };
            let msg = e.to_string();
            let err = crate::output::CliError::new(2, code, "usage", msg.trim());
            eprintln!("{}", err.to_rfc9457_envelope());
            std::process::exit(2);
        }
    };
    if let Some((name, args)) = matches.subcommand()
        && let Some(op) = operations.get(name)
    {
        let mut options = ExecArgs::from_arg_matches(args).unwrap_or_else(|e| e.exit());
        for (flag, key) in &op.flags {
            if let Some(raw) = args.get_one::<String>(flag) {
                options.args.push(format!("{key}={raw}"));
            }
        }
        return Command::Exec {
            tool: op.tool.clone(),
            options,
        };
    }
    Cli::from_arg_matches(&matches)
        .unwrap_or_else(|e| e.exit())
        .command
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_tool_declares_an_honest_effect() {
        for tool in Server::new(true).unwrap().tools() {
            let hints = tool.annotations.as_ref().unwrap();
            let read = hints.read_only_hint.unwrap();
            assert!(!(read && hints.destructive_hint.unwrap()), "{}", tool.name);
        }
    }
    #[test]
    fn command_map_covers_every_tool_and_parameter() {
        let server = Server::new(true).unwrap();
        let catalog = commands();
        assert_eq!(server.tools().len(), catalog.len());
        for tool in server.tools() {
            let command = &catalog[&cli_exec::slugify(&tool.name)];
            assert_eq!(command.tool, tool.name);
            let properties = tool.input_schema["properties"].as_object().unwrap();
            assert_eq!(command.flags.len(), properties.len());
            assert!(
                properties
                    .keys()
                    .all(|key| command.flags.values().any(|v| v == key))
            );
        }
    }
}
