# Calibrate an edge

Use this guide when one comfortable swipe changes the level too much or when you have trouble staying inside a narrow strip. Calibration is available in the Windows development build.

1. Switch to **Preview**. Select an enabled side and choose **Calibrate**.
2. Start inside the orange strip. Glide straight up or down at least one tenth of the pad height, then lift. Use a comfortable distance.
3. Repeat twice. The numbered dots mark your starting points. Select **Start over** if you want three new samples.
4. Enter **Points per swipe** from 1 to 50. Read the suggested width, speed and estimated change.
5. Choose **Try in Preview**. Test both directions, a center start and two-finger scrolling. You can calibrate the other side or skip it.
6. Choose **Apply changes** to save, or **Discard** to return to the applied settings.

![Three simulated swipes on the left edge lead to a proposed width and speed](assets/demos/calibration.gif)

[View the result without animation](assets/screenshots/calibration.png)

## Why the suggested change can differ

The guide chooses a strip that covers all three starts and accommodates the swipe paths. It takes the middle of the three travel distances and picks the closest of the five available speeds.

In the example, the median travel is 42% of the pad height. At **Slowest**, each 6% of travel adds two points. Seven steps give 14 points, the nearest available result to the requested 10.

## Retry or reset

- **Too short** means the start and end were less than 10% of the pad height apart. Lift and try a longer stroke.
- **Moved sideways** means the stroke drifted too far from the starting line. Try gliding closer to the edge.
- **Second finger detected** means you need to lift all fingers and try one finger again.
- Cancelling or switching windows clears the samples and preserves earlier draft edits. Changing touchpads starts a new set of samples.

The reset arrow beside **Calibrate** restores the selected side’s default tuning and keeps its action. Resetting or calibrating separates linked edges only if the tuning changes. To separate them without changing the tuning, select **Linked**.
