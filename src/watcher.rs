// Wallpaper watcher. Polls the registry every 3 seconds, debounces,
// emits on a channel when the wallpaper has settled.

use anyhow::Result;
use std::os::windows::process::CommandExt;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

pub struct Watcher {
    pub rx: Receiver<String>,
    _handle: thread::JoinHandle<()>,
}

impl Watcher {
    pub fn start(settle_delay_ms: u64) -> Result<Self> {
        let (tx, rx) = channel();
        let handle = thread::spawn(move || {
            if let Err(e) = watch_loop(tx, settle_delay_ms) {
                tracing::error!(error = %e, "watcher loop exited");
            }
        });
        Ok(Watcher { rx, _handle: handle })
    }
}

fn watch_loop(tx: Sender<String>, settle_delay_ms: u64) -> Result<()> {
    let poll_interval = Duration::from_secs(3);
    let settle = Duration::from_millis(settle_delay_ms);

    let mut last_seen: Option<String> = read_wallpaper();
    let mut last_emitted: Option<String> = None;
    let mut pending: Option<(String, Instant)> = None;

    tracing::info!(
        current = last_seen.as_deref().unwrap_or("<none>"),
        "watcher started"
    );

    loop {
        thread::sleep(poll_interval);

        let current = read_wallpaper();

        if current != last_seen {
            if let Some(path) = current.clone() {
                tracing::debug!(path = %path, "wallpaper path changed");
                pending = Some((path, Instant::now()));
            }
            last_seen = current;
        }

        if let Some((path, since)) = pending.clone() {
            if since.elapsed() >= settle {
                if Some(&path) != last_emitted.as_ref() {
                    tracing::info!(path = %path, "wallpaper settled");
                    let _ = tx.send(path.clone());
                    last_emitted = Some(path);
                }
                pending = None;
            }
        }
    }
}

fn read_wallpaper() -> Option<String> {
    let out = std::process::Command::new("reg").creation_flags(0x08000000).creation_flags(0x08000000)
        .args(["query", "HKCU\\Control Panel\\Desktop", "/v", "Wallpaper"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.contains("Wallpaper") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if let Some(last) = parts.last() {
                return Some(last.to_string());
            }
        }
    }
    None
}


