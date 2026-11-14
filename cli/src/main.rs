//! `lez-registry`: argument parsing and printing only. All logic lives in `registry_sdk`.

mod cmd;

use clap::{Parser, Subcommand, ValueEnum};
use registry_sdk::Config;
use std::process::ExitCode;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Network {
    Local,
    Testnet,
}

impl Network {
    /// The profile used while no config file exists.
    pub fn defaults(self) -> Config {
        match self {
            Network::Local => Config::local(&std::env::current_dir().unwrap_or_default()),
            Network::Testnet => Config::testnet(),
        }
    }
}

#[derive(Parser)]
#[command(name = "lez-registry", version, about = "LEZ program registry client")]
struct Cli {
    /// Profile used while no config file exists
    #[arg(long, global = true, value_enum, default_value = "local")]
    network: Network,
    /// Print JSON for tools
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show and change settings, trusted publishers and disclosures
    Config {
        #[command(subcommand)]
        action: cmd::config::Action,
    },
    /// Create a deployer or third-party entry
    Register(cmd::register::Cmd),
    /// Patch an entry you authored
    Update(cmd::update::Cmd),
    /// Register or update from lez-registry.toml
    Apply(cmd::apply::Cmd),
    /// Metadata, kind, freshness, IDL status, local mark
    Show(cmd::show::Cmd),
    /// Enumerate entries from the local index
    List,
    /// Search the local index
    Search(cmd::search::Cmd),
    /// Publish, fetch or check an IDL
    Idl {
        #[command(subcommand)]
        action: cmd::idl::Action,
    },
    /// Reproducible build of a local checkout
    Build(cmd::build::Cmd),
    /// Rebuild and compare a registered program
    Verify,
    /// Refresh the local index
    Sync(cmd::sync::Cmd),
    /// Re-host IDLs and source archives on your storage node
    Pin(cmd::pin::Cmd),
    /// Counts for adoption evidence
    Stats(cmd::stats::Cmd),
    /// Check the local setup
    Doctor,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Config { action } => cmd::config::run(action, cli.network, cli.json).map(|()| ExitCode::SUCCESS),
        Command::Register(c) => cmd::register::run(c, cli.network, cli.json),
        Command::Update(c) => cmd::update::run(c, cli.network, cli.json),
        Command::Apply(c) => cmd::apply::run(c, cli.network, cli.json),
        Command::Idl { action } => cmd::idl::run(action, cli.network, cli.json),
        Command::Build(c) => cmd::build::run(c, cli.network, cli.json),
        Command::Show(c) => cmd::show::run(c, cli.network, cli.json),
        Command::List => cmd::list::run(cli.network, cli.json),
        Command::Search(c) => cmd::search::run(c, cli.network, cli.json),
        Command::Pin(c) => cmd::pin::run(c, cli.network, cli.json),
        Command::Stats(c) => cmd::stats::run(c, cli.network, cli.json),
        Command::Sync(c) => cmd::sync::run(c, cli.network, cli.json),
        Command::Doctor => cmd::doctor::run(cli.network, cli.json),
        _ => {
            eprintln!("not yet");
            return ExitCode::from(1);
        }
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}
