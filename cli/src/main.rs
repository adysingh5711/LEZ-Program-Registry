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

/// Per-run network switches. The config file holds the defaults (all off); these win for one run.
#[derive(clap::Args, Default, Clone)]
pub struct NetFlags {
    /// Never contact a git forge (wins over --allow-git and the config)
    #[arg(long, global = true)]
    pub no_git: bool,
    /// No optional network at all: implies --no-git, no crates.io, no image pull
    #[arg(long, global = true)]
    pub offline: bool,
    /// `docker load` this builder image tarball instead of pulling the image
    #[arg(
        long,
        global = true,
        value_name = "TAR",
        conflicts_with = "allow_image_pull"
    )]
    pub builder_local: Option<std::path::PathBuf>,
    /// Allow cloning the source repository for this run
    #[arg(long, global = true)]
    pub allow_git: bool,
    /// Allow downloading Rust dependencies from crates.io for this run
    #[arg(long, global = true)]
    pub allow_crates_io: bool,
    /// Allow pulling the builder image for this run
    #[arg(long, global = true)]
    pub allow_image_pull: bool,
}

impl NetFlags {
    /// The flags that repeat this run's network permissions, for the re-run line of a report.
    pub fn repeat(&self) -> String {
        let mut s = String::new();
        for (on, f) in [
            (self.no_git, "--no-git"),
            (self.offline, "--offline"),
            (self.allow_git, "--allow-git"),
            (self.allow_crates_io, "--allow-crates-io"),
            (self.allow_image_pull, "--allow-image-pull"),
        ] {
            if on {
                s.push(' ');
                s.push_str(f);
            }
        }
        if let Some(t) = &self.builder_local {
            s.push_str(&format!(" --builder-local {}", t.display()));
        }
        s
    }

    /// The effective permissions: opt-ins add to the config, then --no-git and --offline take away.
    pub fn apply(&self, mut cfg: Config) -> Config {
        cfg.allow_git |= self.allow_git;
        cfg.allow_crates_io |= self.allow_crates_io;
        cfg.allow_image_pull |= self.allow_image_pull;
        if self.no_git || self.offline {
            cfg.allow_git = false;
        }
        if self.offline {
            cfg.allow_crates_io = false;
            cfg.allow_image_pull = false;
        }
        cfg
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
    #[command(flatten)]
    net: NetFlags,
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
    /// Check, publish or fetch a listing (icon, description, links)
    Listing {
        #[command(subcommand)]
        action: cmd::listing::Action,
    },
    /// Reproducible build of a local checkout
    Build(cmd::build::Cmd),
    /// Rebuild and compare a registered program
    Verify(cmd::verify::Cmd),
    /// Refresh the local index
    Sync(cmd::sync::Cmd),
    /// Re-host IDLs and source archives on your storage node
    Pin(cmd::pin::Cmd),
    /// Counts for adoption evidence
    Stats(cmd::stats::Cmd),
    /// Check the local setup
    Doctor,
    /// What this tool contacts besides your sequencer, and how to turn it off
    About,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Config { action } => {
            cmd::config::run(action, cli.network, cli.json).map(|()| ExitCode::SUCCESS)
        }
        Command::Register(c) => cmd::register::run(c, cli.network, cli.json),
        Command::Update(c) => cmd::update::run(c, cli.network, cli.json),
        Command::Apply(c) => cmd::apply::run(c, cli.network, cli.json),
        Command::Idl { action } => cmd::idl::run(action, cli.network, cli.json),
        Command::Listing { action } => cmd::listing::run(action, cli.network, cli.json),
        Command::Build(c) => cmd::build::run(c, cli.network, cli.json, &cli.net),
        Command::Show(c) => cmd::show::run(c, cli.network, cli.json),
        Command::List => cmd::list::run(cli.network, cli.json),
        Command::Search(c) => cmd::search::run(c, cli.network, cli.json),
        Command::Pin(c) => cmd::pin::run(c, cli.network, cli.json),
        Command::Stats(c) => cmd::stats::run(c, cli.network, cli.json),
        Command::Sync(c) => cmd::sync::run(c, cli.network, cli.json),
        Command::Verify(c) => cmd::verify::run(c, cli.network, cli.json, &cli.net),
        Command::Doctor => cmd::doctor::run(cli.network, cli.json),
        Command::About => cmd::about::run(cli.json),
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn net_flags_opt_in_then_offline_wins() {
        let base = Config::default();
        let f = NetFlags {
            allow_git: true,
            allow_crates_io: true,
            ..NetFlags::default()
        };
        let c = f.apply(base.clone());
        assert!(c.allow_git && c.allow_crates_io && !c.allow_image_pull);
        let c = NetFlags {
            no_git: true,
            ..f.clone()
        }
        .apply(base.clone());
        assert!(!c.allow_git && c.allow_crates_io);
        let c = NetFlags {
            offline: true,
            ..f.clone()
        }
        .apply(Config {
            allow_image_pull: true,
            ..base
        });
        assert!(!c.allow_git && !c.allow_crates_io && !c.allow_image_pull);
    }
}
