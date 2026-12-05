
# Adapters

Murf uses application adapters to apply the generated Matugen color palette to your desktop environment. 

Murf automatically discovers applications through their standard installation paths. If an application is not installed, its adapter is simply skipped.

## Supported Applications

| Application | Config Section | Reload Behavior |
| :--- | :--- | :--- |
| **Windows Terminal** | `[apps.windows_terminal]` | Live Reload |
| **GlazeWM** | `[apps.glazewm]` | Live Reload |
| **YASB** | `[apps.yasb]` | Live Reload |
| **Starship** | `[apps.starship]` | Next Launch |
| **Fastfetch** | `[apps.fastfetch]` | Next Launch |
| **Windows 11 Accent Color** | `[apps.windows_accent]` | Immediate |
| **Windows 11 Theme** | `[apps.windows_theme]` | Immediate |
| **Chronoterm** | `[apps.chronoterm]` | Next Launch |
| **Cava** | `[apps.cava]` | Next Launch |

## Live Reloads vs. Next-Launch Reloads

Not every application handles theme updates the same way. Murf categorizes them into two types:

**Live-Reload Applications:** 
Applications like YASB, GlazeWM, and Windows Terminal are refreshed automatically without breaking your existing layout. Change wallpaper → theme updates → application refreshes.

**CLI Applications (Next Launch):**
Command-line applications like Cava and Chronoterm cannot be safely live-reloaded. Murf updates their configuration files immediately, but you will only see the new colors the next time you launch the application. Change wallpaper → configuration updates → restart application → new theme.

## Adapter Details

### Windows Terminal
Applies dynamic terminal colors to your Windows Terminal profiles.

```toml
[apps.windows_terminal]
enabled = true
```

### GlazeWM
Injects dynamic window-management colors and effects. Murf automatically adds the required anchor definitions to your configuration.

```toml
[apps.glazewm]
enabled = true
```

### YASB
Applies dynamic status-bar colors through its stylesheet.

```toml
[apps.yasb]
enabled = true
```

### Starship & Fastfetch
Uses Murf-generated configurations for a dynamically themed prompt and system information output. Fastfetch also supports custom ASCII logos.

```toml
[apps.starship]
enabled = true

[apps.fastfetch]
enabled = true
```

### Windows 11 System Integration
Murf can update your Windows accent colors (including title-bar and UI accents) and switch Windows between light and dark mode to match the wallpaper.

```toml
[apps.windows_accent]
enabled = true

[apps.windows_theme]
enabled = true
```

### Chronoterm & Cava
Updates the theme and color configuration files for these CLI applications.

```toml
[apps.chronoterm]
enabled = true

[apps.cava]
enabled = true
```

!!! tip "Disabling Adapters"
    If you prefer to manage an application's colors manually, you can disable its adapter by setting `enabled = false` in your `murf.toml` file.
