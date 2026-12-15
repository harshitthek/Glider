use super::{Action, Runtime, Shared, Signals};
use crate::output::monitor::Reader;
use std::sync::{mpsc::{sync_channel, SyncSender}, Arc};
use std::time::Duration;

#[derive(Clone, Copy, Default)]
struct Sample {
    request: u64,
    volume: u64,
    brightness: u64,
}

#[derive(Default)]
pub(super) struct Monitor {
    wake: Option<SyncSender<()>>,
    sample: Sample,
    retry_volume: bool,
    retry_brightness: bool,
}

impl Monitor {
    pub fn written(&mut self, action: Action) {
        let version = match action {
            Action::Brightness => &mut self.sample.brightness,
            Action::Volume => &mut self.sample.volume,
            Action::Off => return,
        };
        *version = version.wrapping_add(1);
    }
}

impl Runtime {
    fn can_read_levels(&self) -> bool {
        self.view.live && self.epoch == self.signals.epoch() && !Signals::paused(self.epoch)
    }

    pub fn refresh_levels(&mut self) {
        self.levels.retry_volume = false;
        self.levels.retry_brightness = false;
        self.levels.sample.request = self.levels.sample.request.wrapping_add(1);
        self.view.reading = self.can_read_levels();
        if let Some(wake) = &self.levels.wake { let _ = wake.try_send(()); }
    }

    // The input timer also runs after cancellation, a timeout, or the
    // last write. Coalesce any suppressed samples into one fresh check.
    pub(super) fn retry_idle_levels(&mut self) {
        if (self.levels.retry_volume && !self.delivery.busy(Action::Volume))
            || (self.levels.retry_brightness && !self.delivery.busy(Action::Brightness)) {
            self.refresh_levels();
        }
    }

    fn accept_levels(&mut self, sample: Sample, volume: Option<(i32, bool)>, brightness: Option<i32>) {
        let current = self.levels.sample;
        if !self.can_read_levels() || sample.request != current.request { return; }
        self.view.reading = false;
        // A newer write supersedes this sample. If a swipe is still pending,
        // read again once it completes or is cancelled.
        if let Some((level @ 0..=100, muted)) = volume {
            if current.volume == sample.volume && self.delivery.busy(Action::Volume) {
                self.levels.retry_volume = true;
            } else if current.volume == sample.volume {
                self.view.volume = Some(level);
                self.view.muted = muted;
            }
        }
        if let Some(level @ 0..=100) = brightness {
            if current.brightness == sample.brightness && self.delivery.busy(Action::Brightness) {
                self.levels.retry_brightness = true;
            } else if current.brightness == sample.brightness {
                self.view.brightness = Some(level);
            }
        }
    }
}

