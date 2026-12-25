use super::*;
use crate::gesture::{Cancel, Frame, Gesture};

fn point(x: f32, y: f32) -> Frame {
    Frame { touches: vec![Touch { id: 1, x, y }], blocked: false }
}

fn trial() -> ZonePreview {
    ZonePreview::new(Settings::default(), Zones {
        top: Action::Brightness, bottom: Action::Volume,
        lower_left: Action::Brightness, lower_right: Action::Volume, corners: true,
    })
}

fn send(g: &mut Gesture, map: &mut ZonePreview, frame: Frame, ms: u32) -> Option<(Action, i32)> {
    g.preview_zones(&frame, Settings::default(), map, ms)
}

#[test]
fn each_corner_waits_for_a_dominant_axis_and_keeps_the_original_anchor() {
    for (x, dx, side, upper, lower) in [
        (0.04, 0.16, Strip::Left, Action::Volume, Action::Brightness),
        (0.96, -0.16, Strip::Right, Action::Brightness, Action::Volume),
    ] {
        for (y, dy, end, horizontal_action, vertical_action) in [
            (0.04, 0.16, Strip::Top, Action::Brightness, upper),
            (0.96, -0.16, Strip::Bottom, Action::Volume, lower),
        ] {
            for horizontal in [false, true] {
                let mut map = trial();
                let mut g = Gesture::Idle;
                assert_eq!(send(&mut g, &mut map, point(x, y), 0), None);
                assert_eq!(send(&mut g, &mut map, point(x + dx * 0.3, y + dy * 0.3), 30), None);
                assert!(matches!(g, Gesture::Choosing { .. }));
                assert!(map.active.is_none());
                let next = if horizontal { point(x + dx, y) } else { point(x, y + dy) };
                let change = send(&mut g, &mut map, next, 60);
                let active = map.regions[map.active.unwrap()];
                assert_eq!(active.strip, if horizontal { end } else { side });
                let travel = if horizontal { dx } else { -dy };
                let action = if horizontal { horizontal_action } else { vertical_action };
                let delta = if travel > 0.0 { 10 } else { -10 };
                assert_eq!(change, Some((action, delta)));
                assert_eq!(send(&mut g, &mut map, Frame::default(), 80), None);
                assert!(map.corner.is_none() && map.active.is_none());
            }
        }
    }
}

#[test]
fn ties_short_slides_and_center_starts_cannot_pick_up_an_action() {
    for path in [
        [(0.04, 0.04), (0.10, 0.10), (0.11, 0.11)],
        [(0.04, 0.04), (0.065, 0.04), (0.04, 0.04)],
        [(0.5, 0.5), (0.5, 0.01), (0.8, 0.01)],
        [(0.1201, 0.1201), (0.02, 0.05), (0.02, 0.8)],
    ] {
        let mut map = trial();
        let mut g = Gesture::Idle;
        for (x, y) in path {
            assert_eq!(send(&mut g, &mut map, point(x, y), 50), None);
            assert!(map.active.is_none());
        }
        assert_eq!(send(&mut g, &mut map, Frame::default(), 100), None);
        assert!(map.corner.is_none());
    }
}

#[test]
fn exact_horizontal_boundaries_are_inclusive_and_motion_cannot_switch_strips() {
    for (y, action) in [(0.12, Action::Brightness), (0.88, Action::Volume)] {
        let mut map = trial();
        let mut g = Gesture::Idle;
        send(&mut g, &mut map, point(0.5, y), 0);
        assert_eq!(send(&mut g, &mut map, point(0.34, y), 20), Some((action, -10)));
        assert_eq!(send(&mut g, &mut map, point(0.02, 0.5), 50), None);
        assert!(matches!(g, Gesture::Ignored(Cancel::Drift)));
        assert_eq!(send(&mut g, &mut map, point(0.02, 0.75), 60), None);
    }
}

#[test]
fn midpoint_belongs_to_lower_segment_and_crossing_keeps_the_original_action() {
    for (x, upper, lower) in [(0.12, Action::Volume, Action::Brightness),
                              (0.88, Action::Brightness, Action::Volume)] {
        for (y, travel, segment, expected) in [
            (0.5, 0.16, Segment::Lower, (lower, 10)),
            (0.4999, -0.16, Segment::Upper, (upper, -10)),
        ] {
            let mut map = trial();
            let mut g = Gesture::Idle;
            send(&mut g, &mut map, point(x, y), 0);
            let index = map.active.unwrap();
            assert_eq!(map.regions[index].segment, segment);
            assert_eq!(send(&mut g, &mut map, point(x, y - travel), 30), Some(expected));
            assert_eq!(map.active, Some(index));
        }
    }
}

#[test]
fn corner_tap_waits_for_lift_and_hold_latches_even_across_clock_wrap() {
    let mut map = trial();
    let mut g = Gesture::Idle;
    for (length, expected) in [(220, Some("tap")), (221, None), (499, None), (500, Some("hold"))] {
        send(&mut g, &mut map, point(0.05, 0.04), 0);
        assert!(map.corner.is_none());
        send(&mut g, &mut map, Frame::default(), length);
        assert_eq!(map.corner.map(|c| c.kind), expected);
    }
    let start = u32::MAX - 20;
    for ms in [0, 150, 300, 499, 500] {
        assert_eq!(send(&mut g, &mut map, point(0.05, 0.04), start.wrapping_add(ms)), None);
        assert_eq!(map.corner.is_some(), ms == 500);
    }
    assert_eq!(map.corner.take().unwrap().kind, "hold");
    assert_eq!(send(&mut g, &mut map, point(0.05, 0.04), 700), None);
    assert_eq!(send(&mut g, &mut map, point(0.05, 0.70), 770), None);
    send(&mut g, &mut map, Frame::default(), 790);
    assert!(map.corner.is_none());
}

