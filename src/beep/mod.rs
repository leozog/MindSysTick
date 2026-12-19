mod tone;

pub use self::tone::{Tone, pause, tone, tone_with_volume};
use cpal::{
    FromSample, I24, SampleFormat, SizedSample, U24,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::f32::consts::TAU;
use std::time::Duration;

struct FramedTone {
    frequency: f32,
    volume: f32,
    start_frame: u64,
    frames: u64,
}

pub fn beep(
    tones: &[Tone],
    volume: f32,
    fade_time: Duration,
) -> Result<(), Box<dyn std::error::Error>> {
    if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
        return Err("Volume must be between 0.0 and 1.0".into());
    }

    for tone in tones {
        if !tone.frequency.is_finite() || tone.frequency <= 0.0 {
            return Err("Invalid frequency".into());
        }

        if !tone.volume.is_finite() || !(0.0..=1.0).contains(&tone.volume) {
            return Err("Volume must be between 0.0 and 1.0".into());
        }
    }

    if tones.is_empty() || volume == 0.0 {
        return Ok(());
    }

    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("No audio output device available")?;

    let supported_config = device.default_output_config()?;
    let sample_format = supported_config.sample_format();
    let config: cpal::StreamConfig = supported_config.into();

    let sample_rate = config.sample_rate as f32;
    let mut total_frames = 0_u64;
    let mut start_frame = 0_u64;
    let mut sequenced_tones = Vec::with_capacity(tones.len());
    let fade_frames = (sample_rate as f64 * fade_time.as_secs_f64()).ceil() as u64;

    for tone in tones {
        if tone.duration.is_zero() {
            continue;
        }
        if tone.frequency >= sample_rate / 2.0 {
            return Err("Frequency must be below the Nyquist frequency".into());
        }

        let frames = (sample_rate as f64 * tone.duration.as_secs_f64()) as u64;
        total_frames = total_frames.saturating_add(frames);
        let tone_volume = tone.volume * volume;
        if tone_volume > 0.0 {
            sequenced_tones.push(FramedTone {
                frequency: tone.frequency,
                volume: tone_volume,
                start_frame,
                frames,
            });
        }
        start_frame = start_frame.saturating_add(frames);
    }

    if total_frames == 0 {
        return Ok(());
    }

    let (stream, completion_receiver) = match sample_format {
        SampleFormat::I8 => create_stream::<i8>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::I16 => create_stream::<i16>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::I24 => create_stream::<I24>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::I32 => create_stream::<i32>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::I64 => create_stream::<i64>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::U8 => create_stream::<u8>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::U16 => create_stream::<u16>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::U24 => create_stream::<U24>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::U32 => create_stream::<u32>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::U64 => create_stream::<u64>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::F32 => create_stream::<f32>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::F64 => create_stream::<f64>(&device, config, sequenced_tones, fade_frames)?,
        SampleFormat::DsdU8 | SampleFormat::DsdU16 | SampleFormat::DsdU32 => {
            return Err("DSD audio sample formats are not supported".into());
        }
        _ => return Err(format!("Unsupported audio sample format: {sample_format}").into()),
    };

    stream.play()?;

    match completion_receiver.recv()? {
        Ok(()) => {
            stream.pause()?;
            Ok(())
        }
        Err(error) => {
            stream.pause()?;
            Err(error.into())
        }
    }
}

fn create_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    tones: Vec<FramedTone>,
    fade_frames: u64,
) -> Result<(cpal::Stream, std::sync::mpsc::Receiver<Result<(), String>>), cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;
    let mut frame_index = 0_u64;
    let mut next_tone = 0;
    let mut active_tones = Vec::new();
    let (completion_sender, completion_receiver) =
        std::sync::mpsc::sync_channel::<Result<(), String>>(1);
    let error_sender = completion_sender.clone();
    let mut additional_chunks = 4_u64; // there is an audio glitch if the stream is not completely silent at the end

    let stream = device.build_output_stream(
        config,
        move |output: &mut [T], _| {
            if next_tone == tones.len() && active_tones.is_empty() {
                additional_chunks -= 1;
                if additional_chunks == 0 {
                    let _ = completion_sender.try_send(Ok(()));
                }
            }

            for frame in output.chunks_mut(channels) {
                let value = sample_active_tones(
                    &tones,
                    &mut next_tone,
                    &mut active_tones,
                    frame_index,
                    sample_rate,
                    fade_frames,
                )
                .clamp(-1.0, 1.0);
                frame_index = frame_index.saturating_add(1);
                let sample = T::from_sample(value);

                frame.fill(sample);
            }
        },
        move |err| {
            let _ = error_sender.try_send(Err(err.to_string()));
        },
        None,
    )?;

    Ok((stream, completion_receiver))
}

