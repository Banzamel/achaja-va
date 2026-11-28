//! Audio devices by the names Windows shows (WASAPI through cpal). config.json stores a part of
//! the name ("JBL"); an empty value means the system default.

#[cfg(windows)]
use rodio::cpal::traits::{DeviceTrait, HostTrait};

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DeviceNames {
    pub input: Vec<String>,
    pub output: Vec<String>,
}

#[cfg(windows)]
pub fn list() -> DeviceNames {
    let host = rodio::cpal::default_host();
    let names = |devices: Option<Vec<rodio::cpal::Device>>| {
        let mut names: Vec<String> = devices
            .unwrap_or_default()
            .iter()
            .filter_map(|device| device.name().ok())
            .collect();
        names.sort();
        names.dedup();
        names
    };
    DeviceNames {
        input: names(host.input_devices().ok().map(Iterator::collect)),
        output: names(host.output_devices().ok().map(Iterator::collect)),
    }
}

#[cfg(not(windows))]
pub fn list() -> DeviceNames {
    DeviceNames::default()
}

/// The first device whose name contains `wanted` (case-insensitive); None = system default.
#[cfg(windows)]
fn pick(devices: impl Iterator<Item = rodio::cpal::Device>, wanted: &str) -> Option<rodio::cpal::Device> {
    let wanted = wanted.trim().to_lowercase();
    if wanted.is_empty() {
        return None;
    }
    devices.into_iter().find(|device| {
        device
            .name()
            .map(|name| name.to_lowercase().contains(&wanted))
            .unwrap_or(false)
    })
}

/// The wanted microphone and whether it is that one (false = the system default stood in for it).
#[cfg(windows)]
pub fn input_device(wanted: &str) -> Option<(rodio::cpal::Device, bool)> {
    let host = rodio::cpal::default_host();
    match pick(host.input_devices().ok()?, wanted) {
        Some(device) => Some((device, true)),
        None => host.default_input_device().map(|device| (device, false)),
    }
}

#[cfg(windows)]
pub fn output_device(wanted: &str) -> Option<rodio::cpal::Device> {
    let host = rodio::cpal::default_host();
    pick(host.output_devices().ok()?, wanted).or_else(|| host.default_output_device())
}

/// True when a device with that part of the name exists (to report a missing microphone).
#[cfg(windows)]
pub fn input_exists(wanted: &str) -> bool {
    let host = rodio::cpal::default_host();
    host.input_devices()
        .ok()
        .and_then(|devices| pick(devices, wanted))
        .is_some()
}

#[cfg(not(windows))]
pub fn input_exists(_wanted: &str) -> bool {
    false
}
