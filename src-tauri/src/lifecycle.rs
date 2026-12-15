use std::sync::atomic::{AtomicU64, Ordering};
use windows::Win32::System::SystemInformation::GetTickCount64;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Suspend,
    Resume,
    Lock,
    Unlock,
    Disconnect,
    Connect,
    Display,
    Audio,
    Device,
}

// One atomic snapshot lets a COM callback invalidate a slow output without
// waiting on either the input or output thread. Independent flags handle a
// lock followed by sleep, then a resume while the session is still locked.
#[derive(Default)]
pub struct Signals {
    epoch: AtomicU64,
    cutoff: AtomicU64,
}

impl Signals {
    pub fn notify(&self, event: Event) {
        self.cutoff.fetch_max(unsafe { GetTickCount64() }, Ordering::Release);
        let _ = self.epoch.fetch_update(Ordering::AcqRel, Ordering::Acquire, |old| {
            let next = old.wrapping_add(8);
            Some(match event {
                Event::Suspend => next | 1,
                Event::Resume => next & !1,
                Event::Lock => next | 2,
                Event::Unlock => next & !2,
                Event::Disconnect => next | 4,
                Event::Connect => next & !4,
                Event::Display | Event::Audio | Event::Device => next,
            })
        });
    }

    pub fn epoch(&self) -> u64 {
        self.epoch.load(Ordering::Acquire)
    }

    // MSG.time has only the low 32 bits of system uptime. Compare ages so
    // a queued lift from before a transition cannot rearm the next swipe.
    pub fn fresh(&self, time: u32) -> bool {
        let cutoff = self.cutoff.load(Ordering::Acquire);
        Self::after(time, cutoff, unsafe { GetTickCount64() })
    }

    fn after(time: u32, cutoff: u64, now: u64) -> bool {
        cutoff == 0 || u64::from((now as u32).wrapping_sub(time)) < now.saturating_sub(cutoff)
    }

    pub fn paused(epoch: u64) -> bool {
        epoch & 7 != 0
    }
}

#[test]
fn queued_input_must_postdate_the_last_event_even_across_tick_wrap() {
    let wrap = u64::from(u32::MAX) + 1;
    assert!(Signals::after(0, 0, 10));
    assert!(!Signals::after(99, 100, 150));
    assert!(!Signals::after(100, 100, 150));
    assert!(Signals::after(101, 100, 150));
    assert!(!Signals::after(u32::MAX, wrap + 1, wrap + 5));
    assert!(Signals::after(1, wrap - 1, wrap + 5));
}
