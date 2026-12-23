mod auth;
mod business;
mod catalog_audit;
mod cli_exec;
mod client;
mod commands;
mod doctor;
mod guidance;
mod http;
mod images;
mod installer;
mod onboarding;
mod output;
mod routes;
mod server;
mod state;
mod tools;
mod workflows;

use std::process::ExitCode;

use anyhow::Result;
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::{Value, json};

#[derive(Parser)]
#[command(
    version,
    name = "mercadolibre",
    about = "Mercado Libre · Comandos directos para vendedores. Usá schema NOMBRE o NOMBRE --help para consultar los parámetros."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Guía la conexión de Mercado Libre con Claude Code o Codex.
    Onboard,
    /// Guarda las credenciales de la aplicación.
    Setup(onboarding::SetupArgs),
    /// Autoriza la cuenta mediante OAuth.
    #[command(visible_alias = "login")]
    Authorize(onboarding::AuthorizeArgs),
    /// Arranca el servidor MCP.
    Serve(ServeArgs),
    /// Consulta la cuenta conectada.
    Check,
    /// Diagnostica la instalación y muestra el próximo paso.
    Doctor(doctor::DoctorArgs),
    /// Registra el servidor en tus clientes MCP.
    Install(installer::InstallArgs),
    /// Guía para crear la aplicación en el DevCenter.
    Devcenter(onboarding::DevcenterArgs),
    /// Muestra o rota el token del transporte HTTP.
    HttpToken(http::TokenArgs),
    /// Lista las herramientas disponibles (modo CLI nativo directo).
    Tools(cli_exec::ToolsArgs),
    /// Lista comandos o muestra los parámetros y tipos de uno.
    Schema(commands::SchemaArgs),
    /// Muestra la versión en JSON.
    Version {
        #[arg(long)]
        json: bool,
    },
    /// Muestra el esquema JSON de una herramienta.
    Describe(cli_exec::DescribeArgs),
    /// Ejecuta cualquier herramienta directamente en Rust (sin servidor MCP ni daemon).
    #[command(visible_alias = "call")]
    Exec {
        tool: String,
        #[command(flatten)]
        options: cli_exec::ExecArgs,
    },
}

#[derive(Clone, ValueEnum)]
enum Transport {
    Stdio,
    Http,
}

#[derive(Args)]
struct ServeArgs {
    #[arg(long, default_value = "stdio")]
    transport: Transport,
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    #[arg(long, default_value_t = 8765)]
    port: u16,
    #[arg(long = "allowed-host")]
    allowed_hosts: Vec<String>,
}

impl Command {
    fn json(&self) -> bool {
        match self {
            Self::Setup(args) => args.json,
            Self::Authorize(args) => args.json,
            Self::Schema(_) | Self::Version { .. } => true,
            Self::Doctor(args) => args.json,
            Self::Install(args) => args.json,
            Self::Devcenter(args) => args.json,
            Self::HttpToken(args) => args.json,
            Self::Tools(args) => args.json,
            Self::Describe(_) | Self::Exec { .. } => true,
            Self::Onboard | Self::Check | Self::Serve(_) => false,
        }
    }

    async fn run(self) -> Result<ExitCode> {
        match self {
            Self::Onboard => return onboarding::guided_install().await,
            Self::Setup(args) => args.run().await?,
            Self::Authorize(args) => args.run().await?,
            Self::Serve(args) => match args.transport {
                Transport::Stdio => server::Server::new(true)?.stdio().await?,
                Transport::Http => http::serve(&args.host, args.port, args.allowed_hosts).await?,
            },
            Self::Check => {
                let profile = client::Api::new().get("/users/me", Value::Null).await?;
                let nickname = profile["nickname"].as_str().unwrap_or("(sin nombre)");
                let id = profile
                    .get("id")
                    .map(Value::to_string)
                    .unwrap_or_else(|| "(desconocido)".into());
                println!("Conectado: usuario {nickname}, ID {id}.");
            }
            Self::Schema(args) => return args.run(),
            Self::Version { .. } => println!(
                "{}",
                json!({
                    "name": "mercadolibre",
                    "version": env!("CARGO_PKG_VERSION"),
                    "generator_version": "0.5.0",
                    "schema_version": "1",
                    "standard": "agent-first-cli-2026"
                })
            ),
            Self::Doctor(args) => return args.run().await,
            Self::Install(args) => return args.run().await,
            Self::Devcenter(args) => args.run().await?,
            Self::HttpToken(args) => args.run()?,
            Self::Tools(args) => return args.run(),
            Self::Describe(args) => return args.run(),
            Self::Exec { tool, options } => return options.run(&tool).await,
        }
        Ok(ExitCode::SUCCESS)
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    client::ensure_tls_provider();
    let mut argv: Vec<_> = std::env::args_os().collect();
    if argv.len() == 1 {
        argv.push("--help".into());
    }
    if argv.len() == 3
        && ((matches!(argv[1].to_str(), Some("--version" | "-V")) && argv[2] == "--json")
            || (argv[1] == "--json" && matches!(argv[2].to_str(), Some("--version" | "-V"))))
    {
        argv = vec![argv[0].clone(), "version".into(), "--json".into()];
    }
    let command = commands::parse(argv);
    let as_json = command.json();
    match command.run().await {
        Ok(code) => code,
        Err(error) => {
            if let Some(cli_err) = error.downcast_ref::<output::CliError>() {
                eprintln!("{}", cli_err.to_rfc9457_envelope());
                return ExitCode::from(cli_err.exit);
            }
            if as_json {
                eprintln!(
                    "{}",
                    output::CliError::operational(error.to_string()).to_rfc9457_envelope()
                );
            } else {
                eprintln!("{error}");
            }
            ExitCode::FAILURE
        }
    }
}
