# Themes & Color Generation

Murf does not use pre-made, static themes. Instead, it generates a unique color palette every time your wallpaper changes.

## The Source of Truth

The wallpaper is the source of truth. Everything else follows.

When you change your wallpaper, Murf detects the change, waits for the configured settling period, and generates a fresh theme. The resulting palette is then applied through Murf's application adapters. Configuration files are updated, supported applications are refreshed, and Windows system colors are adjusted.

This process is powered by [Matugen](https://github.com/InioX/matugen), a Material You color generator.

## Material You Color Tokens

Matugen extracts colors from your wallpaper and translates them into standard Material You tokens. If you are writing custom configurations for applications that support variable injection (like YASB or GlazeWM), you can reference these tokens to keep your setup in sync with the theme.

Common tokens include:

* `primary` / `on_primary`
* `secondary` / `on_secondary`
* `surface` / `on_surface`
* `error` / `on_error`
* `outline`

By using these tokens rather than hardcoded hexadecimal values, your custom configurations will automatically adapt to whatever wallpaper you are currently using.

## Light and Dark Mode

Murf analyzes the wallpaper to determine if it is primarily light or dark. It will automatically generate a palette that matches this luminance. 

If the `[apps.windows_theme]` adapter is enabled, Murf will also instruct Windows to switch between its light and dark modes. This ensures that system UI elements—like the Start menu, Taskbar, and system settings—match the tone of your wallpaper and the generated application colors.

## Application Support

Not all applications support variable injection or live-reloading.

* **Live-Reload Applications:** Applications like YASB, GlazeWM, and Windows Terminal can be updated instantly with the new colors.
* **CLI Applications:** Applications like Cava and Chronoterm have their configuration files updated immediately, but the new theme will only appear the next time you launch them.

For a full breakdown of how each application handles themes, see the [Adapters](adapters.md) page.