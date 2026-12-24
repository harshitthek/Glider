use crate::gesture::{Edge, Frame, Touch};
use serde::Serialize;

const COUNT: usize = 3;
const INTERRUPTED: &str = "Touch interrupted. Lift and try again.";
const LIFT: &str = "Lift all fingers to begin.";

#[derive(Clone, Serialize)]
pub struct Sample {
    x: f32,
    y: f32,
    travel: f32,
}

#[derive(Clone, Serialize)]
pub struct Calibration {
    pub side: Edge,
    pub samples: Vec<Sample>,
    pub message: Option<&'static str>,
    #[serde(skip)]
    stroke: Option<(Touch, Touch)>,
    #[serde(skip)]
    waiting_for_lift: bool,
}

impl Calibration {
    pub fn new(side: Edge, waiting_for_lift: bool) -> Self {
        Self {
            side, samples: Vec::with_capacity(COUNT), stroke: None, waiting_for_lift,
            message: waiting_for_lift.then_some(LIFT),
        }
    }

    pub fn interrupt(&mut self, message: &'static str) {
        if self.samples.len() == COUNT || self.waiting_for_lift { return; }
        self.stroke = None;
        self.message = Some(message);
        self.waiting_for_lift = true;
    }

    // Consume every report, including rejected contacts that could start and
    // finish between two UI polls. Only a clean lift commits a sample.
    pub fn receive(&mut self, frame: &Frame, typing: bool) {
        if self.samples.len() == COUNT { return; }
        if frame.touches.len() > 1 {
            self.interrupt("Second finger detected. Use one finger.");
        } else if frame.blocked {
            self.interrupt("Click or uncertain touch. Swipe without pressing.");
        } else if frame.touches.is_empty() {
            self.waiting_for_lift = false;
            if self.message == Some(LIFT) { self.message = None; }
            if let Some((start, end)) = self.stroke.take() {
                let travel = (end.y - start.y).abs();
                if (travel * 1_000_000.0).round() < 100_000.0 {
                    self.message = Some("Too short. Glide a little farther.");
                } else {
                    self.samples.push(Sample { x: start.x, y: start.y, travel });
                    self.message = None;
                }
            }
        } else if !self.waiting_for_lift {
            let point = frame.touches[0];
            if !(0.0..=1.0).contains(&point.x) || !(0.0..=1.0).contains(&point.y) {
                self.interrupt(INTERRUPTED);
                return;
            }
            let (outside, inset) = match self.side {
                Edge::Left => (point.x > 0.22, point.x),
                Edge::Right => (point.x < 0.78, 1.0 - point.x),
            };
            if let Some((start, _)) = self.stroke {
                if point.id != start.id {
                    self.interrupt(INTERRUPTED);
                } else if (point.x - start.x).abs() > 0.035 || inset > 0.245 {
                    self.interrupt("Moved sideways. Glide straight up or down.");
                } else {
                    self.stroke = Some((start, point));
                }
            } else if typing {
                self.interrupt("Typing pause. Lift, then try again.");
            } else if outside {
                self.interrupt("Started outside the strip. Start closer to the edge or adjust manually.");
            } else {
                self.message = None;
                self.stroke = Some((point, point));
            }
        }
    }
}
