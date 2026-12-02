mod tone;

pub use self::tone::{ToneSequence, pause, tone, tone_with_volume};
use cpal::{
    Sample, SampleFormat,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::f32::consts::TAU;
use std::time::Duration;

struct FramedTone {
    frequency: f32,
    volume: f32,
    frames: u64,
}

pub fn beep(tones: impl Into<ToneSequence>, volume: f32) -> Result<(), Box<dyn std::error::Error>> {
    let tones = tones.into().0;

    if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
        return Err("Volume must be between 0.0 and 1.0".into());
    }

    for tone in &tones {
        if !tone.frequency.is_finite() || tone.frequency <= 0.0 {
            return Err("Invalid frequency".into());
        }

        if !tone.volume.is_finite() || !(0.0..=1.0).contains(&tone.volume) {
            return Err("Volume must be between 0.0 and 1.0".into());
        }
    }

    if tones.is_empty() {
        return Ok(());
    }

    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("No audio output device available")?;

    let supported_config = device.default_output_config()?;
    let sample_format = supported_config.sample_format();
    let config: cpal::StreamConfig = supported_config.into();

    let sample_rate = config.sample_rate.0 as f32;
    let mut total_frames = 0_u64;
    let mut sequenced_tones = Vec::with_capacity(tones.len());

    for tone in tones {
        if tone.duration.is_zero() {
            continue;
        }
        if tone.frequency >= sample_rate / 2.0 {
            return Err("Frequency must be below the Nyquist frequency".into());
        }

        let frames = (sample_rate as f64 * tone.duration.as_secs_f64()) as u64;
        total_frames = total_frames.saturating_add(frames);
        sequenced_tones.push(FramedTone {
            frequency: tone.frequency,
            volume: tone.volume * volume,
            frames,
        });
    }

    if total_frames == 0 {
        return Ok(());
    }

    let stream = match sample_format {
        SampleFormat::I16 => create_stream::<i16>(&device, config, sequenced_tones)?,
        SampleFormat::U16 => create_stream::<u16>(&device, config, sequenced_tones)?,
        SampleFormat::F32 => create_stream::<f32>(&device, config, sequenced_tones)?,
    };

    stream.play()?;

    let playback_duration = Duration::from_secs_f64(total_frames as f64 / sample_rate as f64);
    std::thread::sleep(playback_duration);

    Ok(())
}

fn create_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    tones: Vec<FramedTone>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: Sample,
{
    let sample_rate = config.sample_rate.0 as f32;
    let channels = config.channels as usize;
    let mut tone_index = 0;
    let mut remaining_frames = tones.first().map_or(0, |tone| tone.frames);
    let mut phase = 0.0_f32;

    let stream = device.build_output_stream(
        &config,
        move |output: &mut [T], _| {
            for frame in output.chunks_mut(channels) {
                while tone_index < tones.len() && remaining_frames == 0 {
                    tone_index += 1;
                    phase = 0.0;
                    remaining_frames = tones.get(tone_index).map_or(0, |tone| tone.frames);
                }

                let value = if remaining_frames > 0 {
                    remaining_frames -= 1;

                    let tone = &tones[tone_index];
                    let sample = phase.sin() * tone.volume;
                    phase = (phase + TAU * tone.frequency / sample_rate) % TAU;

                    sample
                } else {
                    0.0
                };

                let sample = T::from(&value);

                frame.fill(sample);
            }
        },
        |err| eprintln!("Audio stream error: {err}"),
    )?;

    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::beep;
    use super::tone::Tone;
    use std::time::Duration;

    #[test]
    fn rejects_non_positive_or_non_finite_frequency() {
        for frequency in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(
                beep(
                    Tone {
                        frequency,
                        volume: 0.5,
                        duration: Duration::from_millis(1),
                    },
                    1.0,
                )
                .is_err()
            );
        }
    }

    #[test]
    fn rejects_volume_outside_the_supported_range() {
        for volume in [-0.1, 1.1, f32::NAN, f32::INFINITY] {
            assert!(
                beep(
                    [Tone {
                        frequency: 440.0,
                        volume,
                        duration: Duration::from_millis(1),
                    }],
                    1.0,
                )
                .is_err()
            );
        }
    }

    #[test]
    fn rejects_master_volume_outside_the_supported_range() {
        for volume in [-0.1, 1.1, f32::NAN, f32::INFINITY] {
            assert!(
                beep(
                    Tone {
                        frequency: 440.0,
                        volume: 1.0,
                        duration: Duration::from_millis(1),
                    },
                    volume
                )
                .is_err()
            );
        }
    }

    #[test]
    fn empty_sequence_does_not_require_an_audio_device() {
        assert!(beep(Vec::<Tone>::new(), 1.0).is_ok());
    }
}