#[test]
fn corner_labels_use_the_intersection_and_clear_on_contact_replacement() {
    for (x, side) in [(0.12, Strip::Left), (0.88, Strip::Right)] {
        for (y, end) in [(0.12, Strip::Top), (0.88, Strip::Bottom)] {
            let mut map = trial();
            let mut g = Gesture::Idle;
            send(&mut g, &mut map, point(x, y), 0);
            send(&mut g, &mut map, Frame::default(), 200);
            assert_eq!(map.corner, Some(Corner { side, end, kind: "tap" }));
            send(&mut g, &mut map, point(x, y), 250);
            assert!(map.corner.is_none());
            send(&mut g, &mut map, point(x, y), 750);
            assert_eq!(map.corner, Some(Corner { side, end, kind: "hold" }));
            let mut replacement = point(x, y);
            replacement.touches[0].id = 2;
            assert_eq!(send(&mut g, &mut map, replacement, 770), None);
            assert!(matches!(g, Gesture::Ignored(Cancel::ChangedContact)));
            assert!(map.corner.is_none());
        }
    }
}

#[test]
fn a_selected_slide_cannot_turn_into_a_hold_or_switch_axes_on_return() {
    for horizontal in [false, true] {
        let mut g = Gesture::Idle;
        let mut map = trial();
        send(&mut g, &mut map, point(0.03, 0.03), 0);
        let (along, across, action, delta) = if horizontal {
            (point(0.19, 0.03), point(0.03, 0.19), Action::Brightness, 10)
        } else {
            (point(0.03, 0.19), point(0.19, 0.03), Action::Volume, -10)
        };
        assert_eq!(send(&mut g, &mut map, along, 70), Some((action, delta)));
        let selected = map.active;
        assert_eq!(send(&mut g, &mut map, point(0.03, 0.03), 120), Some((action, -delta)));
        assert_eq!(map.active, selected);
        assert!(g.take_hold(620).is_none());
        assert_eq!(send(&mut g, &mut map, across, 650), None);
        assert!(matches!(g, Gesture::Ignored(Cancel::Drift)));
        send(&mut g, &mut map, Frame::default(), 680);
        assert!(map.active.is_none() && map.corner.is_none());
    }
}

#[test]
fn inactive_strips_cannot_compete_and_corner_diagnostics_are_opt_in() {
    let mut settings = Settings::default();
    settings.left.action = Action::Off;
    let options = Zones { top: Action::Brightness, ..Zones::default() };
    let mut map = ZonePreview::new(settings, options);
    let mut g = Gesture::Idle;
    send(&mut g, &mut map, point(0.03, 0.04), 0);
    assert_eq!(map.regions[map.active.unwrap()].strip, Strip::Top);
    assert_eq!(send(&mut g, &mut map, point(0.19, 0.04), 40), Some((Action::Brightness, 10)));
    send(&mut g, &mut map, Frame::default(), 50);
    for duration in [100, 500] {
        send(&mut g, &mut map, point(0.97, 0.04), 0);
        assert!(matches!(g, Gesture::Choosing { .. }));
        send(&mut g, &mut map, Frame::default(), duration);
        assert!(map.corner.is_none());
    }
}

#[test]
fn serialized_map_matches_the_recognizer_for_asymmetric_drafts() {
    let mut settings = Settings::default();
    settings.left.width = 6;
    settings.right.width = 22;
    let mut map = ZonePreview::new(settings, Zones { lower_right: Action::Volume, ..Zones::default() });
    let mut g = Gesture::Idle;
    send(&mut g, &mut map, point(0.78, 0.5), 0);
    let json = serde_json::to_value(&map).unwrap();
    assert_eq!(json["regions"][0]["width"], 6);
    let active = &json["regions"][json["active"].as_u64().unwrap() as usize];
    assert_eq!(active, &serde_json::json!({
        "strip": "right", "segment": "lower", "axis": "vertical",
        "x": 78, "y": 50, "width": 22, "height": 50,
        "tuning": { "action": "volume", "width": 22, "sensitivity": 3, "reverse": false }
    }));
    for invalid in ["", "null", "{}", r#"{"top":"volume","bottom":"off","lower_left":"off","lower_right":"off","corners":true,"live":true}"#] {
        assert!(serde_json::from_str::<Zones>(invalid).is_err());
    }
}

#[test]
fn click_extra_finger_or_changed_contact_cancels_both_candidates_until_lift() {
    let mut multi = point(0.03, 0.05);
    multi.touches.push(Touch { id: 2, x: 0.6, y: 0.6 });
    let mut other = point(0.03, 0.05);
    other.touches[0].id = 2;
    for frame in [Frame { blocked: true, ..Frame::default() }, multi, other] {
        let mut map = trial();
        let mut g = Gesture::Idle;
        send(&mut g, &mut map, point(0.03, 0.05), 0);
        assert_eq!(send(&mut g, &mut map, frame, 40), None);
        assert!(matches!(g, Gesture::Ignored(_)));
        assert_eq!(send(&mut g, &mut map, point(0.45, 0.05), 60), None);
        send(&mut g, &mut map, Frame::default(), 80);
        assert!(map.corner.is_none() && map.active.is_none());
    }
}
