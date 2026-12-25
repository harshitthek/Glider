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

In **Preview**, choose **Try zones**. Select a strip on the map or use the fields below it. These assignments last only while the guide is open on this build.

![A simulated horizontal volume swipe followed by a brightness swipe on the lower left side](assets/demos/zones.gif)

- **Top** and **Bottom** each cover 12% of the pad height. Choose Volume or Brightness. Slide right to increase and left to decrease.
- **Lower left** and **Lower right** split a side at its midpoint. The lower half includes the midpoint and inherits that side’s tuning. Choose **Unsplit** to restore the whole side.
- **Striped corners** mark two possible directions. Start straight along one edge to select it. An even diagonal selects neither.
- **Show corner taps and holds** labels a tap released within 220 ms or a steady hold of at least 500 ms. A release between those thresholds has no corner action. A physical click cancels recognition.

Choose **Done**, press **Esc** or switch windows to close the guide. Earlier edge edits remain in the draft. The simulated demo above shows the zone editor on `main`. For media commands under development see [the roadmap](roadmap.md).
