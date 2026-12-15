//! Windows HID reader. Adapted from Margin's touchpad/raw.rs (see THIRD-PARTY-NOTICES.txt).
use crate::gesture::{Frame, Touch};
use std::{collections::BTreeMap, mem::size_of};
use windows::{
    core::w,
    Win32::{
        Devices::HumanInterfaceDevice::*,
        Foundation::{HANDLE, HINSTANCE, HWND},
        UI::{Input::*, WindowsAndMessaging::*},
    },
};

const DIGITIZER: u16 = 0x0d;
const PAD: u16 = 0x05;
const COUNT: u16 = 0x54;
const CONTACT_ID: u16 = 0x51;
const TIP: u16 = 0x42;
const CONFIDENT: u16 = 0x47;

#[derive(Default)]
struct Slot {
    link: u16,
    x: Option<(i32, i32)>,
    y: Option<(i32, i32)>,
}

fn position(raw: u32, axis: Option<(i32, i32)>) -> Option<f32> {
    let (lo, hi) = axis?;
    let v = i32::try_from(raw).ok()?;
    if hi <= lo || !(lo..=hi).contains(&v) {
        return None;
    }
    Some(((i64::from(v) - i64::from(lo)) as f32) / ((i64::from(hi) - i64::from(lo)) as f32))
}

#[derive(Default)]
struct Batch {
    remaining: usize,
    frame: Frame,
}

impl Batch {
    fn begin(&mut self, count: usize) -> Option<()> {
        if count > 10 {
            return None;
        }
        // Continuations have zero contact count on hybrid touchpads.
        if count > 0 || self.remaining == 0 {
            let incomplete = self.remaining > 0;
            self.frame = Frame { blocked: incomplete, ..Frame::default() };
            self.remaining = count;
        }
        Some(())
    }

    fn finish(&mut self) -> Option<Frame> {
        (self.remaining == 0).then(|| std::mem::take(&mut self.frame))
    }
}

struct Device {
    handle: HANDLE,
    descriptor: Vec<u64>,
    slots: Vec<Slot>,
    report: u8,
    size: usize,
    batch: Batch,
}

fn contains(cap: &HIDP_VALUE_CAPS, usage: u16) -> bool {
    // Select the HID usage union arm indicated by IsRange.
    unsafe {
        if cap.IsRange.as_bool() {
            (cap.Anonymous.Range.UsageMin..=cap.Anonymous.Range.UsageMax).contains(&usage)
        } else {
            cap.Anonymous.NotRange.Usage == usage
        }
    }
}

impl Device {
    fn open(handle: HANDLE) -> Option<Self> {
        let mut bytes = 0;
        unsafe { GetRawInputDeviceInfoW(handle, RIDI_PREPARSEDDATA, None, &mut bytes) };
        if !(1..=1_048_576).contains(&bytes) {
            return None;
        }
        // Keep descriptor storage aligned and alive as long as the HID parser uses it.
        let mut descriptor = vec![0u64; (bytes as usize).div_ceil(8)];
        let dest = descriptor.as_mut_ptr().cast();
        if unsafe { GetRawInputDeviceInfoW(handle, RIDI_PREPARSEDDATA, Some(dest), &mut bytes) } == u32::MAX {
            return None;
        }
        let data = PHIDP_PREPARSED_DATA(descriptor.as_ptr() as isize);
        let mut caps = HIDP_CAPS::default();
        if unsafe { HidP_GetCaps(data, &mut caps) } != HIDP_STATUS_SUCCESS ||
            caps.UsagePage != DIGITIZER || caps.Usage != PAD {
            return None;
        }
        let mut n = caps.NumberInputValueCaps;
        let mut fields = vec![HIDP_VALUE_CAPS::default(); n as usize];
        if n == 0 || unsafe { HidP_GetValueCaps(HidP_Input, fields.as_mut_ptr(), &mut n, data) } != HIDP_STATUS_SUCCESS {
            return None;
        }
        fields.truncate(n as usize);
        let report = fields.iter().find(|c| c.UsagePage == DIGITIZER && contains(c, COUNT))?.ReportID;
        let mut slots = BTreeMap::<u16, Slot>::new();
        for cap in fields.iter().filter(|c| c.ReportID == report && c.UsagePage == 1) {
            let slot = slots.entry(cap.LinkCollection).or_default();
            slot.link = cap.LinkCollection;
            let range = Some((cap.LogicalMin, cap.LogicalMax));
            if contains(cap, 0x30) { slot.x = range; }
            if contains(cap, 0x31) { slot.y = range; }
        }
        let slots: Vec<_> = slots.into_values().filter(|s| s.x.is_some() && s.y.is_some()).collect();
        if slots.is_empty() { return None; }
        Some(Self {
            handle, descriptor, slots, report, size: caps.InputReportByteLength as usize,
            batch: Batch::default(),
        })
    }

