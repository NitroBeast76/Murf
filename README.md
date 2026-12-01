# Murf

<p align="center">
  <img src="assets/murf.png" alt="Murf logo" width="120" />
</p>

<h3 align="center">Wallpaper-driven theming for Windows.</h3>

<p align="center">
  Your wallpaper changes. Your desktop follows.
</p>

<p align="center">
  <a href="https://github.com/NitroBeast76/Murf">
    <img src="https://img.shields.io/github/stars/NitroBeast76/Murf?style=for-the-badge&color=D69E36&label=STARS" alt="GitHub stars">
  </a>
  <a href="https://github.com/NitroBeast76/Murf/releases">
    <img src="https://img.shields.io/github/v/release/NitroBeast76/Murf?style=for-the-badge&color=8E8D70&label=LATEST%20RELEASE" alt="Latest release">
  </a>
  <a href="https://github.com/NitroBeast76/Murf/issues">
    <img src="https://img.shields.io/github/issues/NitroBeast76/Murf?style=for-the-badge&color=657286&label=ISSUES" alt="GitHub issues">
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%2011-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 11">
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/Powered%20by-Matugen-8E8D70?style=for-the-badge" alt="Matugen">
</p>

---

## Your wallpaper has changed. Your desktop hasn't gotten the memo.

Murf is a wallpaper-driven theming engine for Windows.

