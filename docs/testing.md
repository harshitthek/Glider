# Testing Gliscor

Choose a check that exercises the behavior you changed. A passing browser simulation says nothing about whether a given panel accepts a brightness change.

## Automated checks

Run commands from the repository root after [setting up the project](development.md).

| Command | What it checks |
| --- | --- |
| `npm test` | Node tests for the browser model, settings and shared swipe fixtures |
| `npm run build` | TypeScript and the production frontend bundle |
| `python -B .github/check_versions.py` | Package names and versions across manifests and lockfiles, using Python 3.11 or newer |
| `python -B tests-web/desktop_ui.py` | Desktop interactions with simulated Tauri replies in headless Edge. Requires a current `dist/`, Python Playwright and Microsoft Edge. |
| `git diff --check` | Whitespace errors in unstaged changes |

After generating the icon and building the frontend, these are the Windows runner’s native checks.

```powershell
cargo clippy --manifest-path src-tauri/Cargo.toml --release --locked --all-targets --features tauri/custom-protocol -- -D clippy::correctness
cargo test --manifest-path src-tauri/Cargo.toml --release --locked --features tauri/custom-protocol
```

The [reader integration test](../src-tauri/tests/level_reader.rs) launches the executable in helper mode and checks a reply before any panel subscription exists. The [desktop suite](../tests-web/desktop_ui.py) intercepts the native bridge. Neither proves physical touchpad input.

## Add a swipe regression

The browser and Rust suites both read [swipes.json](../tests-web/swipes.json). A path is a sequence of vertical positions from 0 at the top to 1 at the bottom. Each entry starts from an explicit level.

```json
{ "name": "half up", "level": 50, "path": [0.75, 0.25], "expected": 80 }
```

For a report-rate bug, add the same path with intermediate points. For a boundary bug, include the value immediately below the threshold and the exact boundary. For a delayed write, exercise [the runtime tests](../src-tauri/src/runtime/tests.rs) with a simulated recipient. Check both the displayed level and the final write.

## Physical Windows checklist

Record the commit, laptop model, Windows build, audio output, panel and any attached mouse. Before testing Live, note the original volume, mute state and brightness. Use small changes and restore them afterward.

| Check | Expected result |
| --- | --- |
| Preview each side, then start in the middle | Only contacts beginning inside an active strip change a preview meter. Windows levels stay unchanged. |
| Add a second finger or click during a swipe | The gesture stops until lift. Ordinary two-finger scrolling still works. |
| Calibrate, discard, then calibrate and apply | Only the applied tuning survives restart. |
| Edit a split, try a diagonal corner and close with **Done** | One region wins or none. The editor discards unkept changes. |
| Save a zone with **Keep zones** and **Apply changes**, then reopen it | The saved assignment returns. Preview displays commands without sending them. |
| Try a 32% track swipe in a supported player | Two track requests. A toggle fires once per swipe. |
| Try a harmless shortcut with two empty editor windows, then switch away and back mid-swipe | Switching windows cancels the pending shortcut. Check both windows for unintended input. |
| Adjust each Live level with the window minimized | The intended Windows control changes. Volume adjustments preserve mute. |
| In Preview, turn on **Hold pointer during swipes**. Set the left edge to **On touch** with no delay and turn right hold off. Try both edges, choose **Apply changes**, then switch to Live. | Preview shows **Would hold pointer** only on the left. Live holds on the left. Both edges still adjust their assigned levels. |
| Set left travel to 10% and delay to 200 ms. Choose **Apply changes**. In Live, reverse a swipe and try a split left edge. | Movement stops only after the threshold and delay. Reversing keeps the hold. Both assigned halves follow the same rule. |
| Try lift, Esc, a second finger, a click, tray pause and connecting an external mouse during a hold | Movement returns. Another mouse remains usable. An interrupted swipe needs a clean lift before the next hold. |
| Lock, unlock, sleep and resume | A previous contact cannot produce a new adjustment. |

Mark unsupported hardware and untested cases explicitly. Include actual values and attempted gestures in a [device report](../SUPPORT.md).
