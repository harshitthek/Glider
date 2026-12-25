# Gliscor

Gliscor maps one-finger swipes on a Windows Precision Touchpad to volume and built-in display brightness. Optional zones control playback, toggle mute or send a shortcut. A Rust backend handles gestures and system controls. Tauri hosts a React settings window.

## Try a build

1. Download **Gliscor-Windows-x64** from a successful [Windows build](https://github.com/harshitthek/Glider/actions/workflows/windows.yml). [Earlier releases](https://github.com/harshitthek/Glider/releases) use the name Glider.
2. Extract the archive and open `Gliscor.exe` on Windows 11 x64 with WebView2 installed. Development builds are unsigned.
3. Move one finger across the touchpad. Check that the indicator follows your finger. Start inside the left strip and glide upward to raise the preview volume, then try the right strip for brightness.
4. Select **Live** to adjust Windows. Switch back to **Preview** to pause. Minimize the window to keep using gestures. The tray menu can restore Gliscor, pause controls or quit. Closing the window exits.

### Upgrading from Glider

Quit Glider before opening Gliscor. The two names share the same settings folder and Windows startup entry. If you used **Start at sign-in**, turn it off and apply, then turn it back on and apply in Gliscor to point Windows to the new executable. Opening the app leaves the startup entry alone.

## Customize

Choose Volume, Brightness or Disabled for each edge. Select **Left** or **Right** to adjust that side’s width (6–22%), sensitivity and direction. Drag a boundary on the pad or focus it with Tab and use the arrow keys. Home and End set the narrowest and widest strips. Esc cancels a drag.

**Link from left** copies the left edge’s tuning to the right. Select the right side to copy in the opposite direction. While linked, either side changes both. Select **Linked** to adjust the sides separately. **Swap actions** leaves the widths, speeds and directions in place.

**Preview** lets you try unsaved edits. **Live** keeps using the applied settings, shown by the meters and shaded strips. A handle shows the proposed width. Choose **Apply changes** to save or **Discard** to return to the applied settings before switching from Preview to Live.

Gliscor keeps settings in `%APPDATA%\dev.harshitthek.glider\settings.json`. Existing v0.1 and v0.2 settings open with tuning linked. Loading leaves the file untouched. Saving uses version 3 for standard edges or version 4 when extra zones are enabled. Keep a copy of the old file if you plan to switch back. An unreadable or newer file starts Gliscor in Preview with an option to back up the file before replacing it.

### Calibrate an edge

In the Windows app, switch to **Preview**, select an edge with an action and choose **Calibrate**. Swipe up or down with one finger in the orange strip, then lift. Repeat until you see three numbered starting points. If a swipe is too short or a second finger touches the pad, the guide explains how to retry.

Enter the change you want per swipe, from 1 to 50 points. Gliscor fits the strip to your three starting positions and picks the closest of five speeds for the median distance. For example, a swipe across 40% of the pad height changes the level by 12 points at the slowest speed, even if you request 10.

Choose **Try in Preview** to check both directions. Try scrolling with two fingers and starting in the center. You can calibrate the other edge or skip it. **Apply changes** saves the draft. The reset arrow next to **Calibrate** restores the selected edge’s default tuning and keeps its action. Changing one side through calibration or reset unlinks the edges.

The guide keeps samples in memory. Trying the suggestion, canceling or switching windows clears them. Canceling keeps any edits you made before starting the guide.

### Media controls, shortcuts and extra zones

In the Windows app, choose **Preview** and **Try zones**. Select the top or bottom strip on the map. Each strip covers 12% of the pad's height.

- **Volume** and **Brightness** raise the preview level as you swipe right.
- **Tracks** previews the next track to the right and the previous track to the left. Each step takes 16% of the pad's width. Swipe 32% to preview two steps. When you reverse, you first retrace any unfinished distance. The count restarts when a full step lands in the new direction.
- **Play / pause** and **Toggle mute** trigger once after a 16% swipe in either direction. Lift before trying another toggle.
- **Seek 10s** jumps back to the left or forward to the right once per swipe. It requires a player that reports a seekable range to Windows.
- **Shortcut** sends one key combination to the foreground app. Choose Ctrl or Alt, optional Shift and a letter, number, arrow or F1–F12. Alt + F4 is blocked. Choose **Preview shortcut** to try the binding, **Cancel** to keep the previous one or **Clear** to turn that strip off.

Select **Lower left** or **Lower right** to split a side. The lower half starts at the midpoint and uses that side’s width, speed and direction. Crossing the midpoint keeps the starting action. The selected strip lights up in orange.

Striped corners show where two enabled strips overlap. Swipe along one edge to choose it. An even diagonal leaves both meters alone. With **Corner play/pause and mute** on, a tap within 220 ms previews play/pause. A steady 500 ms hold previews a mute toggle and prevents a swipe until lift. A physical click cancels recognition.

Extra zones start off on a new layout. Reopening **Try zones** shows the assignments in your current draft or saved settings. Preview shows the command and step count without changing Windows levels, controlling a player or sending keys. **Keep zones** adds the layout to your draft. Choose **Apply changes**, then **Live**. **Done**, **Esc** or switching windows discards edits still in the zone editor.

Live sends corner actions on lift. Mute uses the default audio output. Playback controls use the current Windows media session, which can belong to a background app. Check the status line if a player is unavailable or a command fails. Commands waiting 500 ms expire.

Release held modifiers and keep the receiving app in focus until the shortcut finishes. Gliscor cancels pending actions when it detects a window switch or Esc. Windows delivers keystrokes to the active window, so a last-moment switch can still redirect a shortcut. Avoid bindings that send, delete or confirm something without a prompt.

## Touchpad and level feedback

The touchpad reader runs in the background while the app is open. It processes contact positions in memory. A swipe starting in the middle stays a pointer gesture. A click, a rejected touch, or an additional finger cancels the gesture until all fingers lift. If the session locks, the computer sleeps, a device changes or touch reports stop for 250 ms, lift all fingers before trying again. A device call Windows has already accepted may still finish.

Preview meters start at 50%. Live reads the assigned levels on entry, when you return to the window and after a device or session change. The meters show an ellipsis during the first check and a dash if Windows supplies no reading. After a swipe finishes or is cancelled, Gliscor retries any check it deferred during the swipe.

Live can run a second copy of `Gliscor.exe` in the background to read levels. This copy never changes a level or opens a window. Gliscor replaces it if a request takes longer than four seconds. It listens for external brightness changes and checks every two seconds if the panel has no event subscription.

During a Live level adjustment, a translucent charcoal meter shows the requested percentage in light gray and the reported level in white. Windows high-contrast mode uses an opaque background and system colors. A crossed-out speaker means the default output is muted. Volume swipes preserve mute. Brightness needs a WMI-compatible built-in panel. External monitors are unsupported.

## Windows settings

Open the sliders button next to Help. The on-screen indicator is on by default. The other options start off.

- **Show level on screen** displays the requested value while applying a change, then the reported level, mute status or a failure. The indicator disappears after 1.2 seconds.
- **Hold pointer during swipes** is available only when Gliscor can isolate the touchpad. An external mouse or a separate built-in pointing device can make this option unavailable. A recognized Live swipe holds movement until lift, cancellation or Escape. Clicks and scrolling still pass through.
- **Pause after typing** ignores gestures that begin within the selected interval (up to 1.5 seconds). The typing guard keeps only a timestamp. Gliscor also checks Escape during pointer hold or Live zone actions and checks for held keys before sending a shortcut. It does not log keystrokes.
- **Start at sign-in** opens the current executable. Turn it off before moving or deleting this portable copy. Opening another v0.2 instance restores the first window.
- **Remember Live mode** restores the last saved mode independently of startup. Switching to Preview from the window or tray saves a pause. Close older versions before starting this build.

## Development

Use Node 24 for browser work. The browser demo accepts a mouse drag over the touchpad drawing and has no access to Windows controls.

```powershell
npm ci --ignore-scripts
npm test
npm run build
npm run dev
```

After `npm run build`, run `python -B tests-web/desktop_ui.py` on a machine with Python Playwright and Microsoft Edge. The Windows workflow runs the same suite against the production bundle in headless Edge. The tests simulate Tauri replies and exercise the controls without changing Windows settings.

Pull requests and pushes to main run workflow lint, version checks, frontend tests and a production web build before the Windows job. Windows builds from the committed Cargo lockfile, runs Clippy and executes the Rust tests. Pushes to main and manual runs also check the executable version and upload the portable ZIP.

Dependabot checks npm, Cargo and GitHub Actions weekly. The dependency audit workflow runs on dependency changes, weekly and on demand. It checks the npm lockfile for high or critical advisories and the Cargo lockfile against RustSec. Review dependency pull requests before merging them.

On Windows with Rust MSVC and the Tauri prerequisites installed, run the native app with the following commands.

```powershell
npm run tauri -- icon frontend/mark.svg
npm run tauri -- dev
```

The [swipe fixtures](tests-web/swipes.json) run in the browser model and in Rust with synthetic input and simulated outputs. At default sensitivity, an upward half-pad swipe from 50 should reach 80 whether it takes one movement report or fifty. The Windows worker groups updates within each swipe, preserves reversals at the limits and waits at least 16 ms between writes. A normal lift lets the last adjustment finish. Cancelling a swipe discards its pending adjustment.

Before relying on a build, try both edges in Preview, start in the center and cross an edge, and try two-finger scrolling. Only deliberate one-finger swipes starting on an enabled edge should change a meter. Actual brightness steps depend on the panel.

## Acknowledgments

[Margin](https://github.com/arxhr007/margin/tree/7275d90f0720ddb13581e3140557e065b93614a8) informed the gesture behavior and the Windows implementation. Portions of the HID reader and panel brightness control were adapted under its MIT license. See [third-party notices](THIRD-PARTY-NOTICES.txt).
