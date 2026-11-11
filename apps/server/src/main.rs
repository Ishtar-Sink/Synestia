//! Binário do Synestia: `serve`, `openapi`, `backup` e `restore`.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use synestia_server::config::Config;

#[derive(Parser)]
#[command(name = "synestia-server", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Sobe o servidor.
    Serve,
    /// Imprime o contrato `OpenAPI`.
    Openapi,
    /// Faz o backup do banco e dos arquivos.
    Backup {
        #[arg(long)]
        out: PathBuf,
    },
    /// Restaura um backup.
    Restore {
        #[arg(long)]
        from: PathBuf,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Serve => {
            let config = match Config::from_env() {
                Ok(config) => config,
                Err(e) => {
                    eprintln!("erro: {e}");
                    return ExitCode::FAILURE;
                }
            };
            synestia_server::telemetry::init(&config.log_level);
            match synestia_server::serve(config).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Openapi => match synestia_server::http::router::openapi().to_pretty_json() {
            Ok(json) => {
                println!("{json}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("erro: {e}");
                ExitCode::FAILURE
            }
        },
        // TODO(TASK-14): backup e restauração do banco e dos arquivos
        Command::Backup { out: _ } | Command::Restore { from: _ } => {
            eprintln!("erro: comando ainda não implementado");
            ExitCode::from(2)
        }
    }
}
