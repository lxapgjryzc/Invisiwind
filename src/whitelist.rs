//! Whitelist mode: every top-level window is excluded from capture unless its executable is on
//! the whitelist. The list is keyed by executable name (e.g. `obs64.exe`) rather than by window,
//! so it survives restarts and covers windows that open later.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::{env, fs};
use tracing::warn;

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub enabled: bool,
    /// Lowercased executable file names.
    pub allowed: BTreeSet<String>,
}

fn config_path() -> Option<PathBuf> {
    let appdata = env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join("Invisiwind").join("whitelist.txt"))
}

impl Config {
    /// File format: an optional `enabled=true|false` line, then one executable name per line.
    /// Blank lines and lines starting with `#` are ignored.
    pub fn load() -> Config {
        let Some(path) = config_path() else {
            return Config::default();
        };
        let Ok(text) = fs::read_to_string(&path) else {
            return Config::default();
        };

        let mut config = Config::default();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match line.strip_prefix("enabled=") {
                Some(value) => config.enabled = value.trim() == "true",
                None => {
                    config.allowed.insert(line.to_lowercase());
                }
            }
        }
        config
    }

    pub fn save(&self) {
        let Some(path) = config_path() else {
            warn!("APPDATA is not set, whitelist not saved");
            return;
        };

        let mut text = String::from("# Invisiwind whitelist: one executable name per line\n");
        text.push_str(&format!("enabled={}\n", self.enabled));
        for exe in &self.allowed {
            text.push_str(exe);
            text.push('\n');
        }

        let result = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|_| fs::write(&path, text));
        if let Err(err) = result {
            warn!("could not save whitelist to {}: {}", path.display(), err);
        }
    }
}
