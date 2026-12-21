use crate::rule::Rules;
use serde::{Deserialize, Serialize};
use std::{fmt, fs, io, path::PathBuf};

const CONFIG_FILES: [&str; 4] = [
    ".commitlintrc",
    ".commitlintrc.json",
    ".commitlintrc.yaml",
    ".commitlintrc.yml",
];

/// Config represents the configuration of commitlint.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Config {
    /// Skip `fixup!`, `squash!` and `amend!` commits.
    #[serde(rename = "default-ignores", default = "enabled")]
    pub default_ignores: bool,

    /// Rules represents the rules of commitlint.
    pub rules: Rules,
}

fn enabled() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_ignores: true,
            rules: Rules::default(),
        }
    }
}

impl fmt::Display for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&yaml_serde::to_string(self).map_err(|_| fmt::Error)?)
    }
}

pub fn load(path: Option<PathBuf>) -> Result<Config, String> {
    match path.or_else(|| find_config_file(PathBuf::from("."))) {
        Some(path) => load_config_file(path),
        None => Ok(Config::default()),
    }
}

pub fn find_config_file(mut path: PathBuf) -> Option<PathBuf> {
    for file in CONFIG_FILES {
        path.push(file);
        if path.exists() {
            return Some(path);
        }
        path.pop();
    }
    None
}

pub fn load_config_file(path: PathBuf) -> Result<Config, String> {
    let text = fs::read_to_string(&path).map_err(|err| match err.kind() {
        io::ErrorKind::NotFound => format!("Configuration file not found in {}", path.display()),
        _ => format!(
            "Failed to read configuration file {}: {err}",
            path.display()
        ),
    })?;

    match path.extension().and_then(|ext| ext.to_str()) {
        Some("json") => serde_json::from_str(&text)
            .map_err(|err| format!("Failed to parse configuration file: {err}")),
        Some("yaml" | "yml") => yaml_serde::from_str(&text)
            .map_err(|err| format!("Failed to parse configuration file: {err}")),
        _ => serde_json::from_str(&text)
            .or_else(|_| yaml_serde::from_str(&text))
            .map_err(|_| format!("Failed to parse configuration file: {}", path.display())),
    }
}
