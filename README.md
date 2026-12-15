# Glider

Glider maps one-finger vertical swipes on a Windows Precision Touchpad to master volume and built-in display brightness. A Rust backend handles gestures and system controls. Tauri hosts a React settings window.

## Try a build

1. Open [Windows build](https://github.com/harshitthek/Glider/actions/workflows/windows.yml) and download **Glider-Windows-x64** from a successful run.
2. Extract the archive and open `Glider.exe` on Windows 11 x64 with WebView2 installed. Development builds are unsigned.
3. Move one finger across the touchpad. Check that the indicator follows your finger. Start inside the left strip and glide upward to raise the preview volume, then try the right strip for brightness.
4. Select **Live** to adjust Windows. Switch back to **Preview** to pause. Minimize the window to keep using gestures. The tray menu can restore Glider, pause controls or quit. Closing the window exits.

## Customize

Choose Volume, Brightness or Disabled on each edge. Change the width (6–22% per side), sensitivity or direction, then select **Apply changes**. Applied settings are stored in `%APPDATA%\dev.harshitthek.glider\settings.json`. Live mode always starts off.

The touchpad reader runs in the background while the app is open. It processes contact positions in memory. A swipe starting in the middle stays a pointer gesture. A click, a rejected touch, or an additional finger cancels the gesture until all fingers lift. Glider leaves Windows pointer movement enabled, so the cursor can move during an edge swipe.

Preview meters start at 50%. Live meters show the last level requested successfully by Glider after each adjustment. They do not track changes from other apps. Volume follows the default audio output and leaves mute state alone. Brightness needs an active WMI-compatible built-in panel. External monitor control is outside this version.

## Development

Use Node 24 for browser work. The browser demo accepts a mouse drag over the touchpad drawing and has no access to Windows controls.

```powershell
npm ci --ignore-scripts
npm test
npm run build
npm run dev
```

The Windows workflow generates the icon, resolves Rust dependencies, builds a portable executable and runs Rust tests. It saves the resolved Cargo lockfile separately for review. On Windows with Rust MSVC and the Tauri prerequisites installed, run the native app with the following commands.

```powershell
npm run tauri -- icon frontend/mark.svg
npm run tauri -- dev
```

The [swipe fixtures](tests-web/swipes.json) run in the browser model and in Rust with synthetic input and simulated outputs. At default sensitivity, an upward half-pad swipe from 50 should reach 80 whether it takes one movement report or fifty. The Windows worker groups updates within each swipe, preserves reversals at the limits and waits at least 16 ms between writes. A normal lift lets the last adjustment finish. Cancelling a swipe discards its pending adjustment.

Before relying on a build, try both edges in Preview, start in the center and cross an edge, and try two-finger scrolling. Only deliberate one-finger swipes starting on an enabled edge should change a meter. Actual brightness steps depend on the panel.

## Acknowledgments

[Margin](https://github.com/arxhr007/margin/tree/7275d90f0720ddb13581e3140557e065b93614a8) informed the gesture behavior and the Windows implementation. Portions of the HID reader and panel brightness control were adapted under its MIT license. See [third-party notices](THIRD-PARTY-NOTICES.txt).
