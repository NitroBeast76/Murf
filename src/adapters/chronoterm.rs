// Chronoterm adapter.
//
// Locates config.toml in %APPDATA%\chronoterm\ or
// %USERPROFILE%\.config\chronoterm\. Replaces the [colors] table in
// place with a Murf-managed version between markers.

use super::{home_dir, replace_table, AppAdapter, ReloadOutcome, WriteOp};
use crate::palette::Palette;
use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

pub struct Chronoterm;

const MARKER_OPEN: &str = "# <murf>";
const MARKER_CLOSE: &str = "# </murf>";

impl Chronoterm {
    fn candidate_paths() -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Some(appdata) = std::env::var_os("APPDATA") {
            out.push(PathBuf::from(appdata).join("chronoterm").join("config.toml"));
        }
        if let Some(home) = home_dir() {
            out.push(home.join(".config").join("chronoterm").join("config.toml"));
        }
        out
    }

    fn config_path() -> Option<PathBuf> {
        Self::candidate_paths().into_iter().find(|p| p.exists())
    }
}

impl AppAdapter for Chronoterm {
    fn id(&self) -> &'static str { "chronoterm" }
    fn display_name(&self) -> &'static str { "Chronoterm" }

    fn detect(&self, cfg: &crate::config::AppCfg) -> Vec<PathBuf> {
        if let Some(p) = &cfg.config_path {
            let path = PathBuf::from(p);
            if path.exists() { return vec![path]; }
        }
        Self::config_path().into_iter().collect()
    }

    fn plan(&self, palette: &Palette, cfg: &crate::config::AppCfg) -> Result<Vec<WriteOp>> {
        let Some(path) = self.detect(cfg).into_iter().next() else {
            return Ok(vec![]);
        };

        let text = fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;

        let body = format!(
            "[colors]\nhours   = \"{}\"\nminutes = \"{}\"\nseconds = \"{}\"\ndate    = \"{}\"",
            palette.hex_or("primary", "#ffffff"),
            palette.hex_or("secondary", "#cccccc"),
            palette.hex_or("tertiary", "#aaaaaa"),
            palette.hex_or("on_surface", "#ffffff"),
        );

        let new_text = replace_table(&text, "colors", MARKER_OPEN, MARKER_CLOSE, &body);

        Ok(vec![WriteOp::File {
            adapter: "chronoterm",
            target: path,
            content: new_text,
            atomic: true,
        }])
    }

    fn reload(&self) -> Result<ReloadOutcome> {
        tracing::info!("chronoterm config written; restart chronoterm to see new colors");
        Ok(ReloadOutcome { deferred: 1, ..Default::default() })
    }
}
