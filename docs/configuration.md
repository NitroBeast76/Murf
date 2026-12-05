
# Configuration

Murf is configured using a single `murf.toml` file, which is generated automatically on the first run. By default, this file is located at:

`%APPDATA%\Murf\murf.toml`

The generated file is heavily commented, so you can inspect the available settings directly.

## The Configuration File

Below is an example of the generated `murf.toml` file. You do not need to configure every adapter; Murf automatically skips applications that are not installed.

```toml
[general]
# Time in milliseconds to wait after a wallpaper change before generating a palette.
settle_delay_ms = 500

[apps.windows_terminal]
enabled = true
# config_path = "C:\\Users\\YourName\\AppData\\Local\\Packages\\Microsoft.WindowsTerminal_8wekyb3d8bbwe\\LocalState\\settings.json"

[apps.glazewm]
enabled = true
# config_path = "C:\\Users\\YourName\\.glzr\\glazewm\\config.yaml"

[apps.yasb]
enabled = true
# config_dir = "C:\\Users\\YourName\\.config\\yasb"

[apps.starship]
enabled = true
# config_path = "C:\\Users\\YourName\\.config\\starship.toml"

[apps.fastfetch]
enabled = true
# logo_source = "C:\\Users\\YourName\\my-ascii-art.txt"

[apps.windows_accent]
enabled = true

[apps.windows_theme]
enabled = true

[apps.chronoterm]
enabled = true

[apps.cava]
enabled = true
```

## General Settings

The `[general]` section controls the core behavior of Murf.

### Adjusting Morph Speed
Murf includes a settling delay to prevent premature theme generation while wallpapers are still changing. The `settle_delay_ms` value determines how long Murf waits after detecting a wallpaper change before applying the new theme.

```toml
[general]
settle_delay_ms = 500
```

| Value | Behavior |
|---|---|
| `500` | Snappy response for most setups. |
| `1000` | Slightly more relaxed. |
| `2000` | Useful for slower-loading or frequently changing wallpapers. |

If you are using animated wallpapers or a wallpaper application that updates images frequently, a longer settling period may be necessary.

## Application Adapters

Each supported application has its own configuration section under `[apps.<name>]`.

### Enabling and Disabling Adapters
To stop Murf from applying themes to a specific application, set its `enabled` value to `false`. This is useful if you prefer to manage one application's colors manually while allowing everything else to remain dynamic.

```toml
[apps.yasb]
enabled = true

[apps.glazewm]
enabled = false
```

### Custom Application Paths
Murf discovers applications through their standard installation locations. If you use portable applications, custom dotfile directories, or prefer keeping your configuration in a different location, uncomment and specify custom paths.

=== "YASB"

    ```toml
    [apps.yasb]
    enabled = true
    config_dir = "D:\\Dotfiles\\yasb"
    ```

=== "GlazeWM"

    ```toml
    [apps.glazewm]
    enabled = true
    config_path = "D:\\Dotfiles\\glazewm\\config.yaml"
    ```

=== "Starship"

    ```toml
    [apps.starship]
    enabled = true
    config_path = "D:\\Dotfiles\\starship.toml"
    ```

!!! warning "Windows Paths in TOML"
    Always use double backslashes (`\\`) when writing Windows paths in TOML strings.

### Custom Fastfetch ASCII Art
Murf supports custom Fastfetch logo sources. You can create a `.txt` file containing your ASCII art and point the `logo_source` setting to it.

```toml
[apps.fastfetch]
enabled = true
logo_source = "C:\\Users\\YourName\\my-ascii-art.txt"
```
