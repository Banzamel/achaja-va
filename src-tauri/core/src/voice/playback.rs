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

    use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

    use super::super::clip::Clip;
    use super::super::devices::output_device;
    use crate::error::{AppError, Result};

    fn open(device: &str) -> Result<MixerDeviceSink> {
        let output = output_device(device).ok_or_else(|| AppError::Audio("no audio output device".into()))?;
        let mut stream = DeviceSinkBuilder::from_device(output)
            .and_then(|builder| builder.open_sink_or_fallback())
            .map_err(|e| AppError::Audio(e.to_string()))?;
        stream.log_on_drop(false);
        Ok(stream)
    }

    pub fn play_mp3(mp3: &[u8], device: &str, stop: &dyn Fn() -> bool) -> Result<()> {
        let stream = open(device)?;
        let source = Decoder::new(Cursor::new(mp3.to_vec())).map_err(|e| AppError::Audio(e.to_string()))?;
        let player = Player::connect_new(stream.mixer());
        player.append(source);
        while !player.empty() {
            if stop() {
                player.stop();
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    pub fn decode(mp3: &[u8]) -> Result<Clip> {
        let source = Decoder::new(Cursor::new(mp3.to_vec())).map_err(|e| AppError::Audio(e.to_string()))?;
        let (channels, rate) = (source.channels().get(), source.sample_rate().get());
        Ok(Clip {
            channels,
            rate,
            samples: source.collect(),
        })
    }

    pub fn play_clip(clip: &Clip, device: &str) -> Result<()> {
        let stream = open(device)?;
        let player = Player::connect_new(stream.mixer());
        let channels =
            rodio::ChannelCount::new(clip.channels).ok_or_else(|| AppError::Audio("a clip without channels".into()))?;
        let rate =
            rodio::SampleRate::new(clip.rate).ok_or_else(|| AppError::Audio("a clip without a sample rate".into()))?;
        player.append(rodio::buffer::SamplesBuffer::new(channels, rate, clip.samples.clone()));
        player.sleep_until_end();
        Ok(())
    }

    /// A quiet sine tone on the default output: macOS has no Beep like Windows.
    #[cfg(target_os = "macos")]
    pub fn tone(freq: u32, ms: u32) -> Result<()> {
        const VOLUME: f32 = 0.2;
        let stream = open("")?;
        let player = Player::connect_new(stream.mixer());
        let sine = rodio::source::SineWave::new(freq as f32)
            .take_duration(Duration::from_millis(u64::from(ms)))
            .amplify(VOLUME);
        player.append(sine);
        player.sleep_until_end();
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
