# Gliscor roadmap

The version in the development manifests identifies a build. It does not tell you which features have been published. Check [Releases](https://github.com/harshitthek/Gliscor/releases) for downloads and the [changelog](../CHANGELOG.md) for changes since the last release.

## Available today

| Stage | Scope |
| --- | --- |
| [Glider v0.1](https://github.com/harshitthek/Gliscor/releases/tag/v0.1) | Two edges, shared tuning, volume, brightness and Preview |
| Gliscor on `main`, phases 1–3 | Consistent steps, interrupted gesture recovery, tray controls and Windows preferences |
| Phases [4](https://github.com/harshitthek/Gliscor/pull/5) and [5](https://github.com/harshitthek/Gliscor/pull/6) | Independent edges, linking and guided calibration |
| [Phase 6](https://github.com/harshitthek/Gliscor/pull/7) | Top and bottom strips, split sides and corners in Preview |

## Media and shortcuts

[Phase 7, PR #8](https://github.com/harshitthek/Gliscor/pull/8) proposes saved zones, track changes, play/pause, mute, seeking and keyboard shortcuts. The example below shows the proposed UI with simulated contacts. The second step is a second track request. The player receives no commands in Preview.

<details>
<summary>Watch the two-step track preview from PR #8</summary>

![An example rightward swipe along the top strip counts two next-track steps](assets/demos/media.gif)

</details>

## Next priorities

- **Test coverage.** Replay more device reports and interruptions, add accessibility and visual checks, and measure how long the Windows checks take.
- **Cursor control.** Tune pointer hold independently by edge. Verify that another mouse stays usable and the cursor always releases after an interruption.
- **Windows installation.** Add a per-user installer while keeping the portable ZIP. Preserve preferences and update the startup path on upgrades.
- **macOS and Linux.** Share gesture recognition and build a Preview on each platform. Validate input permissions and device support before offering Live controls.

## Later work

| Phase | Goal | Evidence needed |
| --- | --- | --- |
| 8 | Pause gestures in selected apps, then add app profiles | A focus change cannot redirect a pending action. |
| 9 | Settings import, export and upgrades | A user can review changes before activating an imported layout. |
| 10 | Release validation | Hardware checks cover ordinary navigation, interruptions, recovery and rollback. |

Plans may change as [device reports](../SUPPORT.md) come in. No release date is attached to these items.