fn sample_active_tones(
    tones: &[FramedTone],
    next_tone: &mut usize,
    active_tones: &mut Vec<usize>,
    frame: u64,
    sample_rate: f32,
    fade_frames: u64,
) -> f32 {
    while *next_tone < tones.len() && tones[*next_tone].start_frame <= frame {
        active_tones.push(*next_tone);
        *next_tone += 1;
    }

    let mut sample = 0.0;
    let mut active_index = 0;
    while active_index < active_tones.len() {
        let tone = &tones[active_tones[active_index]];
        let elapsed_frames = frame - tone.start_frame;
        if elapsed_frames >= tone.frames.saturating_add(fade_frames) {
            active_tones.swap_remove(active_index);
        } else {
            sample += tone_sample(tone, elapsed_frames, sample_rate, fade_frames);
            active_index += 1;
        }
    }

    sample
}

fn tone_sample(tone: &FramedTone, elapsed_frames: u64, sample_rate: f32, fade_frames: u64) -> f32 {
    let gain = envelope_gain(elapsed_frames, tone.frames, fade_frames);
    let phase = (elapsed_frames as f32 * TAU * tone.frequency / sample_rate) % TAU;
    phase.sin() * tone.volume * gain
}

fn envelope_gain(elapsed_frames: u64, note_frames: u64, fade_frames: u64) -> f32 {
    if fade_frames == 0 {
        return 1.0;
    }

    let fade_in_progress = (elapsed_frames as f32 / fade_frames as f32).min(1.0);
    let fade_in = smootherstep(fade_in_progress);
    let fade_out = if elapsed_frames <= note_frames {
        1.0
    } else {
        let fade_out_progress =
            ((elapsed_frames - note_frames) as f32 / fade_frames as f32).min(1.0);
        1.0 - smootherstep(fade_out_progress)
    };

    fade_in.min(fade_out)
}

fn smootherstep(progress: f32) -> f32 {
    progress * progress * progress * (progress * (progress * 6.0 - 15.0) + 10.0)
}

#[cfg(test)]
mod tests {
    use super::tone::Tone;
    use super::{FramedTone, beep, envelope_gain, sample_active_tones};
    use std::time::Duration;

    #[test]
    fn rejects_non_positive_or_non_finite_frequency() {
        for frequency in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(
                beep(
                    &[Tone {
                        frequency,
                        volume: 0.5,
                        duration: Duration::from_millis(1),
                    }],
                    1.0,
                    Duration::ZERO,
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
                    &[Tone {
                        frequency: 440.0,
                        volume,
                        duration: Duration::from_millis(1),
                    }],
                    1.0,
                    Duration::ZERO,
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
                    &[Tone {
                        frequency: 440.0,
                        volume: 1.0,
                        duration: Duration::from_millis(1),
                    }],
                    volume,
                    Duration::ZERO,
                )
                .is_err()
            );
        }
    }

    #[test]
    fn empty_sequence_does_not_require_an_audio_device() {
        assert!(beep(&[], 1.0, Duration::ZERO).is_ok());
    }

    #[test]
    fn note_envelope_has_expected_gain_at_fade_boundaries() {
        assert_eq!(envelope_gain(0, 12, 4), 0.0);
        assert_eq!(envelope_gain(4, 12, 4), 1.0);
        assert_eq!(envelope_gain(12, 12, 4), 1.0);
        assert_eq!(envelope_gain(16, 12, 4), 0.0);
    }

    #[test]
    fn note_fade_out_overlaps_the_following_note() {
        let tones = [
            FramedTone {
                frequency: 1.0,
                volume: 0.5,
                start_frame: 0,
                frames: 4,
            },
            FramedTone {
                frequency: 1.0,
                volume: 0.5,
                start_frame: 4,
                frames: 4,
            },
        ];

        let mut next_tone = 0;
        let mut active_tones = Vec::new();
        for frame in 0..13 {
            let sample =
                sample_active_tones(&tones, &mut next_tone, &mut active_tones, frame, 4.0, 4);
            if frame == 5 {
                assert!((sample - 0.5).abs() < 0.0001);
            }
        }
        assert!(active_tones.is_empty());
        assert_eq!(next_tone, tones.len());
    }
}
