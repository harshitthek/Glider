//! Read-only COM access on a dedicated thread. A slow panel query must
//! never delay a swipe, a pause, or an input timeout.
use super::{audio, Wmi};
use windows::{
    core::BSTR,
    Win32::System::{Com::*, Wmi::*},
};

pub struct Reader {
    events: Option<IEnumWbemClassObject>,
    panel: Option<Wmi>,
}

impl Reader {
    pub fn new() -> Option<Self> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()? };
        Some(Self { events: None, panel: None })
    }

    pub fn volume(&self) -> Option<(i32, bool)> {
        audio::read().ok()
    }

    pub fn brightness(&mut self) -> Option<i32> {
        if self.panel.is_none() {
            let panel = Wmi::connect().ok()?;
            // Event delivery is optional. Even drivers without notifications
            // can still supply the current value on entry, focus and resume.
            self.events = unsafe {
                panel.services.ExecNotificationQuery(
                    &BSTR::from("WQL"), &BSTR::from("SELECT * FROM WmiMonitorBrightnessEvent"),
                    WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None,
                ).ok()
            };
            self.panel = Some(panel);
        }
        self.panel.as_ref()?.read().ok().filter(|value| (0..=100).contains(value))
    }

    // None means this driver has no active subscription. A timeout checks
    // only for a mode change, without querying the device again.
    pub fn changed(&mut self) -> Option<bool> {
        let events = self.events.as_ref()?;
        let mut returned = 0;
        let mut objects = [None];
        let status = unsafe { events.Next(200, &mut objects, &mut returned) };
        if status.0 == WBEM_S_TIMEDOUT.0 && returned == 0 { return Some(false); }
        if status.is_err() || returned == 0 {
            self.events = None;
            return None;
        }
        Some(true)
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.events = None;
        self.panel = None;
        unsafe { CoUninitialize() };
    }
}
