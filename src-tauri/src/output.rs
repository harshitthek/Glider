//! Panel WMI calls adapted from Margin's brightness.rs. See THIRD-PARTY-NOTICES.txt.
mod audio;
mod monitor;
pub mod probe;

use crate::{gesture::Action, lifecycle::Signals};
use std::sync::Arc;
use windows::{
    core::{w, BSTR, VARIANT},
    Win32::{
        System::{
            Com::*,
            Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE},
            Wmi::*,
        },
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Level { value: i32, observed_mute: Option<bool> },
    Unverified,
    Skipped,
    Failed,
}

pub struct Outputs {
    panel: Option<Wmi>,
    audio: Option<audio::Audio>,
    refresh_audio: bool,
    signals: Arc<Signals>,
    epoch: u64,
}

impl Outputs {
    // Construct and use COM objects only on the action worker.
    pub fn new(signals: Arc<Signals>) -> Option<Self> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()? };
        let audio = audio::Audio::connect(signals.clone()).ok();
        Some(Self { panel: None, audio, refresh_audio: false, epoch: signals.epoch(), signals })
    }

    pub fn adjust(
        &mut self, action: Action, target: impl FnOnce(i32, bool) -> Option<i32>,
        allowed: impl FnOnce() -> bool,
    ) -> Outcome {
        let epoch = self.signals.epoch();
        if epoch != self.epoch {
            self.panel = None;
            self.refresh_audio = true;
            self.epoch = epoch;
        }
        let outcome = match action {
            Action::Volume => {
                if self.refresh_audio || self.audio.is_none() {
                    // Keep the old subscription alive until its replacement is
                    // listening, including while retrying a failed readback.
                    let Ok(replacement) = audio::Audio::connect(self.signals.clone()) else {
                        return Outcome::Failed;
                    };
                    self.audio = Some(replacement);
                    self.refresh_audio = false;
                }
                self.audio.as_ref().and_then(|audio| audio.adjust(target, allowed).ok())
            }
            Action::Brightness => {
                if self.panel.is_none() {
                    self.panel = Wmi::connect().ok();
                }
                self.panel.as_ref().and_then(|panel| panel.adjust(target, allowed).ok())
            }
            Action::Off => None,
        }.unwrap_or(Outcome::Failed);
        if matches!(outcome, Outcome::Failed | Outcome::Unverified) {
            match action {
                Action::Volume => self.refresh_audio = true,
                Action::Brightness => self.panel = None,
                Action::Off => {}
            }
        }
        outcome
    }
}

impl Drop for Outputs {
    fn drop(&mut self) {
        self.panel = None;
        self.audio = None;
        unsafe { CoUninitialize() };
    }
}

struct Wmi {
    services: IWbemServices,
}

impl Wmi {
    fn connect() -> windows::core::Result<Wmi> {
        unsafe {
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let services = locator.ConnectServer(
                &BSTR::from("ROOT\\WMI"),
                &BSTR::new(),
                &BSTR::new(),
                &BSTR::new(),
                0,
                &BSTR::new(),
                None,
            )?;
            CoSetProxyBlanket(
                &services,
                RPC_C_AUTHN_WINNT,
                RPC_C_AUTHZ_NONE,
                None,
                RPC_C_AUTHN_LEVEL_CALL,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                None,
                EOAC_NONE,
            )?;
            Ok(Wmi { services })
        }
    }

    fn first(&self, query: &str) -> windows::core::Result<Option<IWbemClassObject>> {
        unsafe {
            let enumerator = self.services.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from(query),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )?;
            let mut objects: [Option<IWbemClassObject>; 1] = [None];
            let mut returned = 0u32;
            enumerator.Next(2000, &mut objects, &mut returned).ok()?;
            Ok(if returned == 0 { None } else { objects[0].take() })
        }
    }

    /// Current brightness of the active built-in panel in percent, or -1 when there is none.
    fn read(&self) -> windows::core::Result<i32> {
        let Some(obj) = self.first("SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=TRUE")? else {
            return Ok(-1);
        };
        unsafe {
            let mut value = VARIANT::default();
            obj.Get(w!("CurrentBrightness"), 0, &mut value, None, None)?;
            Ok(i32::try_from(&value).unwrap_or(-1))
        }
    }

    fn adjust(
        &self, target: impl FnOnce(i32, bool) -> Option<i32>, allowed: impl FnOnce() -> bool,
    ) -> windows::core::Result<Outcome> {
        let current = self.read()?;
        if !(0..=100).contains(&current) { return Ok(Outcome::Failed); }
        let Some(next) = target(current, false) else { return Ok(Outcome::Skipped) };
        if next == current { return Ok(Outcome::Level { value: current, observed_mute: None }); }
        if !self.write(next, allowed)? { return Ok(Outcome::Skipped); }
        Ok(match self.read() {
            Ok(value @ 0..=100) => Outcome::Level { value, observed_mute: None },
            _ => Outcome::Unverified,
        })
    }

    fn write(&self, value: i32, allowed: impl FnOnce() -> bool) -> windows::core::Result<bool> {
        let Some(instance) = self.first("SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE")? else {
            return Err(windows::core::Error::empty());
        };
        unsafe {
            let mut path = VARIANT::default();
            instance.Get(w!("__PATH"), 0, &mut path, None, None)?;
            let path = BSTR::try_from(&path)?;

            let mut class: Option<IWbemClassObject> = None;
            self.services.GetObject(
                &BSTR::from("WmiMonitorBrightnessMethods"),
                WBEM_FLAG_RETURN_WBEM_COMPLETE,
                None,
                Some(&mut class),
                None,
            )?;
            let class = class.ok_or_else(windows::core::Error::empty)?;
            let mut signature: Option<IWbemClassObject> = None;
            class.GetMethod(w!("WmiSetBrightness"), 0, &mut signature, std::ptr::null_mut())?;
            let params = signature.ok_or_else(windows::core::Error::empty)?.SpawnInstance(0)?;
            params.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0)?;
            params.Put(w!("Brightness"), 0, &VARIANT::from(value.clamp(0, 100) as u8), 0)?;
            let mut output: Option<IWbemClassObject> = None;
            // Preparing the WMI call can block. Revalidate after all lookups.
            if !allowed() { return Ok(false); }
            self.services.ExecMethod(
                &path,
                &BSTR::from("WmiSetBrightness"),
                WBEM_GENERIC_FLAG_TYPE(0),
                None,
                &params,
                Some(&mut output),
                None,
            )?;
            let mut code = VARIANT::default();
            output.ok_or_else(windows::core::Error::empty)?.Get(
                w!("ReturnValue"), 0, &mut code, None, None,
            )?;
            if i32::try_from(&code)? != 0 { return Err(windows::core::Error::empty()); }
        }
        Ok(true)
    }
}
