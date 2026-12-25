use crate::gesture::Action;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MAX_AGE: Duration = Duration::from_millis(500);
const MAX_SWIPES: usize = 32;
pub(super) const WRITE_INTERVAL: Duration = Duration::from_millis(16);

// Until the worker reads the starting level, represent the target as
// clamp(start + delta, low, high). Moving both bounds preserves reversals
// even if a whole swipe arrives during one slow device read.
#[derive(Debug)]
struct Target {
    delta: i32,
    low: i32,
    high: i32,
}

impl Target {
    fn advance(&mut self, delta: i32) {
        self.delta += delta;
        self.low = (self.low + delta).clamp(0, 100);
        self.high = (self.high + delta).clamp(0, 100);
    }

    fn resolve(&mut self, start: i32) -> i32 {
        let level = (start + self.delta).clamp(self.low, self.high);
        self.low = level;
        self.high = level;
        self.delta = 0;
        level
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ticket {
    id: u64,
    pub action: Action,
}

struct Swipe {
    ticket: Ticket,
    target: Target,
    updated: Instant,
    dirty: bool,
    writing: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Delivery {
    queue: VecDeque<Swipe>,
    active: Option<Ticket>,
    serial: u64,
}

impl Delivery {
    pub fn busy(&self, action: Action) -> bool {
        self.queue.iter().any(|job| job.ticket.action == action && (job.dirty || job.writing.is_some()))
    }

    pub fn reset(&mut self) {
        self.active = None;
        self.queue.clear();
    }

    pub fn end(&mut self, cancel: bool) {
        if self.active.take().is_some() {
            let last = self.queue.back().unwrap();
            if cancel || (!last.dirty && last.writing.is_none()) {
                self.queue.pop_back();
            }
        }
    }

    pub fn push(&mut self, action: Action, delta: i32, now: Instant) -> bool {
        if self.active.is_none() {
            if self.queue.len() == MAX_SWIPES {
                return false;
            }
            self.serial += 1;
            let ticket = Ticket { id: self.serial, action };
            self.active = Some(ticket);
            self.queue.push_back(Swipe {
                ticket,
                target: Target { delta: 0, low: 0, high: 100 },
                updated: now,
                dirty: false,
                writing: None,
            });
        }
        let last = self.queue.back_mut().unwrap();
        debug_assert_eq!(last.ticket.action, action);
        if last.dirty && now.duration_since(last.updated) >= MAX_AGE {
            self.end(true);
            return false;
        }
        last.target.advance(delta);
        last.updated = now;
        last.dirty = true;
        true
    }

    fn remove_front(&mut self) {
        if self.queue.pop_front().map(|job| job.ticket) == self.active {
            self.active = None;
        }
    }

    pub fn next(&mut self, now: Instant) -> Option<Ticket> {
        while let Some(job) = self.queue.front() {
            if !job.dirty || job.writing.is_some() {
                return None;
            }
            if now.duration_since(job.updated) < MAX_AGE {
                return Some(job.ticket);
            }
            self.remove_front();
        }
        None
    }

    // Resolve *after* the device read. A cancel or a pause during that read
    // invalidates the ticket. A normal lift still allows the final write.
    pub fn target(&mut self, ticket: Ticket, start: i32, now: Instant) -> Option<i32> {
        if self.next(now)? != ticket {
            return None;
        }
        let job = self.queue.front_mut()?;
        job.dirty = false;
        // Pending deltas can change updated while this operation waits on WMI.
        job.writing = Some(job.updated);
        Some(job.target.resolve(start))
    }

    pub fn can_write(&self, ticket: Ticket, now: Instant) -> bool {
        self.queue.front().is_some_and(|job| {
            job.ticket == ticket && job.writing.is_some_and(|t| now.duration_since(t) < MAX_AGE)
        })
    }

    pub fn finish(&mut self, ticket: Ticket, success: bool) -> bool {
        let Some(job) = self.queue.front_mut() else { return false };
        if job.ticket != ticket {
            return false;
        }
        job.writing = None;
        if !success || (!job.dirty && self.active != Some(ticket)) {
            self.remove_front();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_queue_rejects_only_the_extra_swipe_then_recovers_in_order() {
        let mut queue = Delivery::default();
        let now = Instant::now();
        for delta in 1..=MAX_SWIPES as i32 {
            assert!(queue.push(Action::Volume, delta, now));
            queue.end(false);
        }
        assert!(!queue.push(Action::Brightness, 5, now));
        assert!(!queue.busy(Action::Brightness));
        for delta in 1..=MAX_SWIPES as i32 {
            let ticket = queue.next(now).unwrap();
            assert_eq!(ticket.action, Action::Volume);
            assert_eq!(queue.target(ticket, 0, now), Some(delta));
            assert!(queue.finish(ticket, true));
        }
        assert!(queue.next(now).is_none());
        assert!(queue.push(Action::Brightness, -4, now));
        let ticket = queue.next(now).unwrap();
        assert_eq!(queue.target(ticket, 10, now), Some(6));
    }

    #[test]
    fn a_burst_while_the_worker_is_blocked_preserves_every_reversal() {
        let now = Instant::now();
        for start in [0, 50, 100] {
            let mut queue = Delivery::default();
            let mut expected = start;
            for delta in [2, 8, -4, -20, 6].into_iter().cycle().take(4096) {
                assert!(queue.push(Action::Volume, delta, now));
                expected = (expected + delta).clamp(0, 100);
            }
            queue.end(false);
            let ticket = queue.next(now).unwrap();
            assert_eq!(queue.target(ticket, start, now), Some(expected));
            assert!(queue.finish(ticket, true));
            assert!(queue.next(now).is_none());
        }
    }
}
