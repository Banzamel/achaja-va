//! Playing speech on a local device: MP3 answers (stoppable), the trimmed wake reply clip and
//! the listener's short signals.

#[cfg(not(audio))]
use super::clip::Clip;
#[cfg(not(audio))]
use crate::error::{AppError, Result};

#[cfg(audio)]
mod imp {
    use std::io::Cursor;
    use std::time::Duration;

    use rodio::{Decoder, OutputStream, OutputStreamBuilder, Sink, Source};

    use super::super::clip::Clip;
    use super::super::devices::output_device;
    use crate::error::{AppError, Result};

    fn open(device: &str) -> Result<OutputStream> {
        let output = output_device(device).ok_or_else(|| AppError::Audio("no audio output device".into()))?;
        let mut stream = OutputStreamBuilder::from_device(output)
            .and_then(|builder| builder.open_stream_or_fallback())
            .map_err(|e| AppError::Audio(e.to_string()))?;
        stream.log_on_drop(false);
        Ok(stream)
    }

    pub fn play_mp3(mp3: &[u8], device: &str, stop: &dyn Fn() -> bool) -> Result<()> {
        let stream = open(device)?;
        let source = Decoder::new(Cursor::new(mp3.to_vec())).map_err(|e| AppError::Audio(e.to_string()))?;
        let sink = Sink::connect_new(stream.mixer());
        sink.append(source);
        while !sink.empty() {
            if stop() {
                sink.stop();
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    pub fn decode(mp3: &[u8]) -> Result<Clip> {
        let source = Decoder::new(Cursor::new(mp3.to_vec())).map_err(|e| AppError::Audio(e.to_string()))?;
        let (channels, rate) = (source.channels(), source.sample_rate());
        Ok(Clip {
            channels,
            rate,
            samples: source.collect(),
        })
    }

    pub fn play_clip(clip: &Clip, device: &str) -> Result<()> {
        let stream = open(device)?;
        let sink = Sink::connect_new(stream.mixer());
        sink.append(rodio::buffer::SamplesBuffer::new(
            clip.channels,
            clip.rate,
            clip.samples.clone(),
        ));
        sink.sleep_until_end();
        Ok(())
    }

    /// A quiet sine tone on the default output: macOS has no Beep like Windows.
    #[cfg(target_os = "macos")]
    pub fn tone(freq: u32, ms: u32) -> Result<()> {
        const VOLUME: f32 = 0.2;
        let stream = open("")?;
        let sink = Sink::connect_new(stream.mixer());
        let sine = rodio::source::SineWave::new(freq as f32)
            .take_duration(Duration::from_millis(u64::from(ms)))
            .amplify(VOLUME);
        sink.append(sine);
        sink.sleep_until_end();
        Ok(())
    }
}

#[cfg(audio)]
pub use imp::{decode, play_clip, play_mp3};

#[cfg(not(audio))]
pub fn play_mp3(_mp3: &[u8], _device: &str, _stop: &dyn Fn() -> bool) -> Result<()> {
    Err(AppError::Audio("no audio playback on this system".into()))
}

#[cfg(not(audio))]
pub fn decode(_mp3: &[u8]) -> Result<Clip> {
    Err(AppError::Audio("no audio decoding on this system".into()))
}

#[cfg(not(audio))]
pub fn play_clip(_clip: &Clip, _device: &str) -> Result<()> {
    Err(AppError::Audio("no audio playback on this system".into()))
}

/// The listener's signals: Windows' Beep, a sine tone on macOS, silent elsewhere.
pub fn beep(freq: u32, ms: u32) {
    #[cfg(windows)]
    // SAFETY: a plain synchronous Win32 call.
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::Beep(freq, ms);
    }
    #[cfg(target_os = "macos")]
    let _ = imp::tone(freq, ms);
    #[cfg(not(audio))]
    let _ = (freq, ms);
}
