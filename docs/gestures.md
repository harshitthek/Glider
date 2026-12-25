# Gesture reference

Place **one finger** directly inside an enabled strip. A swipe belongs to the strip where it began. Crossing into a strip from the middle never starts a control.

| Gesture | Default result |
| --- | --- |
| Slide up or down the left side | Raise or lower volume |
| Slide up or down the right side | Raise or lower built-in brightness |
| Start in the middle | Leave the levels alone |
| Lift | Finish the swipe. A final pending level can still reach Windows. |
| Click, add a finger or drift out of the strip | Cancel pending movement until every finger lifts |

A swipe needs about 4% travel along the intended axis to activate. For a vertical swipe, that means 4% of the pad’s height. Motion along the strip must also be at least 1.5 times the sideways travel. The recognizer allows a little drift beyond the boundary after you start.

Try a half-height upward swipe at **Normal** sensitivity from a Preview level of 50%. It should reach 80%. Make the same swipe more slowly and compare. See [how sensitivity works](configuration.md#sensitivity).

## Try extra zones

In **Preview**, choose **Try zones**. A new layout starts with the extra zones off. Reopening the editor shows your current draft or saved assignments. Select a strip on the map or use the fields below it.

![A simulated horizontal volume swipe followed by a brightness swipe on the lower left side](assets/demos/zones.gif)

- **Top** and **Bottom** each cover 12% of the pad height. Choose Volume or Brightness. Slide right to increase and left to decrease.
- **Lower left** and **Lower right** split a side at its midpoint. The lower half includes the midpoint and inherits that side’s tuning. Choose **Unsplit** to restore the whole side.
- **Striped corners** mark two possible directions. Start straight along one edge to select it. An even diagonal selects neither.
- **Corner play/pause and mute** assigns play/pause to a tap released within 220 ms and mute to a steady hold of at least 500 ms. Live sends the action on lift. A release between those thresholds has no corner action. A physical click cancels recognition.

Choose **Keep zones** to add the layout to your draft. Choose **Apply changes** to save it, then switch to **Live**. **Done**, **Esc** or switching windows discards edits still inside the zone editor. Earlier draft edits survive.

## Media and shortcuts

Choose a top or bottom strip. Try a swipe in Preview to see the action and step count. Preview sends no commands to other apps.

![A simulated swipe to the right previews two next-track commands](assets/demos/media.gif)

| Assignment | What happens in Live |
| --- | --- |
| Tracks | Every 16% of the pad width skips one track. Swipe right for next or left for previous. Reversing retraces any unfinished distance first. |
| Play / pause or Toggle mute | Swipe 16% either way to toggle once. Lift before repeating. Mute affects the default audio output. |
| Seek 10s | Swipe left to jump back or right to jump forward once. The player must report a seekable range. |
| Shortcut | Send one combination to the active app. Choose Ctrl or Alt, optional Shift, and a letter, number, arrow or F1–F12. Alt + F4 is blocked. |

Use **Preview shortcut** to try a combination, **Cancel** to keep the previous binding or **Clear** to turn off the strip.

Playback follows the current Windows media session, which can belong to a background player. Release held modifiers and keep the receiving app in focus until a shortcut finishes. Gliscor cancels pending actions when it detects a window switch or Esc. A last-moment focus change can still redirect a keystroke. Avoid bindings that send, delete or confirm without a prompt.

Queued commands expire after 500 ms. If a step fails, check the status line and the player before retrying. [Troubleshoot a command](troubleshooting.md#media-or-shortcuts-do-nothing).