    fn read(&mut self, report: &mut [u8]) -> Option<Option<Frame>> {
        if *report.first()? != self.report { return Some(None); }
        if report.len() != self.size { return None; }
        let data = PHIDP_PREPARSED_DATA(self.descriptor.as_ptr() as isize);
        let value = |page, link, usage, bytes: &[u8]| {
            let mut v = 0;
            let status = unsafe {
                HidP_GetUsageValue(HidP_Input, page, link, usage, &mut v, data, bytes)
            };
            (status == HIDP_STATUS_SUCCESS).then_some(v)
        };
        let batch = &mut self.batch;
        batch.begin(value(DIGITIZER, 0, COUNT, report)? as usize)?;
        let mut flags = [0u16; 32];
        let mut n = flags.len() as u32;
        let buttons = unsafe { HidP_GetUsages(HidP_Input, 9, 0, flags.as_mut_ptr(), &mut n, data, report) };
        batch.frame.blocked |= buttons == HIDP_STATUS_SUCCESS && n > 0;
        for slot in &self.slots {
            if batch.remaining == 0 { break; }
            batch.remaining -= 1;
            n = flags.len() as u32;
            let status = unsafe {
                HidP_GetUsages(HidP_Input, DIGITIZER, slot.link, flags.as_mut_ptr(), &mut n, data, report)
            };
            if status != HIDP_STATUS_SUCCESS { return None; }
            let used = flags.get(..n as usize)?;
            if !used.contains(&TIP) { continue; }
            if !used.contains(&CONFIDENT) {
                batch.frame.blocked = true;
                continue;
            }
            batch.frame.touches.push(Touch {
                id: value(DIGITIZER, slot.link, CONTACT_ID, report)?,
                x: position(value(1, slot.link, 0x30, report)?, slot.x)?,
                y: position(value(1, slot.link, 0x31, report)?, slot.y)?,
            });
        }
        Some(batch.finish())
    }
}

fn packet(
    param: isize, device: &mut Option<Device>, callback: &mut impl FnMut(Frame),
) -> Option<()> {
    // Read the header and HID byte counts separately. RAWINPUT's mouse union can be
    // larger than a valid short HID packet, so never cast the full packet to RAWINPUT.
    let mut storage = [0u64; 2048];
    let mut size = std::mem::size_of_val(&storage) as u32;
    let header_size = size_of::<RAWINPUTHEADER>();
    let got = unsafe {
        GetRawInputData(HRAWINPUT(param as *mut _), RID_INPUT, Some(storage.as_mut_ptr().cast()),
                        &mut size, header_size as u32)
    };
    if got == u32::MAX || (got as usize) < header_size + 8 || got as usize > std::mem::size_of_val(&storage) {
        return None;
    }
    // SAFETY: storage is aligned and the returned byte count includes the whole header.
    let header = unsafe { storage.as_ptr().cast::<RAWINPUTHEADER>().read() };
    if header.dwType != RIM_TYPEHID.0 { return Some(()); }
    if device.as_ref().map(|d| d.handle) != Some(header.hDevice) {
        if device.is_some() { callback(Frame { blocked: true, ..Frame::default() }); }
        *device = Device::open(header.hDevice);
    }
    let pad = device.as_mut()?;
    let bytes = unsafe { std::slice::from_raw_parts_mut(storage.as_mut_ptr().cast::<u8>(), got as usize) };
    let hid = &mut bytes[header_size..];
    let length = u32::from_ne_bytes(hid[0..4].try_into().ok()?) as usize;
    let count = u32::from_ne_bytes(hid[4..8].try_into().ok()?) as usize;
    if length == 0 || count == 0 || count > (hid.len() - 8) / length { return None; }
    for report in hid[8..].chunks_exact_mut(length).take(count) {
        if let Some(frame) = pad.read(report)? {
            callback(frame);
        }
    }
    Some(())
}

pub fn listen(mut receive: impl FnMut(Result<Frame, &'static str>)) -> windows::core::Result<()> {
    // A dedicated message-only window keeps registration independent of WebView focus.
    unsafe {
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(), w!("STATIC"), w!("Glider Input"), WINDOW_STYLE::default(),
            0, 0, 0, 0, HWND_MESSAGE, HMENU::default(), HINSTANCE::default(), None,
        )?;
        let target = RAWINPUTDEVICE {
            usUsagePage: DIGITIZER, usUsage: PAD,
            dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY, hwndTarget: hwnd,
        };
        RegisterRawInputDevices(&[target], size_of::<RAWINPUTDEVICE>() as u32)?;
        let mut device = None;
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).0 > 0 {
            match msg.message {
                WM_INPUT_DEVICE_CHANGE => {
                    device = None;
                    receive(Err("Waiting for touch"));
                }
                WM_INPUT => {
                    if packet(msg.lParam.0, &mut device, &mut |frame| receive(Ok(frame))).is_none() {
                        device = None;
                        receive(Err("Unreadable touchpad report"));
                    }
                }
                _ => {}
            }
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinates_are_relative_to_device_bounds() {
        assert_eq!(position(0, Some((0, 3217))), Some(0.0));
        assert_eq!(position(1959, Some((0, 1959))), Some(1.0));
        assert_eq!(position(105, Some((5, 205))), Some(0.5));
        assert_eq!(position(0, Some((0, 0))), None);
        assert_eq!(position(40, Some((0, 10))), None);
        assert_eq!(position(0, None), None);
    }

    #[test]
    fn delayed_and_missing_hybrid_reports() {
        let mut b = Batch::default();
        b.begin(2).unwrap();
        b.remaining -= 1;
        assert!(b.finish().is_none());
        b.begin(0).unwrap();
        b.remaining -= 1;
        assert!(!b.finish().unwrap().blocked);
        b.begin(2).unwrap();
        b.begin(1).unwrap();
        b.remaining -= 1;
        assert!(b.finish().unwrap().blocked);
        assert!(b.begin(11).is_none());
    }
}
