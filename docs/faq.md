
# Troubleshooting & FAQ

If you encounter issues while using Murf, check the solutions below. Before making changes, the first step is usually to check the Murf log file located at:

`%LOCALAPPDATA%\Murf\logs\murf.log`

## Common Issues

### My application isn't changing colors.
1. Verify that the application is enabled in your `murf.toml` file (`enabled = true`).
2. Check whether the application is using a standard installation path. If it is portable or in a custom directory, you must specify a custom path in the configuration.
3. Verify that the application's configuration file contains the Murf-compatible theme variables or configuration blocks. Murf can update configuration files, but it cannot replace every hardcoded color in an arbitrary application.

### My terminal changed colors, but Cava didn't.
This is expected behavior. Cava cannot safely live-reload through Murf. Its configuration file has been updated, but the new colors will only appear the next time you launch Cava.

### My wallpaper changed, but the theme didn't.
Try the following steps:
1. Verify that Murf is running in the system tray.
2. Check if wallpaper watching has been paused via the system tray menu.
3. Use `Ctrl + Alt + M` to force a manual re-apply.
4. Check the Murf log for errors.
5. Verify that the relevant application adapter is enabled in `murf.toml`.

### I changed a configuration file, and now something looks wrong.
Murf uses a transactional journal to restore files to their previous state if an apply operation fails automatically. However, this does not protect against manual edits. 

If you make manual changes to your configuration files, keep a backup before saving.

---

## Uninstallation

If you wish to remove Murf from your system, follow these steps:

### 1. Quit Murf
Right-click the system tray icon and select **Quit**.

### 2. Remove the executable
Delete `murf.exe` from its installation directory.

### 3. Remove Murf's data (Optional)
Delete the following directories to remove Murf's configuration and logs:
```text
%APPDATA%\Murf\
%LOCALAPPDATA%\Murf\
```

### 4. Restore application configurations (Optional)
Murf does not automatically remove its configuration blocks from your application files during uninstallation. If you wish to restore your previous appearance, manually remove the Murf-related blocks from your configurations or restore your backups.

Your applications will continue functioning without Murf; they will simply stop receiving dynamic palette updates.
