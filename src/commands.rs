//! Direct command and flag names generated from tools/list with Cli-craft 0.2.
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
        // Keep the old paginated envelope when callers request catalog options.
        if self.list.limit.is_some()
            || self.list.cursor.is_some()
            || self.list.format.is_some()
            || self.list.search.is_some()
            || self.list.fields.is_some()
        {
            return self.list.run();
        }
        let server = Server::new(true)?;
        let rows: Vec<_> = server.tools().iter().map(|tool| {
            let summary: String = tool.description.as_deref().unwrap_or_default().chars().take(155).collect();
            json!({
                "command":cli_exec::slugify(&tool.name),
                "summary":summary,
                "destructive":tool.annotations.as_ref().and_then(|a|a.destructive_hint).unwrap_or(false)
            })
        }).collect();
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
    println!(
        "{}",
        json!({
            "command":command, "tool":tool.name,"summary":tool.description,
            "flags":op.flags, "input_schema":tool.input_schema,
            "destructive":tool.annotations.as_ref().and_then(|a|a.destructive_hint).unwrap_or(false),
            "annotations":tool.annotations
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
    let matches = cli.get_matches_from(argv);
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
