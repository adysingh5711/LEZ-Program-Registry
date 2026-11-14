//! `config show | set <key> <value> | trust <id> | untrust <id>`.

use crate::Network;
use clap::Subcommand;
use registry_sdk::config::{config_path, parse_id};
use registry_sdk::{Config, DISCLOSURES};
use serde_json::{Value, json};
use std::path::Path;

#[derive(Subcommand)]
pub enum Action {
    /// Print every setting, the trusted publishers and the network disclosures
    Show,
    /// Set one field (sequencer_url, storage_ctl, storage_ctl_dir, registry_id, allow_git, allow_crates_io, allow_image_pull)
    Set { key: String, value: String },
    /// Trust a publisher (base58 account id)
    Trust { id: String },
    /// Stop trusting a publisher
    Untrust { id: String },
}

const KEYS: [&str; 7] = [
    "sequencer_url",
    "storage_ctl",
    "storage_ctl_dir",
    "registry_id",
    "allow_git",
    "allow_crates_io",
    "allow_image_pull",
];

/// `value` is "none" or empty to clear an optional path. Serde validates ids.
pub fn set_key(cfg: &Config, key: &str, value: &str) -> Result<Config, String> {
    if !KEYS.contains(&key) {
        return Err(format!("unknown key `{key}`; keys: {}", KEYS.join(", ")));
    }
    let v = if key.starts_with("allow_") {
        Value::Bool(
            value
                .parse()
                .map_err(|_| format!("`{key}` takes true or false"))?,
        )
    } else if matches!(key, "storage_ctl" | "storage_ctl_dir")
        && (value.is_empty() || value == "none")
    {
        Value::Null
    } else {
        Value::String(value.into())
    };
    let mut j = serde_json::to_value(cfg).expect("config serializes");
    j[key] = v;
    serde_json::from_value(j).map_err(|e| e.to_string())
}

fn id_arg(s: &str) -> Result<[u8; 32], String> {
    parse_id(s).ok_or_else(|| format!("not a 32-byte base58 id: {s}"))
}

fn print_show(cfg: &Config, path: &Path, network: Network, as_json: bool) {
    let c = serde_json::to_value(cfg).expect("config serializes");
    if as_json {
        let disclosures: Vec<_> = DISCLOSURES
            .iter()
            .map(|(what, off)| json!({"what": what, "off_switch": off}))
            .collect();
        let out = json!({
            "network": format!("{network:?}").to_lowercase(),
            "config_path": path,
            "config": c,
            "trusted_publishers": c["trusted_publishers"],
            "disclosures": disclosures,
        });
        println!("{}", serde_json::to_string_pretty(&out).expect("json"));
        return;
    }
    println!(
        "config file: {}{}",
        path.display(),
        if path.exists() {
            ""
        } else {
            " (not written yet)"
        }
    );
    for (k, v) in c.as_object().expect("object") {
        if k != "trusted_publishers" {
            println!("{k} = {v}");
        }
    }
    println!("trusted_publishers ({}):", cfg.trusted_publishers.len());
    for t in c["trusted_publishers"].as_array().expect("array") {
        println!("  {}", t.as_str().unwrap_or_default());
    }
    println!("network uses beyond your sequencer (each has an off switch):");
    for (what, off) in DISCLOSURES {
        println!("  {what} Off: {off}");
    }
}

pub fn run(action: Action, network: Network, as_json: bool) -> Result<(), String> {
    let path = config_path().ok_or("no $HOME or $XDG_CONFIG_HOME for the config file")?;
    let io = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut cfg = if path.exists() {
        Config::load(&path).map_err(io)?
    } else {
        network.defaults()
    };
    match action {
        Action::Show => {
            print_show(&cfg, &path, network, as_json);
            return Ok(());
        }
        Action::Set { key, value } => cfg = set_key(&cfg, &key, &value)?,
        Action::Trust { id } => {
            let id = id_arg(&id)?;
            if !cfg.trusted_publishers.contains(&id) {
                cfg.trusted_publishers.push(id);
            }
        }
        Action::Untrust { id } => {
            let id = id_arg(&id)?;
            cfg.trusted_publishers.retain(|t| *t != id);
        }
    }
    cfg.save(&path).map_err(io)?;
    print_show(&cfg, &path, network, as_json);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_validates_keys_values_and_ids() {
        let c = Config::default();
        assert!(set_key(&c, "allow_git", "true").unwrap().allow_git);
        assert!(set_key(&c, "allow_git", "yes").is_err());
        assert!(set_key(&c, "nope", "x").is_err());
        assert!(set_key(&c, "registry_id", "not-an-id").is_err());
        let c = set_key(&c, "storage_ctl", "/bin/logosctl").unwrap();
        assert_eq!(c.storage_ctl.as_deref(), Some("/bin/logosctl"));
        assert_eq!(
            set_key(&c, "storage_ctl", "none").unwrap().storage_ctl,
            None
        );
    }
}
