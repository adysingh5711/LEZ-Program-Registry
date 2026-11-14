//! Network and policy configuration, stored as TOML.
//!
//! Account ids are written as base58 text, the same form the LEZ wallet prints.
//! Paths use `std` only: `$XDG_CONFIG_HOME/lez-registry/config.toml`, falling
//! back to `$HOME/.config/lez-registry/config.toml`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

pub type Id = [u8; 32];

pub const LOCAL_SEQUENCER: &str = "http://127.0.0.1:3040";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub sequencer_url: String,
    /// Path of `logosctl`. `None` means `logosctl` on `PATH` (env `LOGOSCTL` wins).
    pub storage_ctl: Option<String>,
    /// Exported as `LOGOSCTL_CONFIG_DIR` when set.
    pub storage_ctl_dir: Option<String>,
    #[serde(with = "b58")]
    pub registry_id: Id,
    pub allow_git: bool,
    pub allow_crates_io: bool,
    pub allow_image_pull: bool,
    #[serde(with = "b58_vec")]
    pub trusted_publishers: Vec<Id>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sequencer_url: LOCAL_SEQUENCER.into(),
            storage_ctl: None,
            storage_ctl_dir: None,
            registry_id: [0; 32],
            allow_git: false,
            allow_crates_io: false,
            allow_image_pull: false,
            trusted_publishers: vec![],
        }
    }
}

impl Config {
    /// Local stack under `root` (the repo): `registry_id` from `.lez/local/registry_id`
    /// when present, storage session in `.lez/storage/ctl`.
    pub fn local(root: &Path) -> Self {
        let registry_id = fs::read_to_string(root.join(".lez/local/registry_id"))
            .ok()
            .and_then(|s| parse_id(s.trim()))
            .unwrap_or([0; 32]);
        Self {
            registry_id,
            storage_ctl_dir: Some(root.join(".lez/storage/ctl").to_string_lossy().into()),
            ..Self::default()
        }
    }

    /// Testnet profile. The sequencer URL and registry id are filled in at P6-01.
    pub fn testnet() -> Self {
        Self {
            sequencer_url: String::new(),
            ..Self::default()
        }
    }

    /// `logosctl` to run: env `LOGOSCTL`, then `storage_ctl`, then `logosctl`.
    pub fn storage_ctl_bin(&self) -> String {
        self.storage_ctl_bin_with(env::var("LOGOSCTL").ok())
    }

    pub fn storage_ctl_bin_with(&self, env_logosctl: Option<String>) -> String {
        env_logosctl
            .filter(|s| !s.is_empty())
            .or_else(|| self.storage_ctl.clone())
            .unwrap_or_else(|| "logosctl".into())
    }

    pub fn is_trusted(&self, author: &Id) -> bool {
        self.trusted_publishers.contains(author)
    }

    /// A missing file gives defaults. A malformed file is an error.
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(s) => toml::from_str(&s).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let s = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, s)
    }
}

/// Where the config file lives, from the two env values (pure, for tests).
pub fn config_path_from(xdg: Option<String>, home: Option<String>) -> Option<PathBuf> {
    let base = match xdg.filter(|s| !s.is_empty()) {
        Some(x) => PathBuf::from(x),
        None => PathBuf::from(home.filter(|s| !s.is_empty())?).join(".config"),
    };
    Some(base.join("lez-registry").join("config.toml"))
}

pub fn config_path() -> Option<PathBuf> {
    config_path_from(env::var("XDG_CONFIG_HOME").ok(), env::var("HOME").ok())
}

pub fn parse_id(s: &str) -> Option<Id> {
    bs58::decode(s).into_vec().ok()?.try_into().ok()
}

fn id_text(id: &Id) -> String {
    bs58::encode(id).into_string()
}

mod b58 {
    use super::*;
    use serde::{Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(id: &Id, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&id_text(id))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Id, D::Error> {
        let t = String::deserialize(d)?;
        parse_id(&t).ok_or_else(|| D::Error::custom(format!("not a 32-byte base58 id: {t}")))
    }
}

mod b58_vec {
    use super::*;
    use serde::{Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(v: &[Id], s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(v.iter().map(id_text))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Id>, D::Error> {
        Vec::<String>::deserialize(d)?
            .iter()
            .map(|t| {
                parse_id(t).ok_or_else(|| D::Error::custom(format!("not a 32-byte base58 id: {t}")))
            })
            .collect()
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;

    #[test]
    fn defaults_deny_everything() {
        let c = Config::default();
        assert!(!c.allow_git && !c.allow_crates_io && !c.allow_image_pull);
        assert!(c.trusted_publishers.is_empty());
        assert_eq!(c.storage_ctl_bin_with(None), "logosctl");
    }

    #[test]
    fn missing_file_gives_defaults() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(
            Config::load(&d.path().join("nope.toml")).unwrap(),
            Config::default()
        );
    }

    #[test]
    fn save_load_round_trip() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a/b/config.toml");
        let c = Config {
            sequencer_url: "http://x:1".into(),
            storage_ctl: Some("/bin/logosctl".into()),
            storage_ctl_dir: Some("/tmp/c".into()),
            registry_id: [7; 32],
            allow_git: true,
            trusted_publishers: vec![[1; 32], [2; 32]],
            ..Config::default()
        };
        c.save(&p).unwrap();
        let back = Config::load(&p).unwrap();
        assert_eq!(back, c);
        assert!(back.is_trusted(&[2; 32]) && !back.is_trusted(&[3; 32]));
    }

    #[test]
    fn partial_file_fills_defaults_and_bad_id_errors() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("c.toml");
        fs::write(&p, "allow_git = true\n").unwrap();
        let c = Config::load(&p).unwrap();
        assert!(c.allow_git && c.sequencer_url == LOCAL_SEQUENCER);
        fs::write(&p, "registry_id = \"nope\"\n").unwrap();
        assert!(Config::load(&p).is_err());
    }

    #[test]
    fn path_prefers_xdg_then_home() {
        let s = |x: &str| Some(x.to_string());
        assert_eq!(
            config_path_from(s("/x"), s("/h")).unwrap(),
            PathBuf::from("/x/lez-registry/config.toml")
        );
        assert_eq!(
            config_path_from(None, s("/h")).unwrap(),
            PathBuf::from("/h/.config/lez-registry/config.toml")
        );
        assert!(config_path_from(None, None).is_none());
    }

    #[test]
    fn logosctl_env_wins() {
        let c = Config {
            storage_ctl: Some("/cfg".into()),
            ..Config::default()
        };
        assert_eq!(c.storage_ctl_bin_with(Some("/env".into())), "/env");
        assert_eq!(c.storage_ctl_bin_with(None), "/cfg");
    }

    #[test]
    fn local_profile_reads_registry_id() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join(".lez/local")).unwrap();
        fs::write(
            d.path().join(".lez/local/registry_id"),
            format!("{}\n", id_text(&[9; 32])),
        )
        .unwrap();
        let c = Config::local(d.path());
        assert_eq!(c.registry_id, [9; 32]);
        assert!(c.storage_ctl_dir.unwrap().ends_with(".lez/storage/ctl"));
        assert_eq!(Config::local(&d.path().join("none")).registry_id, [0; 32]);
    }
}
