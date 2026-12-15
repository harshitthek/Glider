mod delivery;

use delivery::{Delivery, Ticket, WRITE_INTERVAL};
use crate::gesture::{Action, Cancel, Edge, Frame, Gesture, Settings, Touch};
use serde::Serialize;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Serialize)]
pub struct Snapshot {
    pub settings: Settings,
    pub live: bool,
    pub status: &'static str,
    pub touches: Vec<Touch>,
    pub edge: Option<Edge>,
    pub volume: Option<i32>,
    pub brightness: Option<i32>,
    pub error: Option<&'static str>,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            settings: Settings::default(), live: false, status: "Waiting for touch",
            touches: vec![], edge: None, volume: Some(50), brightness: Some(50), error: None,
        }
    }
}

impl Snapshot {
    fn level(&mut self, action: Action) -> &mut Option<i32> {
        match action {
            Action::Brightness => &mut self.brightness,
            Action::Volume => &mut self.volume,
            Action::Off => unreachable!("disabled actions produce no adjustments"),
        }
    }
}

#[derive(Default)]
pub struct Runtime {
    pub view: Snapshot,
    gesture: Gesture,
    delivery: Delivery,
}

pub type Shared = Arc<Mutex<Runtime>>;

impl Runtime {
    pub fn configure(&mut self, settings: Settings, live: bool) {
        self.delivery.reset();
        if self.gesture.edge().is_some() || !self.view.touches.is_empty() {
            self.gesture = Gesture::Ignored(Cancel::Reset);
        }
        if live != self.view.live {
            self.view.volume = (!live).then_some(50);
            self.view.brightness = (!live).then_some(50);
        }
        self.view.edge = None;
        self.view.error = None;
        self.view.settings = settings;
        self.view.live = live;
    }

    fn receive(&mut self, input: Result<Frame, &'static str>, now: Instant) -> bool {
        let frame = match input {
            Ok(frame) => frame,
            Err(message) => {
                self.delivery.reset();
                self.gesture = Gesture::Ignored(Cancel::Reset);
                self.view.status = message;
                self.view.touches.clear();
                self.view.edge = None;
                return false;
            }
        };
        self.view.status = "Touchpad connected";
        let change = self.gesture.advance(&frame, self.view.settings);
        self.view.touches = frame.touches;
        self.view.edge = self.gesture.edge();
        match self.gesture {
            Gesture::Idle => self.delivery.end(false),
            Gesture::Ignored(reason) => {
                self.delivery.end(true);
                if reason == Cancel::InvalidPosition {
                    self.view.touches.clear();
                }
            }
            Gesture::Tracking { .. } => {}
        }
        let Some((action, delta)) = change else { return false };
        if !self.view.live {
            let level = self.view.level(action);
            *level = Some((level.unwrap_or(50) + delta).clamp(0, 100));
            return false;
        }
        if !self.delivery.push(action, delta, now) {
            self.gesture = Gesture::Ignored(Cancel::Reset);
            self.view.edge = None;
            self.view.error = Some("System controls are busy. Lift your finger and retry.");
            return false;
        }
        true
    }

    fn finish(&mut self, ticket: Ticket, level: Option<i32>) {
        if !self.delivery.finish(ticket, level.is_some()) {
            return;
        }
        *self.view.level(ticket.action) = level;
        self.view.error = match (level, ticket.action) {
            (None, Action::Brightness) => Some("Could not set brightness on the built-in display."),
            (None, _) => Some("Could not adjust the default audio output."),
            _ => None,
        };
    }
}

pub fn start(shared: Shared) {
    // The queue holds one target per swipe. A single outstanding wake-up is enough.
    let (wake, ready) = mpsc::sync_channel::<()>(1);
    let control = shared.clone();
    std::thread::spawn(move || {
        let mut outputs = crate::output::Outputs::new();
        while ready.recv().is_ok() {
            loop {
                let next = control.lock().unwrap().delivery.next(Instant::now());
                let Some(ticket) = next else { break };
                let level = outputs.as_mut().and_then(|output| {
                    output.adjust(ticket.action, |start| {
                        control.lock().unwrap().delivery.target(ticket, start, Instant::now())
                    })
                });
                control.lock().unwrap().finish(ticket, level);
                std::thread::sleep(WRITE_INTERVAL);
            }
        }
    });
    std::thread::spawn(move || {
        let _ = crate::input::listen(|frame| {
            if shared.lock().unwrap().receive(frame, Instant::now()) {
                let _ = wake.try_send(());
            }
        });
        shared.lock().unwrap().receive(Err("Touchpad input unavailable"), Instant::now());
    });
}

#[cfg(test)]
mod tests;
