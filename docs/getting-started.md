# Getting Started

This guide covers the installation, initial setup, and basic usage of Murf.

## Installation

1. **Download Murf:** Head to the [Releases page](https://github.com/NitroBeast76/Murf/releases) and download `murf.exe`.
2. **Choose a permanent location:** Place the executable in a stable directory, such as `C:\Users\YourName\Tools\Murf\`. Avoid temporary folders.
3. **Launch Murf:** Double-click `murf.exe`. Murf will start running in the background and appear in your system tray.
4. **Enable startup:** Right-click the Murf tray icon and select **Start at login** to ensure your theming stays synced whenever you sign in.

## First Run

On its first run, Murf generates a configuration file at `%APPDATA%\Murf\murf.toml`. 

Murf automatically detects and skips applications that are not installed. You do not need to configure every adapter; you only need to specify custom paths if you use portable applications or custom dotfile directories.

## Application Setup

Murf handles color generation, but some applications require an initial configuration to accept those colors. The `examples/` directory in the repository contains ready-to-use snippets.

### PowerShell Profile
To ensure Fastfetch and Starship use Murf's generated configurations, copy the contents of `examples/profile.ps1` into your PowerShell profile.

### YASB
Copy the `:root` block from `examples/yasb-styles.css` into your YASB `styles.css`. This replaces hardcoded colors with dynamic variables, allowing the Murf palette to propagate throughout the status bar.

### GlazeWM
Copy the `window_effects` block from `examples/glazewm-config.yaml` into your GlazeWM `config.yaml`. 

!!! note "GlazeWM Anchor"
    Pay attention to the `*murf_primary` anchor. Murf automatically injects the corresponding anchor definitions at the top of the configuration file, allowing GlazeWM's window effects to follow the generated palette.

## Daily Usage

Once Murf is running, it operates quietly in the background. 

* **System Tray:** Right-click the tray icon to apply themes immediately, pause wallpaper watching, toggle specific adapters, or exit the application.
* **Global Hotkey:** Press `Ctrl + Alt + M` to force an immediate theme re-apply. This is useful if an application refuses to update automatically or after you have manually edited a configuration file.
* **Logs:** If an issue occurs, diagnostic logs are stored at `%LOCALAPPDATA%\Murf\logs\murf.log`.

For details on custom paths and morph speeds, proceed to the [Configuration](configuration.md) section.