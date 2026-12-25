use super::{Action, Edge, EdgeSettings, Settings, Touch};
use serde::{Deserialize, Serialize};

// These bindings live only for a Preview session. Off on a lower half keeps
// that whole side intact, including its action, speed and direction.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Zones {
    pub top: Action,
    pub bottom: Action,
    pub lower_left: Action,
    pub lower_right: Action,
    pub corners: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Strip { Left, Right, Top, Bottom }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Segment { Whole, Upper, Lower }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis { Horizontal, Vertical }

// The UI draws these integer percentages directly. In particular the right
// and bottom cutoffs are evaluated as (100 - width) / 100, not 1 - width/100.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Region {
    pub strip: Strip,
    pub segment: Segment,
    pub axis: Axis,
    pub x: u8,
    pub y: u8,
    pub width: u8,
    pub height: u8,
    pub tuning: EdgeSettings,
}

impl Region {
    pub fn side(edge: Edge, segment: Segment, tuning: EdgeSettings) -> Self {
        let (strip, x) = match edge {
            Edge::Left => (Strip::Left, 0),
            Edge::Right => (Strip::Right, 100 - tuning.width),
        };
        let (y, height) = match segment {
            Segment::Whole => (0, 100),
            Segment::Upper => (0, 50),
            Segment::Lower => (50, 50),
        };
        Self { strip, segment, axis: Axis::Vertical, x, y, width: tuning.width, height, tuning }
    }

    fn horizontal(strip: Strip, action: Action) -> Self {
        let height = 12;
        Self {
            strip, segment: Segment::Whole, axis: Axis::Horizontal, x: 0,
            y: if strip == Strip::Top { 0 } else { 100 - height }, width: 100, height,
            tuning: EdgeSettings { action, width: height, sensitivity: 3, reverse: false },
        }
    }

    pub fn contains(self, p: Touch) -> bool {
        let fraction = |percent: u8| f32::from(percent) / 100.0;
        p.x >= fraction(self.x) && p.x <= fraction(self.x + self.width)
            && p.y >= fraction(self.y) && p.y <= fraction(self.y + self.height)
            && !(self.segment == Segment::Upper && p.y >= 0.5)
    }

    pub fn edge(self) -> Option<Edge> {
        match self.strip {
            Strip::Left => Some(Edge::Left),
            Strip::Right => Some(Edge::Right),
            Strip::Top | Strip::Bottom => None,
        }
    }

    pub fn inset(self, p: Touch) -> f32 {
        match self.strip {
            Strip::Left => p.x,
            Strip::Right => 1.0 - p.x,
            Strip::Top => p.y,
            Strip::Bottom => 1.0 - p.y,
        }
    }

    // Signed travel along the strip and unsigned travel across it.
    pub fn motion(self, start: Touch, p: Touch) -> (f32, f32) {
        let (dx, dy) = (p.x - start.x, start.y - p.y);
        match self.axis {
            Axis::Vertical => (dy, dx.abs()),
            Axis::Horizontal => (dx, dy.abs()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Corner {
    pub side: Strip,
    pub end: Strip,
    pub kind: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct ZonePreview {
    pub options: Zones,
    pub regions: Vec<Region>,
    pub active: Option<usize>,
    pub corner: Option<Corner>,
}

impl ZonePreview {
    pub fn new(settings: Settings, options: Zones) -> Self {
        let mut regions = Vec::with_capacity(6);
        for (edge, lower) in [(Edge::Left, options.lower_left), (Edge::Right, options.lower_right)] {
            let tuning = settings.edge(edge);
            if lower == Action::Off {
                regions.push(Region::side(edge, Segment::Whole, tuning));
            } else {
                regions.push(Region::side(edge, Segment::Upper, tuning));
                regions.push(Region::side(edge, Segment::Lower, EdgeSettings { action: lower, ..tuning }));
            }
        }
        regions.push(Region::horizontal(Strip::Top, options.top));
        regions.push(Region::horizontal(Strip::Bottom, options.bottom));
        Self { options, regions, active: None, corner: None }
    }

    pub fn clear(&mut self) {
        self.active = None;
        self.corner = None;
    }
}

#[cfg(test)]
mod tests;
