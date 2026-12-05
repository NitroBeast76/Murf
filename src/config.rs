// Config: %APPDATA%\Murf\murf.toml

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub general: General,
    pub palette: PaletteCfg,
    #[serde(default)]
    pub apps: BTreeMap<String, AppCfg>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct General {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_settle_delay_ms", alias = "settle_delay_secs")]
    pub settle_delay_ms: u64,
    #[serde(default = "default_startup_delay_secs")]
    pub startup_delay_secs: u64,
    #[serde(default = "default_log_level")]
    pub log_level: String,
}

fn default_version() -> u32 { 1 }
fn default_settle_delay_ms() -> u64 { 500 }
fn default_startup_delay_secs() -> u64 { 5 }
fn default_log_level() -> String { "info".into() }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaletteCfg {
    #[serde(default = "default_source")]
    pub source: String,
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default = "default_scheme_type")]
    pub scheme_type: String,
    #[serde(default = "default_contrast")]
    pub contrast: f32,
    #[serde(default = "default_ansi_mapping")]
    pub ansi_mapping: String,
    #[serde(default = "default_monochrome_fallback")]
    pub monochrome_fallback: String,
}

fn default_source() -> String { "system".into() }
fn default_mode() -> String { "smart".into() }
fn default_scheme_type() -> String { "scheme-tonal-spot".into() }
fn default_contrast() -> f32 { 0.0 }
fn default_ansi_mapping() -> String { "semantic".into() }
fn default_monochrome_fallback() -> String { "#808080".into() }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppCfg {
    pub enabled: bool,
    #[serde(default)]
    pub config_path: Option<String>,
    #[serde(default)]
    pub config_paths: Vec<String>,
    #[serde(default)]
    pub config_dir: Option<String>,
    #[serde(default)]
    pub reload: String,
    #[serde(default)]
    pub reload_cmd: Vec<String>,
    #[serde(default)]
    pub logo_source: Option<String>,
    #[serde(default = "default_auto_theme")]
    pub auto_theme: bool,
}

fn default_auto_theme() -> bool { true }

impl Default for AppCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            config_path: None,
            config_paths: Vec::new(),
            config_dir: None,
            reload: "auto".into(),
            reload_cmd: Vec::new(),
            logo_source: None,
            auto_theme: true, // <-- FIXED: Added here
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            general: General {
                version: 1,
                settle_delay_ms: 500,
                startup_delay_secs: 5,
                log_level: "info".into(),
            },
            palette: PaletteCfg {
                source: "system".into(),
                mode: "smart".into(),
                scheme_type: "scheme-tonal-spot".into(),
                contrast: 0.0,
                ansi_mapping: "semantic".into(),
                monochrome_fallback: "#808080".into(),
            },
            apps: BTreeMap::new(),
        }
    }
}

pub fn config_dir() -> PathBuf {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    appdata.join("Murf")
}

pub fn config_path() -> PathBuf {
    config_dir().join("murf.toml")
}

pub fn load_or_default() -> Result<Config> {
    let path = config_path();
    if path.exists() {
        load_from(&path)
    } else {
        let cfg = Config::default();
        if let Err(e) = write_to(&path, &cfg) {
            tracing::warn!(error = %e, "could not write default config");
        } else {
            tracing::info!(path = %path.display(), "default config written");
        }
        Ok(cfg)
    }
}

fn load_from(path: &Path) -> Result<Config> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("reading {}", path.display()))?;
    let expanded = expand_env(&raw);

    let cfg: Config = toml::from_str(&expanded)
        .with_context(|| format!("parsing {}", path.display()))?;

    tracing::info!(
        path = %path.display(),
        mode = %cfg.palette.mode,
        scheme = %cfg.palette.scheme_type,
        ansi = %cfg.palette.ansi_mapping,
        "config loaded"
    );
    Ok(cfg)
}

fn write_to(path: &Path, _cfg: &Config) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = include_str!("../murf.template.toml");
    let header = "\n# (Do not edit the template above, edit the values below)\n\n";
    fs::write(path, format!("{}{}", header, text))?;
    Ok(())
}

pub fn save_config(cfg: &Config) -> Result<()> {
    let path = config_path();
    let text = toml::to_string_pretty(cfg)?;
    fs::write(&path, text)?;
    tracing::info!(path = %path.display(), "config saved");
    Ok(())
}

fn expand_env(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes: Vec<char> = s.chars().collect();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == '%' {
            if let Some(end) = bytes[i + 1..].iter().position(|&c| c == '%') {
                let name: String = bytes[i + 1..i + 1 + end].iter().collect();
                if let Ok(val) = std::env::var(&name) {
                    out.push_str(&val);
                    i += end + 2;
                    continue;
                }
            }
        }
        if bytes[i] == '$' && i + 1 < bytes.len() && bytes[i + 1] == '{' {
            if let Some(end) = bytes[i + 2..].iter().position(|&c| c == '}') {
                let name: String = bytes[i + 2..i + 2 + end].iter().collect();
                if let Ok(val) = std::env::var(&name) {
                    out.push_str(&val);
                    i += end + 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}