pub(super) fn start(shared: &Shared) {
    let (wake, requests) = sync_channel(1);
    {
        let mut state = shared.lock().unwrap();
        state.levels.wake = Some(wake);
        state.refresh_levels();
    }
    let weak = Arc::downgrade(shared);
    std::thread::spawn(move || {
        'request: while requests.recv().is_ok() {
            let Some(shared) = weak.upgrade() else { break };
            let (sample, settings) = {
                let state = shared.lock().unwrap();
                if !state.can_read_levels() { continue; }
                (state.levels.sample, state.view.settings)
            };
            let actions = [settings.left, settings.right];
            let Some(mut reader) = Reader::new() else {
                shared.lock().unwrap().accept_levels(sample, None, None);
                continue;
            };
            let volume = if actions.contains(&Action::Volume) { reader.volume() } else { None };
            let mut brightness = None;
            if actions.contains(&Action::Brightness) {
                brightness = reader.brightness();
                if brightness.is_none() {
                    // A waking panel may not be ready for the first query.
                    std::thread::sleep(Duration::from_millis(250));
                    if shared.lock().unwrap().levels.sample.request != sample.request { continue; }
                    brightness = reader.brightness();
                }
            }
            shared.lock().unwrap().accept_levels(sample, volume, brightness);
            drop(shared);
            loop {
                match reader.changed() {
                    None => continue 'request,
                    Some(true) => {
                        let Some(shared) = weak.upgrade() else { return };
                        let stamp = {
                            let state = shared.lock().unwrap();
                            if !state.can_read_levels() || state.levels.sample.request != sample.request {
                                continue 'request;
                            }
                            state.levels.sample
                        };
                        let level = reader.brightness();
                        shared.lock().unwrap().accept_levels(stamp, None, level);
                    }
                    Some(false) => {}
                }
                // Leave the notification wait as soon as the mode, device or
                // focused window changes. The next iteration handles the request.
                let Some(shared) = weak.upgrade() else { return };
                if shared.lock().unwrap().levels.sample.request != sample.request {
                    continue 'request;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{gesture::Settings, lifecycle::Event};

    #[test]
    fn idle_levels_load_on_live_and_recover_after_a_display_change() {
        let mut state = Runtime::default();
        let (wake, requests) = sync_channel(1);
        state.levels.wake = Some(wake);
        state.configure(Settings::default(), true);
        assert!(requests.try_recv().is_ok() && state.view.reading);
        let sample = state.levels.sample;
        state.accept_levels(sample, Some((0, true)), Some(100));
        assert_eq!((state.view.volume, state.view.brightness), (Some(0), Some(100)));
        assert!(state.view.muted && !state.view.reading);
        assert!(state.indicator.is_none() && state.view.error.is_none());
        state.signals.notify(Event::Display);
        state.accept_levels(sample, None, Some(21));
        assert_eq!(state.view.brightness, Some(100));
        state.poll(std::time::Instant::now());
        assert!(requests.try_recv().is_ok());
        state.accept_levels(sample, None, Some(21));
        assert_eq!(state.view.brightness, None);
        state.accept_levels(state.levels.sample, None, Some(0));
        assert_eq!(state.view.brightness, Some(0));
    }

    #[test]
    fn a_cancelled_swipe_leaves_a_valid_idle_reading() {
        let mut state = Runtime::default();
        state.configure(Settings::default(), true);
        let now = std::time::Instant::now();
        let sample = state.levels.sample;
        state.accept_levels(sample, None, Some(42));
        assert_eq!(state.view.brightness, Some(42));
        assert!(state.delivery.push(Action::Brightness, 2, now));
        state.accept_levels(sample, None, Some(43));
        state.poll(now);
        assert_eq!(state.levels.sample.request, sample.request);
        assert_eq!(state.view.brightness, Some(42));
        state.delivery.end(true);
        state.poll(now);
        assert_ne!(state.levels.sample.request, sample.request);
        assert!(state.view.reading);
        state.accept_levels(state.levels.sample, None, Some(43));
        assert_eq!(state.view.brightness, Some(43));
    }

    #[test]
    fn a_late_write_refreshes_idle_levels_without_restoring_the_popup() {
        let now = std::time::Instant::now();
        for outcome in [
            crate::output::Outcome::Level { value: 52, observed_mute: None },
            crate::output::Outcome::Unverified,
            crate::output::Outcome::Failed,
            crate::output::Outcome::Skipped,
        ] {
            let mut state = Runtime::default();
            state.configure(Settings::default(), true);
            let sample = state.levels.sample;
            state.accept_levels(sample, None, Some(50));
            assert!(state.delivery.push(Action::Brightness, 2, now));
            let ticket = state.delivery.next(now).unwrap();
            assert_eq!(state.target(ticket, 50, false, now), Some(52));
            state.cancel(true);
            state.complete(ticket, outcome, now);
            assert!(state.indicator(now).is_none() && state.view.error.is_none());
            if outcome == crate::output::Outcome::Skipped {
                assert_eq!(sample.request, state.levels.sample.request);
                continue;
            }
            assert!(state.view.reading);
            state.accept_levels(sample, None, Some(48));
            assert_eq!(state.view.brightness, Some(50));
            state.accept_levels(state.levels.sample, None, Some(52));
            assert_eq!(state.view.brightness, Some(52));
        }
    }

    #[test]
    fn suppressed_volume_is_rechecked_once_after_the_last_write() {
        let mut state = Runtime::default();
        state.configure(Settings::default(), true);
        let now = std::time::Instant::now();
        let sample = state.levels.sample;
        assert!(state.delivery.push(Action::Volume, 2, now));
        state.accept_levels(sample, Some((21, true)), Some(70));
        assert_eq!((state.view.volume, state.view.brightness), (None, Some(70)));
        let ticket = state.delivery.next(now).unwrap();
        assert_eq!(state.target(ticket, 21, true, now), Some(23));
        state.complete(ticket, crate::output::Outcome::Level {
            value: 23, observed_mute: Some(true),
        }, now);
        state.poll(now);
        state.poll(now);
        assert_eq!(state.levels.sample.request, sample.request + 1);
        state.accept_levels(sample, Some((21, true)), None);
        assert_eq!(state.view.volume, Some(23));
        state.accept_levels(state.levels.sample, Some((25, false)), None);
        assert_eq!(state.view.volume, Some(25));
        assert!(!state.view.muted);
    }

    #[test]
    fn idle_reads_never_overwrite_preview_or_a_more_recent_swipe() {
        let mut state = Runtime::default();
        state.configure(Settings::default(), true);
        let first = state.levels.sample;
        state.levels.written(Action::Brightness);
        state.view.brightness = Some(67);
        state.accept_levels(first, Some((34, false)), Some(80));
        assert_eq!((state.view.volume, state.view.brightness), (Some(34), Some(67)));
        for invalid in [None, Some(-1), Some(101)] {
            state.accept_levels(state.levels.sample, None, invalid);
            assert_eq!(state.view.brightness, Some(67));
        }
        state.configure(Settings::default(), false);
        state.accept_levels(first, Some((91, true)), Some(99));
        assert_eq!((state.view.volume, state.view.brightness), (Some(50), Some(50)));
        assert!(!state.view.reading && !state.view.muted);
    }
}
