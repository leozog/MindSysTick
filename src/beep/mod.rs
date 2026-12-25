mod chord;
mod tone;

pub use self::chord::Chord;
pub use self::tone::{Waveform, pause, tone};
use cpal::{
    FromSample, I24, SampleFormat, SizedSample, U24,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::f32::consts::TAU;

struct FramedTone {
    frequency: f32,
    volume: f32,
    waveform: Waveform,
    start_frame: u64,
    frames: u64,
    fade_in_frames: u64,
    fade_out_frames: u64,
}

pub fn beep(chords: &[Chord], volume: f32) -> Result<(), Box<dyn std::error::Error>> {
    if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
        return Err("Volume must be between 0.0 and 1.0".into());
    }

    for chord in chords {
        for tone in chord.tones() {
            if !tone.frequency.is_finite() || tone.frequency <= 0.0 {
                return Err("Invalid frequency".into());
            }

            if !tone.volume.is_finite() || !(0.0..=1.0).contains(&tone.volume) {
                return Err("Volume must be between 0.0 and 1.0".into());
            }
        }
    }

    if chords.is_empty() || volume == 0.0 {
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

    let (sequenced_tones, total_frames) = frame_chords(chords, sample_rate, volume)?;

    if total_frames == 0 {
        return Ok(());
    }

    macro_rules! create_stream_with_type {
        ($sample_type:ty) => {
            create_stream::<$sample_type>(&device, config, sequenced_tones)?
        };
    }

    let (stream, completion_receiver) = match sample_format {
        SampleFormat::I8 => create_stream_with_type!(i8),
        SampleFormat::I16 => create_stream_with_type!(i16),
        SampleFormat::I24 => create_stream_with_type!(I24),
        SampleFormat::I32 => create_stream_with_type!(i32),
        SampleFormat::I64 => create_stream_with_type!(i64),
        SampleFormat::U8 => create_stream_with_type!(u8),
        SampleFormat::U16 => create_stream_with_type!(u16),
        SampleFormat::U24 => create_stream_with_type!(U24),
        SampleFormat::U32 => create_stream_with_type!(u32),
        SampleFormat::U64 => create_stream_with_type!(u64),
        SampleFormat::F32 => create_stream_with_type!(f32),
        SampleFormat::F64 => create_stream_with_type!(f64),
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

fn frame_chords(
    chords: &[Chord],
    sample_rate: f32,
    master_volume: f32,
) -> Result<(Vec<FramedTone>, u64), &'static str> {
    let mut start_frame = 0_u64;
    let mut sequenced_tones = Vec::new();

    for chord in chords {
        let mut chord_frames = 0_u64;
        for tone in chord.tones() {
            if tone.duration.is_zero() {
                continue;
            }
            if tone.frequency >= sample_rate / 2.0 {
                return Err("Frequency must be below the Nyquist frequency");
            }

            let frames = (sample_rate as f64 * tone.duration.as_secs_f64()) as u64;
            let fade_in_frames = (sample_rate as f64 * tone.fade_in.as_secs_f64()).ceil() as u64;
            let fade_out_frames = (sample_rate as f64 * tone.fade_out.as_secs_f64()).ceil() as u64;
            chord_frames = chord_frames.max(frames);
            let tone_volume = tone.volume * master_volume;
            if tone_volume > 0.0 {
                sequenced_tones.push(FramedTone {
                    frequency: tone.frequency,
                    volume: tone_volume,
                    waveform: tone.waveform,
                    start_frame,
                    frames,
                    fade_in_frames,
                    fade_out_frames,
                });
            }
        }
        start_frame = start_frame.saturating_add(chord_frames);
    }

    Ok((sequenced_tones, start_frame))
}

fn create_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    tones: Vec<FramedTone>,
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
    let mut additional_chunks = 2_u64; // there is an audio glitch if the stream is not completely silent at the end

    let stream = device.build_output_stream(
        config,
        move |output: &mut [T], _| {
            if next_tone == tones.len() && active_tones.is_empty() {
                if additional_chunks == 0 {
                    let _ = completion_sender.try_send(Ok(()));
                } else {
                    additional_chunks -= 1;
                }
            }

            for frame in output.chunks_mut(channels) {
                let value = sample_active_tones(
                    &tones,
                    &mut next_tone,
                    &mut active_tones,
                    frame_index,
                    sample_rate,
                );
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
        if elapsed_frames >= tone.frames.saturating_add(tone.fade_out_frames) {
            active_tones.swap_remove(active_index);
        } else {
            sample += tone_sample(tone, elapsed_frames, sample_rate);
            active_index += 1;
        }
    }

    sample
}

fn tone_sample(tone: &FramedTone, elapsed_frames: u64, sample_rate: f32) -> f32 {
    let phase = (elapsed_frames as f32 * TAU * tone.frequency / sample_rate) % TAU;
    let waveform_sample = waveform_sample(tone.waveform, phase);
    let waveform_loudness_gain = waveform_loudness_gain(tone.waveform);
    let envelope_gain = envelope_gain(
        elapsed_frames,
        tone.frames,
        tone.fade_in_frames,
        tone.fade_out_frames,
    );
    waveform_sample * waveform_loudness_gain * envelope_gain * tone.volume
}

fn waveform_sample(waveform: Waveform, phase: f32) -> f32 {
    let cycle_position = phase / TAU;
    match waveform {
        Waveform::Sine => phase.sin(),
        Waveform::Square => {
            if phase < std::f32::consts::PI {
                1.0
            } else {
                -1.0
            }
        }
        Waveform::Triangle => 1.0 - 4.0 * (cycle_position - 0.5).abs(),
        Waveform::Sawtooth => 2.0 * cycle_position - 1.0,
    }
}

fn waveform_loudness_gain(waveform: Waveform) -> f32 {
    match waveform {
        Waveform::Sine => 0.7,
        Waveform::Square => 0.2,
        Waveform::Triangle => 1.0,
        Waveform::Sawtooth => 0.7,
    }
}

fn envelope_gain(
    elapsed_frames: u64,
    note_frames: u64,
    fade_in_frames: u64,
    fade_out_frames: u64,
) -> f32 {
    let fade_in = if fade_in_frames == 0 {
        1.0
    } else {
        let progress = (elapsed_frames as f32 / fade_in_frames as f32).min(1.0);
        smootherstep(progress)
    };
    let fade_out = if elapsed_frames <= note_frames {
        1.0
    } else if fade_out_frames == 0 {
        1.0
    } else {
        let progress = ((elapsed_frames - note_frames) as f32 / fade_out_frames as f32).min(1.0);
        exponential_fade_out(progress)
    };

    fade_in.min(fade_out)
}

fn smootherstep(progress: f32) -> f32 {
    progress * progress * progress * (progress * (progress * 6.0 - 15.0) + 10.0)
}

fn exponential_fade_out(progress: f32) -> f32 {
    const EXPONENTIAL_FADE_END_GAIN: f32 = 0.01;

    if progress >= 1.0 {
        return 0.0;
    }

    let decay = EXPONENTIAL_FADE_END_GAIN.powf(progress);
    (decay - EXPONENTIAL_FADE_END_GAIN) / (1.0 - EXPONENTIAL_FADE_END_GAIN)
}

#[cfg(test)]
mod tests {
    use super::tone::Tone;
    use super::{
        Chord, FramedTone, Waveform, beep, envelope_gain, frame_chords, pause, sample_active_tones,
        tone, waveform_sample,
    };
    use std::time::Duration;

    #[test]
    fn rejects_non_positive_or_non_finite_frequency() {
        for frequency in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(
                beep(
                    &[Chord::from_tones(vec![Tone {
                        frequency,
                        volume: 0.5,
                        duration: Duration::from_millis(1),
                        waveform: Waveform::Sine,
                        fade_in: Duration::ZERO,
                        fade_out: Duration::ZERO,
                    }])],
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
                    &[Chord::from_tones(vec![Tone {
                        frequency: 440.0,
                        volume,
                        duration: Duration::from_millis(1),
                        waveform: Waveform::Sine,
                        fade_in: Duration::ZERO,
                        fade_out: Duration::ZERO,
                    }])],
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
                    &[Chord::from_tones(vec![Tone {
                        frequency: 440.0,
                        volume: 1.0,
                        duration: Duration::from_millis(1),
                        waveform: Waveform::Sine,
                        fade_in: Duration::ZERO,
                        fade_out: Duration::ZERO,
                    }])],
                    volume,
                )
                .is_err()
            );
        }
    }

    #[test]
    fn empty_sequence_does_not_require_an_audio_device() {
        assert!(beep(&[], 1.0).is_ok());
    }

    #[test]
    fn empty_chords_do_not_require_an_audio_device() {
        assert!(beep(&[Chord::from_tones(Vec::new())], 1.0).is_ok());
    }

    #[test]
    fn tone_can_be_wrapped_as_a_single_tone_chord() {
        let chord = tone(440.0, 100).chord();
        assert_eq!(chord.tones(), &[tone(440.0, 100)]);
    }

    #[test]
    fn pause_is_a_single_tone_chord() {
        assert_eq!(pause(80).tones(), &[tone(440.0, 80).volume(0.0)]);
    }

    #[test]
    fn static_tone_lists_can_be_wrapped_as_chord() {
        static TONES: [Tone; 2] = [tone(440.0, 100), tone(660.0, 100)];
        let chord = Chord::from_static(&TONES);

        assert_eq!(chord.tones(), &TONES);
        assert_eq!(chord.volume(0.5).tones()[0].volume, 0.5);
        assert_eq!(TONES[0].volume, 1.0);
    }

    #[test]
    fn chord_settings_scale_or_set_every_tone() {
        let chord = Chord::from_tones(vec![
            tone(440.0, 100)
                .volume(0.8)
                .fade_in(Duration::from_millis(4))
                .fade_out(Duration::from_millis(20)),
            tone(880.0, 200)
                .volume(0.4)
                .fade_in(Duration::from_millis(6))
                .fade_out(Duration::from_millis(30)),
        ])
        .volume(0.5)
        .duration(2.0)
        .fade_in(0.5)
        .fade_out(2.0)
        .waveform(Waveform::Square);

        assert_eq!(chord.tones()[0].volume, 0.8 * 0.5);
        assert_eq!(chord.tones()[1].volume, 0.4 * 0.5);
        assert_eq!(chord.tones()[0].duration, Duration::from_millis(200));
        assert_eq!(chord.tones()[1].duration, Duration::from_millis(400));
        assert_eq!(chord.tones()[0].fade_in, Duration::from_millis(2));
        assert_eq!(chord.tones()[1].fade_in, Duration::from_millis(3));
        assert_eq!(chord.tones()[0].fade_out, Duration::from_millis(40));
        assert_eq!(chord.tones()[1].fade_out, Duration::from_millis(60));
        assert!(
            chord
                .tones()
                .iter()
                .all(|tone| tone.waveform == Waveform::Square)
        );
    }

    #[test]
    fn chord_tones_start_together_and_next_chord_follows_the_longest_tone() {
        let chords = [
            Chord::from_tones(vec![tone(200.0, 10), tone(300.0, 20)]),
            tone(400.0, 5).chord(),
        ];

        let (framed_tones, total_frames) = frame_chords(&chords, 1000.0, 1.0).unwrap();

        assert_eq!(
            framed_tones
                .iter()
                .map(|tone| tone.start_frame)
                .collect::<Vec<_>>(),
            vec![0, 0, 20]
        );
        assert_eq!(total_frames, 25);
    }

    #[test]
    fn note_envelope_has_expected_gain_at_fade_boundaries() {
        assert_eq!(envelope_gain(0, 12, 4, 4), 0.0);
        assert_eq!(envelope_gain(4, 12, 4, 4), 1.0);
        assert_eq!(envelope_gain(12, 12, 4, 4), 1.0);
        assert_eq!(envelope_gain(16, 12, 4, 4), 0.0);
        assert_eq!(envelope_gain(4, 12, 4, 0), 1.0);
        assert_eq!(envelope_gain(12, 12, 0, 4), 1.0);
    }

    #[test]
    fn note_fade_out_overlaps_the_following_note() {
        let tones = [
            FramedTone {
                frequency: 1.0,
                volume: 0.5,
                waveform: Waveform::Sine,
                start_frame: 0,
                frames: 4,
                fade_in_frames: 4,
                fade_out_frames: 4,
            },
            FramedTone {
                frequency: 1.0,
                volume: 0.5,
                waveform: Waveform::Sine,
                start_frame: 4,
                frames: 4,
                fade_in_frames: 4,
                fade_out_frames: 4,
            },
        ];

        let mut next_tone = 0;
        let mut active_tones = Vec::new();
        for frame in 0..13 {
            let sample = sample_active_tones(&tones, &mut next_tone, &mut active_tones, frame, 4.0);
            if frame == 5 {
                let fading_tone_sample = super::tone_sample(&tones[0], 5, 4.0);
                assert!(sample > fading_tone_sample);
            }
        }
        assert!(active_tones.is_empty());
        assert_eq!(next_tone, tones.len());
    }

    #[test]
    fn waveforms_produce_expected_samples() {
        assert_eq!(waveform_sample(Waveform::Square, 0.0), 1.0);
        assert_eq!(
            waveform_sample(Waveform::Square, std::f32::consts::PI),
            -1.0
        );
        assert_eq!(waveform_sample(Waveform::Triangle, 0.0), -1.0);
        assert_eq!(
            waveform_sample(Waveform::Triangle, std::f32::consts::FRAC_PI_2),
            0.0
        );
        assert_eq!(waveform_sample(Waveform::Sawtooth, 0.0), -1.0);
        assert_eq!(
            waveform_sample(Waveform::Sawtooth, std::f32::consts::PI),
            0.0
        );
    }

    #[test]
    fn tone_defaults_can_be_overridden_with_chained_settings() {
        let default_tone = tone(440.0, 100);
        assert_eq!(default_tone.volume, 1.0);
        assert_eq!(default_tone.waveform, Waveform::Sine);
        assert_eq!(default_tone.fade_in, Duration::from_millis(2));
        assert_eq!(default_tone.fade_out, Duration::from_millis(20));

        let customized_tone = tone(440.0, 100)
            .waveform(Waveform::Square)
            .volume(0.5)
            .fade_in(Duration::from_millis(5))
            .fade_out(Duration::from_millis(10));
        assert_eq!(customized_tone.volume, 0.5);
        assert_eq!(customized_tone.waveform, Waveform::Square);
        assert_eq!(customized_tone.fade_in, Duration::from_millis(5));
        assert_eq!(customized_tone.fade_out, Duration::from_millis(10));
    }
}
