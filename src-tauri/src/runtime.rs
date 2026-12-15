use crate::gesture::{Action, Edge, Frame, Gesture, Settings, Touch};
use serde::Serialize;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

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
    generation: u64,
}

pub type Shared = Arc<Mutex<Runtime>>;

struct Change {
    generation: u64,
    action: Action,
    delta: i32,
    time: Instant,
}

impl Runtime {
    pub fn configure(&mut self, settings: Settings, live: bool) {
        self.generation += 1;
        if self.gesture.edge().is_some() || !self.view.touches.is_empty() {
            self.gesture = Gesture::Ignored;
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

    fn receive(&mut self, input: Result<Frame, &'static str>) -> Option<Change> {
        let frame = match input {
            Ok(frame) => frame,
            Err(message) => {
                self.generation += 1;
                self.gesture = Gesture::Ignored;
                self.view.status = message;
                self.view.touches.clear();
                self.view.edge = None;
                return None;
            }
        };
        self.view.status = "Touchpad connected";
        let change = self.gesture.advance(&frame, self.view.settings);
        self.view.touches = frame.touches;
        self.view.edge = self.gesture.edge();
        let (action, delta) = change?;
        if self.view.live {
            Some(Change { generation: self.generation, action, delta, time: Instant::now() })
        } else {
            let level = self.view.level(action);
            *level = Some((level.unwrap_or(50) + delta).clamp(0, 100));
            None
        }
    }

    fn allows(&self, change: &Change) -> bool {
        self.view.live && change.generation == self.generation &&
            change.time.elapsed() < Duration::from_millis(500)
    }
}

pub fn start(shared: Shared) {
    let (send, recv) = mpsc::sync_channel::<Change>(32);
    let control = shared.clone();
    std::thread::spawn(move || {
        let mut outputs = crate::output::Outputs::new();
        let mut pending = None;
        while let Some(mut job) = pending.take().or_else(|| recv.recv().ok()) {
            while let Ok(next) = recv.try_recv() {
                if next.action != job.action || next.generation != job.generation {
                    pending = Some(next);
                    break;
                }
                job.delta = (job.delta + next.delta).clamp(-16, 16);
                job.time = next.time;
            }
            let allowed = || control.lock().unwrap().allows(&job);
            if !allowed() || job.delta == 0 { continue; }
            let level = outputs.as_mut().and_then(|o| o.adjust(job.action, job.delta, allowed));
            let mut state = control.lock().unwrap();
            if state.generation != job.generation { continue; }
            *state.view.level(job.action) = level;
            state.view.error = match (level, job.action) {
                (None, Action::Brightness) => Some("Could not set brightness on the built-in display."),
                (None, _) => Some("Could not adjust the default audio output."),
                _ => None,
            };
        }
    });
    std::thread::spawn(move || {
        let _ = crate::input::listen(|frame| {
            let change = shared.lock().unwrap().receive(frame);
            if let Some(change) = change {
                if send.try_send(change).is_err() {
                    shared.lock().unwrap().view.error = Some("System controls are busy. Lift your finger and retry.");
                }
            }
        });
        shared.lock().unwrap().receive(Err("Touchpad input unavailable"));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(y: f32) -> Result<Frame, &'static str> {
        Ok(Frame { touches: vec![Touch { id: 3, x: 0.02, y }], blocked: false })
    }

    #[test]
    fn preview_never_issues_system_commands() {
        let mut state = Runtime::default();
        assert!(state.receive(touch(0.8)).is_none());
        assert!(state.receive(touch(0.7)).is_none());
        assert_eq!(state.view.volume, Some(56));
        assert_eq!(state.view.brightness, Some(50));
        state.configure(Settings::default(), true);
        assert!(state.receive(touch(0.5)).is_none());
        state.receive(Ok(Frame::default()));
        state.receive(touch(0.8));
        let job = state.receive(touch(0.7)).unwrap();
        assert!(state.allows(&job));
        state.configure(Settings::default(), false);
        state.configure(Settings::default(), true);
        assert!(!state.allows(&job));
        assert!(state.receive(Err("disconnected")).is_none());
        assert!(state.receive(touch(0.3)).is_none());
    }
}
