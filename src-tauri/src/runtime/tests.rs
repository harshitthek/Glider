use super::*;
use std::time::Duration;

fn at(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

fn touch(x: f32, y: f32) -> Frame {
    Frame { touches: vec![Touch { id: 3, x, y }], blocked: false }
}

#[derive(serde::Deserialize)]
struct Trace {
    name: String,
    level: i32,
    path: Vec<f32>,
    expected: i32,
}

impl Trace {
    // Preserve the turning points and duration. Only the sampling rate changes.
    fn frames(&self, x: f32, count: u64) -> Vec<(Duration, Frame)> {
        let mut frames = vec![(Duration::ZERO, touch(x, self.path[0]))];
        for (leg, pair) in self.path.windows(2).enumerate() {
            for i in 1..=count {
                let y = pair[0] + (pair[1] - pair[0]) * (i as f32 / count as f32);
                frames.push((at(150 * leg as u64 + 150 * i / count), touch(x, y)));
            }
        }
        frames.push((at(150 * (self.path.len() as u64 - 1) + 1), Frame::default()));
        frames
    }
}

// A deterministic device with a controlled clock. Exercise the same ticket,
// target resolution and completion path as a real read followed by a write.
fn deliver(state: &mut Runtime, now: Instant, expected: Action, level: &mut i32) {
    let ticket = state.delivery.next(now).expect("pending adjustment");
    assert_eq!(ticket.action, expected);
    let target = state.delivery.target(ticket, *level, now).unwrap();
    assert!((0..=100).contains(&target));
    *level = target;
    state.finish(ticket, Some(target));
}

#[test]
fn replay_preview_and_live_with_immediate_and_delayed_writes() {
    let cases: Vec<Trace> = serde_json::from_str(include_str!("../../../tests-web/swipes.json")).unwrap();
    let start = Instant::now();
    for case in cases {
        for (x, action) in [(0.02, Action::Volume), (0.98, Action::Brightness)] {
            for count in [1, 2, 3, 10, 50] {
                for delay in [Duration::ZERO, at(60), at(400)] {
                    let mut preview = Runtime::default();
                    *preview.view.level(action) = Some(case.level);
                    let mut live = Runtime::default();
                    live.configure(Settings::default(), true);
                    let mut device = case.level;
                    let mut ready = start + delay;
                    let mut activated = false;
                    for (offset, frame) in case.frames(x, count) {
                        let now = start + offset;
                        let copy = Frame { touches: frame.touches.clone(), blocked: frame.blocked };
                        assert!(!preview.receive(Ok(copy), now));
                        live.receive(Ok(frame), now);
                        activated |= matches!(live.gesture, Gesture::Tracking { active: true, .. });
                        if now >= ready && live.delivery.next(now).is_some() {
                            deliver(&mut live, now, action, &mut device);
                            ready = now + delay;
                        }
                    }
                    if live.delivery.next(ready).is_some() {
                        deliver(&mut live, ready, action, &mut device);
                    }
                    assert_eq!(activated, case.path.iter().any(|y| (case.path[0] - y).abs() >= 0.04));
                    assert_eq!(*preview.view.level(action), Some(case.expected), "{}", case.name);
                    assert_eq!(device, case.expected, "{} / {count} / {delay:?}", case.name);
                    assert!(preview.delivery.next(ready).is_none());
                    assert!(live.delivery.next(ready).is_none());
                }
            }
        }
    }
}

fn live_swipe(now: Instant) -> Runtime {
    let mut state = Runtime::default();
    state.configure(Settings::default(), true);
    assert!(!state.receive(Ok(touch(0.02, 0.75)), now));
    assert!(state.receive(Ok(touch(0.02, 0.65)), now));
    state
}

#[test]
fn cancellation_during_read_discards_the_target_until_lift() {
    let now = Instant::now();
    let mut other = touch(0.02, 0.25);
    other.touches[0].id = 9;
    let mut multi = touch(0.02, 0.35);
    multi.touches.push(Touch { id: 4, x: 0.98, y: 0.5 });
    for (frame, reason) in [
        (Frame { blocked: true, ..Frame::default() }, Cancel::Blocked),
        (other, Cancel::ChangedContact),
        (multi, Cancel::MultipleContacts),
        (touch(0.4, 0.5), Cancel::Drift),
        (touch(0.02, f32::NAN), Cancel::InvalidPosition),
        (touch(-0.01, 0.5), Cancel::InvalidPosition),
        (touch(0.02, 1.01), Cancel::InvalidPosition),
    ] {
        let mut state = live_swipe(now);
        let old = state.delivery.next(now).unwrap();
        assert!(!state.receive(Ok(frame), now));
        assert!(matches!(state.gesture, Gesture::Ignored(r) if r == reason));
        assert!(!state.receive(Ok(touch(0.02, 0.1)), now));
        assert_eq!(state.delivery.target(old, 50, now), None);
        state.finish(old, Some(56));
        assert_eq!(state.view.volume, None);
        state.receive(Ok(Frame::default()), now);
        state.receive(Ok(touch(0.02, 0.75)), now);
        assert!(state.receive(Ok(touch(0.02, 0.25)), now));
    }
}

#[test]
fn center_starts_and_disabled_edges_never_enqueue() {
    let now = Instant::now();
    for (x, reason) in [(0.5, Cancel::Outside), (0.02, Cancel::Disabled)] {
        let mut state = Runtime::default();
        state.configure(Settings { left: Action::Off, ..Settings::default() }, true);
        state.receive(Ok(touch(x, 0.75)), now);
        assert!(matches!(state.gesture, Gesture::Ignored(r) if r == reason));
        assert!(!state.receive(Ok(touch(0.98, 0.25)), now));
        assert!(state.delivery.next(now).is_none());
    }
}

#[test]
fn updates_during_read_and_write_use_the_latest_target() {
    let now = Instant::now();
    let mut state = live_swipe(now);
    let first = state.delivery.next(now).unwrap();
    state.receive(Ok(touch(0.02, 0.25)), now + at(50));
    assert_eq!(state.delivery.target(first, 50, now + at(90)), Some(80));
    state.receive(Ok(touch(0.02, 0.75)), now + at(100));
    state.receive(Ok(Frame::default()), now + at(101));
    state.finish(first, Some(80));
    let mut level = 80;
    deliver(&mut state, now + at(110), Action::Volume, &mut level);
    assert_eq!(level, 50);
    assert!(state.delivery.next(now + at(111)).is_none());
}

#[test]
fn consecutive_swipes_finish_in_order_even_with_the_same_action() {
    let now = Instant::now();
    let mut state = live_swipe(now);
    state.receive(Ok(Frame::default()), now);
    for x in [0.02, 0.98] {
        state.receive(Ok(touch(x, 0.25)), now);
        state.receive(Ok(touch(x, 0.75)), now);
        state.receive(Ok(Frame::default()), now);
    }
    let mut volume = 98;
    let mut brightness = 50;
    deliver(&mut state, now, Action::Volume, &mut volume);
    assert_eq!(volume, 100);
    deliver(&mut state, now, Action::Volume, &mut volume);
    assert_eq!(volume, 70);
    deliver(&mut state, now, Action::Brightness, &mut brightness);
    assert_eq!(brightness, 20);
}

#[test]
fn expiry_pause_settings_and_disconnect_invalidate_delayed_reads() {
    let now = Instant::now();
    let mut state = live_swipe(now);
    let old = state.delivery.next(now + at(499)).unwrap();
    assert_eq!(state.delivery.target(old, 50, now + at(500)), None);
    for reset in [false, true] {
        let mut state = live_swipe(now);
        let old = state.delivery.next(now).unwrap();
        state.configure(Settings::default(), reset);
        state.configure(Settings::default(), true);
        assert_eq!(state.delivery.target(old, 50, now), None);
        assert!(!state.receive(Ok(touch(0.02, 0.25)), now));
    }
    let mut state = live_swipe(now);
    let old = state.delivery.next(now).unwrap();
    assert!(!state.receive(Err("disconnected"), now));
    assert!(!state.receive(Ok(touch(0.02, 0.25)), now));
    assert_eq!(state.delivery.target(old, 50, now), None);
}
