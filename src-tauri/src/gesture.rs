use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Volume,
    Brightness,
    #[default]
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub left: Action,
    pub right: Action,
    pub width: u8,
    pub sensitivity: u8,
    pub reverse: bool,
    #[serde(default)]
    pub startup: bool,
    #[serde(default)]
    pub remember_live: bool,
    #[serde(default = "indicator_default")]
    pub indicator: bool,
    #[serde(default)]
    pub typing_ms: u16,
    #[serde(default)]
    pub hold: bool,
}

fn indicator_default() -> bool { true }

impl Default for Settings {
    fn default() -> Self {
        Self {
            left: Action::Volume, right: Action::Brightness,
            width: 12, sensitivity: 3, reverse: false,
            startup: false, remember_live: false, indicator: true, typing_ms: 0, hold: false,
        }
    }
}

impl Settings {
    pub fn valid(self) -> bool {
        (6..=22).contains(&self.width) && (1..=5).contains(&self.sensitivity)
            && self.typing_ms <= 1500
    }

    pub fn action(self, edge: Edge) -> Action {
        match edge {
            Edge::Left => self.left,
            Edge::Right => self.right,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Touch {
    #[serde(skip)]
    pub id: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Default, Debug)]
pub struct Frame {
    pub touches: Vec<Touch>,
    pub blocked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cancel {
    Blocked,
    MultipleContacts,
    InvalidPosition,
    ChangedContact,
    Drift,
    Outside,
    Disabled,
    Typing,
    Reset,
}

#[derive(Debug, Default)]
pub enum Gesture {
    #[default]
    Idle,
    Ignored(Cancel),
    Tracking {
        edge: Edge,
        start: Touch,
        steps: i32,
        active: bool,
    },
}

impl Gesture {
    pub fn edge(&self) -> Option<Edge> {
        match self {
            Self::Tracking { edge, .. } => Some(*edge),
            _ => None,
        }
    }

    pub fn advance(&mut self, frame: &Frame, settings: Settings) -> Option<(Action, i32)> {
        if frame.blocked || frame.touches.len() > 1 {
            *self = Self::Ignored(if frame.blocked { Cancel::Blocked } else { Cancel::MultipleContacts });
            return None;
        }
        let Some(&touch) = frame.touches.first() else {
            *self = Self::Idle;
            return None;
        };
        if !(0.0..=1.0).contains(&touch.x) || !(0.0..=1.0).contains(&touch.y) {
            *self = Self::Ignored(Cancel::InvalidPosition);
            return None;
        }
        let width = f32::from(settings.width) / 100.0;
        if matches!(self, Self::Idle) {
            let edge = if touch.x <= width {
                Some(Edge::Left)
            } else if touch.x >= 1.0 - width {
                Some(Edge::Right)
            } else {
                None
            };
            *self = match edge {
                Some(edge) if settings.action(edge) != Action::Off => Self::Tracking {
                    edge, start: touch, steps: 0, active: false,
                },
                Some(_) => Self::Ignored(Cancel::Disabled),
                None => Self::Ignored(Cancel::Outside),
            };
            return None;
        }
        let Self::Tracking { edge, start, steps, active } = self else { return None };
        let distance = if *edge == Edge::Left { touch.x } else { 1.0 - touch.x };
        let dx = (touch.x - start.x).abs();
        let dy = start.y - touch.y;
        if touch.id != start.id {
            *self = Self::Ignored(Cancel::ChangedContact);
            return None;
        }
        if distance > width + 0.025 || (!*active && dx > 0.035 && dx > dy.abs()) {
            *self = Self::Ignored(Cancel::Drift);
            return None;
        }
        // Count whole steps from touch-down, so splitting the same travel into more
        // reports cannot accumulate floating-point error or lose a fractional step.
        let travel = (dy * 1_000_000.0).round() as i32;
        if !*active && (travel.abs() < 40_000 || dy.abs() < 1.5 * dx) {
            return None;
        }
        *active = true;
        let unit = [60_000, 45_000, 32_000, 24_000, 18_000][usize::from(settings.sensitivity) - 1];
        let total = travel / unit;
        let moved = total - *steps;
        if moved == 0 {
            return None;
        }
        *steps = total;
        let delta = moved * if settings.reverse { -2 } else { 2 };
        Some((settings.action(*edge), delta))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(x: f32, y: f32) -> Frame {
        Frame { touches: vec![Touch { id: 0, x, y }], blocked: false }
    }

    #[test]
    fn edges_direction_and_dead_zone() {
        for (x, action) in [(0.0, Action::Volume), (0.12, Action::Volume),
                            (0.88, Action::Brightness), (1.0, Action::Brightness)] {
            let mut g = Gesture::default();
            let s = Settings::default();
            assert_eq!(g.advance(&one(x, 0.5), s), None);
            assert_eq!(g.advance(&one(x, 0.47), s), None);
            assert_eq!(g.advance(&one(x, 0.4), s), Some((action, 6)));
            assert_eq!(g.advance(&one(x, 0.5), s), Some((action, -6)));
        }
    }

    #[test]
    fn crossing_from_middle_or_breaking_contact_requires_lift() {
        let s = Settings::default();
        let mut other = one(0.01, 0.51);
        other.touches[0].id = 1;
        let mut multi = one(0.01, 0.51);
        multi.touches.push(Touch { id: 1, x: 0.9, y: 0.1 });
        for interruption in [other, multi, one(0.5, 0.5), one(0.11, 0.5),
                             Frame { blocked: true, ..Frame::default() }] {
            let mut g = Gesture::default();
            g.advance(&one(0.01, 0.5), s);
            assert_eq!(g.advance(&interruption, s), None);
            assert_eq!(g.advance(&one(0.01, 0.1), s), None);
            g.advance(&Frame::default(), s);
            g.advance(&one(0.5, 0.9), s);
            assert_eq!(g.advance(&one(0.01, 0.2), s), None);
            g.advance(&Frame::default(), s);
            g.advance(&one(0.01, 0.9), s);
            assert_eq!(g.advance(&one(0.01, 0.0), s), Some((Action::Volume, 56)));
        }
    }

    #[test]
    fn assignments_and_validation() {
        let s = Settings { left: Action::Off, right: Action::Volume, reverse: true,
                           width: 22, sensitivity: 5, ..Settings::default() };
        let mut g = Gesture::Idle;
        g.advance(&one(0.0, 0.5), s);
        assert_eq!(g.advance(&one(0.0, 0.1), s), None);
        g.advance(&Frame::default(), s);
        g.advance(&one(0.8, 0.5), s);
        assert_eq!(g.advance(&one(0.8, 0.6), s), Some((Action::Volume, 10)));
        assert!(s.valid());
        for width in [0, 5, 23, 255] {
            assert!(!Settings { width, ..s }.valid());
        }
        for sensitivity in [0, 6, 255] {
            assert!(!Settings { sensitivity, ..s }.valid());
        }
        for raw in ["", "null", "{}"] {
            assert!(serde_json::from_str::<Settings>(raw).is_err());
        }
    }
}