It uses [Matugen](https://github.com/InioX/matugen) and Material You to extract a colour palette from your wallpaper, then applies it across supported applications and parts of Windows.

That includes Windows Terminal, YASB, GlazeWM, Fastfetch and more. Instead of updating colours in several different configuration files whenever you change your wallpaper, Murf handles those updates for you.

Change the wallpaper, and Murf takes care of the rest.

## 🖼️ The Desktop, Reimagined

<p align="center">
  <img src="assets/showcase/desktop.png" width="100%">
</p>

<p align="center">
  <img src="assets/showcase/terminal.png" width="49%">
  <img src="assets/showcase/yasb-glazewm.png" width="49%">
</p>

## 🎬 See Murf in Action

<p align="center">
  <img src="assets/demos/wallpaper-morph.gif" width="100%">
</p>

When the wallpaper changes, Murf generates a new palette and applies it to the applications you've enabled.

## ✨ Features

| Feature | Description |
|---|---|
| 🎨 **Automatic palette updates** | Detects wallpaper changes, generates a new palette and applies it to enabled applications. |
| 🛡️ **Transactional apply** | Tracks file changes and can restore the previous state if a theme operation fails. |
| ⚡ **Automatic discovery** | Looks for supported applications in their standard installation locations. |
| 🔄 **Live reloads** | Refreshes supported applications without unnecessarily disrupting your desktop layout. |
| ⌨️ **Global hotkey** | Press `Ctrl + Alt + M` to apply the current theme again. |
| 🖥️ **Windows integration** | Can update Windows accent colours and light/dark mode alongside application themes. |
| 🧩 **Application adapters** | Enable or disable each supported application independently. Applications that aren't installed are skipped. |
| ⚙️ **Custom paths** | Set custom configuration paths for portable installations and non-standard setups. |
| 📋 **Local logs** | Keeps diagnostic logs on your machine for troubleshooting. |

## 🖼️ How it works

The process starts when Murf detects a wallpaper change. It waits for the configured settling period before generating a palette, which helps avoid applying a theme while the wallpaper is still changing.

<p align="center">
  <img src="assets/murf-flow.png" alt="Murf Architecture Flow" width="100%" />
</p>

After Matugen generates the palette, Murf passes it to the relevant application adapters. Each adapter updates that application's configuration, and applications that support it are refreshed so the new colours appear immediately. Murf can also update Windows accent colours and light/dark mode.

Murf uses a transactional journal while applying changes. If an operation fails, the journal provides a way to restore the affected files to their previous state instead of leaving them partially updated.

Live reloading depends on the application. Some changes appear immediately; others take effect the next time you start the application.

## 🧩 Supported applications

These are the applications and Windows components Murf currently has adapters for.

| Application | What Murf does |
|---|---|
| **Windows Terminal** | Applies dynamic terminal colors. |
| **GlazeWM** | Injects dynamic window-management colors and effects. |
| **YASB** | Applies dynamic status-bar colors through its stylesheet. |
| **Starship** | Uses Murf-generated configuration for a dynamically themed prompt. |
| **Fastfetch** | Applies dynamic terminal colors and supports custom ASCII logos. |
| **Windows 11 Accent Color** | Updates Windows accent colors, including title-bar and UI accents. |
| **Windows 11 Theme** | Switches Windows between light and dark mode. |
| **Chronoterm** | Updates its theme configuration. |
| **Cava** | Updates its color configuration. |

Applications that aren't installed are skipped.

### Live reloads vs. next-launch reloads

Some applications can be refreshed as soon as their configuration changes. Murf currently live-reloads YASB, GlazeWM and Windows Terminal.

Cava and Chronoterm work differently: Murf updates their configuration files, but they don't safely reload through Murf. Restart either application to see the new colours.

- **Live-reload applications:** Murf updates the configuration and refreshes the application.
- **Other applications:** Murf updates the configuration; the new theme appears the next time you launch the application.

## 🚀 Installation

You can install Murf from the latest GitHub release. It runs as a Windows application in the system tray.

### 1. Download Murf

Head to the [Releases page](https://github.com/NitroBeast76/Murf/releases) and download `murf.exe`.

### 2. Give it a permanent home

Move the executable to a folder where you plan to keep it.

For example:

```text
C:\Users\YourName\Tools\Murf\
```

Use a location that won't be cleared out by a cleanup tool or routine maintenance.

### 3. Launch Murf

Double-click `murf.exe`.

Murf will start running in the background and appear in your system tray.

### 4. Enable startup

Right-click the Murf tray icon and select:

**Start at login**

Murf will now start automatically when you sign in to Windows.

## ⚙️ Configuration

Murf generates its configuration file automatically on first run.

```text
%APPDATA%\Murf\murf.toml
```

The generated file includes comments describing the available settings. You can edit it directly to change how Murf handles each application.

You don't have to configure every adapter. Murf skips applications that aren't installed.

### Custom application paths

By default, Murf checks the usual installation locations for each supported application.

If an application is portable or you keep its configuration somewhere else, set a custom path in `murf.toml`.

#### YASB

```toml
[apps.yasb]
enabled = true
config_dir = "D:\\Dotfiles\\yasb"
```

#### GlazeWM

```toml
[apps.glazewm]
enabled = true
config_path = "D:\\Dotfiles\\glazewm\\config.yaml"
```

Use double backslashes (`\\`) when writing Windows paths in TOML strings.

### Enable or disable adapters

Each application has its own configuration section.

For example:

```toml
[apps.yasb]
enabled = true

[apps.glazewm]
enabled = true
```

Set an application's `enabled` value to `false` to stop Murf from applying themes to it.

This lets you keep control of one application's colours without turning off automatic theming for the rest.

### Adjusting morph speed

Murf includes a settling delay to prevent premature theme generation while wallpapers are still changing.

```toml
[general]
settle_delay_ms = 500
```

The value determines how long Murf waits after detecting a wallpaper change before applying the new theme.

| Value | Behaviour |
|---|---|
| `500` | Snappy response for most setups. |
| `1000` | Slightly more relaxed. |
| `2000` | Useful for slower-loading or frequently changing wallpapers. |

If you're using animated wallpapers or a wallpaper application that updates images frequently, a longer settling period may be useful.

### Custom Fastfetch ASCII art

You can also use your own ASCII art in Fastfetch. Set `logo_source` to the path of a text file containing the art you want to display.

```toml
[apps.fastfetch]
enabled = true
logo_source = "C:\\Users\\YourName\\my-ascii-art.txt"
```

Create the `.txt` file, then set `logo_source` to its path. As with the other Windows paths in this file, use double backslashes in TOML strings.

## 🛠️ Application setup

Murf updates application colours, but a few applications need a small amount of setup before their configuration can use the generated palette.

You can find example snippets for these applications in the `examples/` directory.

### PowerShell Profile

Copy the contents of:

```text
examples/profile.ps1
```

into your PowerShell profile.

This connects your PowerShell profile to the configurations generated by Murf for Fastfetch and Starship.

### YASB

Copy the `:root` block from:

```text
examples/yasb-styles.css
```

into your YASB `styles.css`.

The example uses dynamic variables instead of fixed colours, so YASB can pick up the palette Murf generates.

### GlazeWM

Copy the `window_effects` block from:

```text
examples/glazewm-config.yaml
```

into your GlazeWM `config.yaml`.

Pay attention to the `*murf_primary` anchor.

Murf automatically injects the corresponding anchor definitions at the top of the configuration file.

With these anchors in place, GlazeWM's window effects can use the colours generated by Murf instead of staying tied to a fixed palette.

## 🎮 Usage

Once Murf is running, it watches for wallpaper changes in the background. You can manage it from the system tray whenever you need to pause it, apply a theme manually or change which adapters are enabled.

### System tray

Right-click the Murf tray icon to access its controls.

| Action | Purpose |
|---|---|
| **Apply Now** | Immediately re-apply the current theme. |
| **Pause Watching** | Temporarily stop wallpaper monitoring. |
| **Toggle Adapters** | Enable or disable individual application adapters. |
| **Start at login** | Configure automatic startup. |
| **Quit** | Exit Murf. |

### Global hotkey

```text
Ctrl + Alt + M
```

Forces an immediate theme re-apply.

Use this after manually editing a configuration file or when you want Murf to apply the current palette again.

### Logs

Murf stores its logs at:

```text
%LOCALAPPDATA%\Murf\logs\murf.log
```

If something goes wrong, this is the first place to look.

## 🔍 Troubleshooting

### My application isn't changing colors.

First, verify that the application is enabled in `murf.toml`.

Then check whether the application is using a standard installation path or requires a custom path.

Finally, verify that its configuration contains the Murf-compatible theme variables or configuration blocks.

Murf updates the configuration files and theme variables supported by its adapters. It won't automatically replace arbitrary hardcoded colours in a configuration that hasn't been set up to work with Murf.

### My terminal changed colors, but Cava didn't.

Cava doesn't currently support the live reload Murf uses. Murf has updated its configuration, but you'll need to restart Cava before the new colours appear.

### My wallpaper changed, but the theme didn't.

Try the following:

1. Verify that Murf is running in the system tray.
2. Check whether wallpaper watching has been paused.
3. Use `Ctrl + Alt + M` to force a manual re-apply.
4. Check the Murf log for errors.
5. Verify that the relevant application adapter is enabled.

### I changed a configuration file, and now something looks wrong.

If a theme operation fails, Murf's transactional journal can restore files changed during that operation. This doesn't replace backups for edits you make yourself, so keep copies of important configuration files before making substantial manual changes.

## 🧹 Uninstallation

To remove Murf, quit the application and delete its executable. You can also remove its configuration and log folders if you no longer need them.

### 1. Quit Murf

Right-click the system tray icon and select:

**Quit**

### 2. Remove the executable

Delete `murf.exe` from its installation directory.

### 3. Remove Murf's data (optional)

Delete the following directories if you want to remove Murf's configuration and logs:

```text
%APPDATA%\Murf\
%LOCALAPPDATA%\Murf\
```

### 4. Restore application configurations (optional)

Murf does not automatically remove all Murf-related configuration blocks from your application files during uninstallation.

If you wish to restore your previous appearance, remove the Murf-related blocks from your configurations manually or restore your backups.

Your applications will continue functioning without Murf; they simply stop receiving dynamic palette updates.

## 🧠 Philosophy

Murf started with a simple idea: I wanted my Windows desktop to change its colours whenever I changed my wallpaper.

I was already customizing applications like Windows Terminal, YASB and GlazeWM, but keeping their colours consistent meant maintaining several different configuration files. Every wallpaper change could mean more manual edits.

I wanted to automate that process, so I started building Murf.

The goal is to make wallpaper-driven theming work across as much of the Windows desktop as possible, without having to update every application by hand. There's still more I'd like to add and improve, but that's the idea behind the project.

## 🧱 Built with

<p align="center">
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust" alt="Rust">
  </a>
  <a href="https://github.com/InioX/matugen">
    <img src="https://img.shields.io/badge/Colors-Matugen-8E8D70?style=flat-square" alt="Matugen">
  </a>
  <a href="https://github.com/NitroBeast76/Murf">
    <img src="https://img.shields.io/badge/Platform-Windows-0078D4?style=flat-square&logo=windows" alt="Windows">
  </a>
</p>

Murf is written in Rust and uses [Matugen](https://github.com/InioX/matugen) to generate its Material You colour palettes.

## 📜 License

See the repository's `LICENSE` file for licensing information.

## ⭐ Support the project

If you find Murf useful, consider starring the repository. It helps others who are interested in Windows customization find the project.

[⭐ Star Murf on GitHub](https://github.com/NitroBeast76/Murf)

---

<p align="center">
  <strong>Murf</strong>
  <br>
  <em>One wallpaper. One palette. An entire desktop.</em>
</p>
