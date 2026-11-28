//! The microphone for the wake word: a stream that can be released and opened again. While any
//! program holds a Bluetooth headset's microphone, Windows keeps the headset in hands-free mode
//! (music and games sound thin), so pausing the listener closes the stream.
//! Audio arrives as 16 kHz mono i16 blocks of 0.25 s (what Vosk is fed).

use std::sync::mpsc::Sender;

use crate::error::Result;

pub const BLOCK: usize = 4000;
/// How often an open stream checks whether its device came back or went away.
#[cfg(windows)]
const CHECK_SECONDS: f64 = 5.0;
/// i16 full scale, to turn samples into -1..1 floats.
#[cfg(windows)]
const I16_SCALE: f32 = 32768.0;

#[cfg(windows)]
pub struct Microphone {
    device: String,
    tx: Sender<Vec<i16>>,
    stream: Option<rodio::cpal::Stream>,
    pub name: String,
    // open on the system default because the wanted one was missing
    standing_in: bool,
    checked: f64,
}

#[cfg(windows)]
impl Microphone {
    pub fn new(device: &str, tx: Sender<Vec<i16>>) -> Self {
        Self {
            device: device.to_string(),
            tx,
            stream: None,
            name: String::new(),
            standing_in: false,
            checked: 0.0,
        }
    }

    /// True (every few seconds at most) when the open stream should be reopened: the wanted
    /// microphone came back (a Bluetooth headset switched on) or the one in use went away - its
    /// stream would just go quiet. The caller closes it and opens it again.
    pub fn device_changed(&mut self) -> bool {
        let now = crate::json::now();
        if self.stream.is_none() || self.device.trim().is_empty() || now < self.checked + CHECK_SECONDS {
            return false;
        }
        self.checked = now;
        super::devices::input_exists(&self.device) == self.standing_in
    }

    pub fn is_open(&self) -> bool {
        self.stream.is_some()
    }

    pub fn open(&mut self) -> Result<()> {
        use rodio::cpal::traits::{DeviceTrait, StreamTrait};
        use rodio::cpal::SampleFormat;

        use crate::error::AppError;

        if self.stream.is_some() {
            return Ok(());
        }
        let (device, wanted) =
            super::devices::input_device(&self.device).ok_or_else(|| AppError::Audio("no microphone".into()))?;
        self.standing_in = !wanted && !self.device.trim().is_empty();
        self.name = device.name().unwrap_or_default();
        let supported = device
            .default_input_config()
            .map_err(|e| AppError::Audio(e.to_string()))?;
        let (channels, rate) = (supported.channels(), supported.sample_rate().0);
        let config = supported.config();
        let on_error = |e| eprintln!("microphone: {e}");
        let stream = match supported.sample_format() {
            SampleFormat::F32 => {
                let mut feeder = Feeder::new(self.tx.clone(), channels, rate);
                device.build_input_stream(&config, move |data: &[f32], _: &_| feeder.push(data), on_error, None)
            }
            SampleFormat::I16 => {
                let mut feeder = Feeder::new(self.tx.clone(), channels, rate);
                let to_float = |data: &[i16]| data.iter().map(|x| f32::from(*x) / I16_SCALE).collect::<Vec<_>>();
                device.build_input_stream(
                    &config,
                    move |data: &[i16], _: &_| feeder.push(&to_float(data)),
                    on_error,
                    None,
                )
            }
            other => return Err(AppError::Audio(format!("unsupported microphone format {other:?}"))),
        }
        .map_err(|e| AppError::Audio(e.to_string()))?;
        stream.play().map_err(|e| AppError::Audio(e.to_string()))?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn close(&mut self) {
        self.stream = None;
    }
}

/// Collects resampled audio into blocks for the recognizer thread.
#[cfg(windows)]
struct Feeder {
    tx: Sender<Vec<i16>>,
    channels: u16,
    rate: u32,
    resampler: super::clip::Resampler,
    pending: Vec<i16>,
}

#[cfg(windows)]
impl Feeder {
    fn new(tx: Sender<Vec<i16>>, channels: u16, rate: u32) -> Self {
        Self {
            tx,
            channels,
            rate,
            resampler: Default::default(),
            pending: Vec::with_capacity(BLOCK * 2),
        }
    }

    fn push(&mut self, data: &[f32]) {
        self.pending
            .extend(self.resampler.process(data, self.channels, self.rate));
        while self.pending.len() >= BLOCK {
            let block: Vec<i16> = self.pending.drain(..BLOCK).collect();
            let _ = self.tx.send(block);
        }
    }
}

/// Elsewhere there is no microphone (the core's tests run on Linux).
#[cfg(not(windows))]
pub struct Microphone {
    pub name: String,
}

#[cfg(not(windows))]
impl Microphone {
    pub fn new(_device: &str, _tx: Sender<Vec<i16>>) -> Self {
        Self { name: String::new() }
    }
    pub fn is_open(&self) -> bool {
        false
    }
    pub fn open(&mut self) -> Result<()> {
        Err(crate::error::AppError::Audio("the microphone needs Windows".into()))
    }
    pub fn close(&mut self) {}
    pub fn device_changed(&mut self) -> bool {
        false
    }
}
