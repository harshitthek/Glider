//! Panel WMI calls adapted from Margin's brightness.rs. See THIRD-PARTY-NOTICES.txt.
use crate::gesture::Action;
use windows::{
    core::{w, BSTR, VARIANT},
    Win32::{
        Media::Audio::{eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator},
        System::{
            Com::*,
            Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE},
            Wmi::*,
        },
    },
};

pub struct Outputs {
    panel: Option<Wmi>,
}

impl Outputs {
    // Construct and use COM objects only on the action worker.
    pub fn new() -> Option<Self> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()? };
        Some(Self { panel: None })
    }

    pub fn adjust(&mut self, action: Action, target: impl FnOnce(i32) -> Option<i32>) -> Option<i32> {
        match action {
            Action::Volume => unsafe {
                let devices: IMMDeviceEnumerator = CoCreateInstance(
                    &MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER,
                ).ok()?;
                let endpoint: IAudioEndpointVolume = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)
                    .ok()?.Activate(CLSCTX_ALL, None).ok()?;
                let current = endpoint.GetMasterVolumeLevelScalar().ok()?;
                let now = (current * 100.0).round() as i32;
                let next = target(now)?;
                if next != now {
                    endpoint.SetMasterVolumeLevelScalar(next as f32 / 100.0, std::ptr::null()).ok()?;
                }
                Some(next)
            },
            Action::Brightness => {
                if self.panel.is_none() {
                    self.panel = Wmi::connect().ok();
                }
                let panel = self.panel.as_ref()?;
                let result = panel.read().ok().filter(|n| (0..=100).contains(n)).and_then(|now| {
                    let next = target(now)?;
                    if next != now {
                        panel.write(next).ok()?;
                    }
                    Some(next)
                });
                if result.is_none() { self.panel = None; }
                result
            }
            Action::Off => None,
        }
    }
}

impl Drop for Outputs {
    fn drop(&mut self) {
        self.panel = None;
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

    fn write(&self, value: i32) -> windows::core::Result<()> {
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
            params.Put(w!("Brightness"), 0, &VARIANT::from(value.clamp(0, 100)), 0)?;
            let mut output: Option<IWbemClassObject> = None;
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
        Ok(())
    }
}
