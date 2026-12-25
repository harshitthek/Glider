# Configure Gliscor

On a fresh setup the left edge controls volume and the right edge controls brightness. Both start 12% wide at Normal sensitivity. You can tune each side separately.

## Change an edge

1. Select **Left** or **Right**. Use the action menu beside its meter to choose **Volume**, **Brightness** or **Disabled**.
2. Drag the boundary on the pad, or use **Edge width**. Each strip can occupy 6–22% of the pad width. Narrow it if normal pointing starts too many adjustments.
3. Choose **Sensitivity** and, if needed, **Reverse direction**. Reversing makes a downward swipe increase the level.
4. Test in **Preview**. Choose **Apply changes** to save or **Discard** to return to the applied settings.

**Link from left** copies the selected left edge’s width, speed and direction to the right. Select the right edge to copy in the other direction. Choose **Linked** to separate them again. **Swap actions** exchanges volume and brightness assignments without moving the tuning.

To adjust a boundary by keyboard, press Tab until the boundary is focused. Use the arrow keys, Home for 6% or End for 22%. Esc cancels a drag.

In **Live**, unsaved edits do not affect Windows. The handles show proposed widths while the shaded strips and meters follow saved settings. Resolve pending changes in Preview before switching to Live.

## Sensitivity

Each complete step moves the requested level by two percentage points. Gliscor counts distance from the start of the swipe, independent of how many reports the pad sends.

| Speed | Pad height per step | Change for a half-height swipe |
| --- | ---: | ---: |
| Slowest | 6% | 16 points |
| Slow | 4.5% | 22 points |
| Normal | 3.2% | 30 points |
| Fast | 2.4% | 40 points |
| Fastest | 1.8% | 54 points |

These figures assume a straight swipe after activation with room to move before the 0% or 100% limit. Your panel may round to supported levels. [Calibrate an edge](calibration.md) to choose a speed from your usual reach.

## Windows settings

Open the sliders button beside **?**.

![Gliscor Windows settings in the desktop interface with simulated device availability](assets/screenshots/windows-settings.png)

| Option | Default | Behavior |
| --- | --- | --- |
| Show level on screen | On | Shows the requested and reported levels during Live adjustments. The meter disappears after 1.2 seconds. |
| Hold pointer during swipes | Off | Holds movement after recognition on compatible hardware. Release with lift or Esc. Clicks and scrolling still pass through. |
| Pause after typing | Off | Ignores contacts that start within 50–1500 ms of a keypress, in 50 ms increments. Set to zero to disable. |
| Start at sign-in | Off | Opens this executable when you sign in. Turn it off before moving the program. |
| Remember Live mode | Off | Restores the last saved mode independently of sign-in. Switching to Preview also pauses the next launch. |

## Saved settings

The file is `%APPDATA%\dev.harshitthek.glider\settings.json`. The original identifier keeps existing preferences working after the rename. The development build reads the original flat file and versions 2 through 4. Shared tuning from older versions opens linked. Loading leaves the file untouched. Saving writes version 3 for standard edges or version 4 when extra zones are enabled.

Back up the file before testing older builds. If Gliscor cannot read it, follow [settings recovery](troubleshooting.md#saved-settings-unavailable).
