use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub frequency: f32,
    pub volume: f32,
    pub duration: Duration,
}

pub struct ToneSequence(pub(super) Vec<Tone>);

impl From<Tone> for ToneSequence {
    fn from(tone: Tone) -> Self {
        Self(vec![tone])
    }
}

impl From<Vec<Tone>> for ToneSequence {
    fn from(tones: Vec<Tone>) -> Self {
        Self(tones)
    }
}

impl<const N: usize> From<[Tone; N]> for ToneSequence {
    fn from(tones: [Tone; N]) -> Self {
        Self(tones.into())
    }
}

pub fn tone(frequency: f32, duration_ms: u16) -> Tone {
    tone_with_volume(frequency, 1.0, duration_ms)
}

pub fn tone_with_volume(frequency: f32, volume: f32, duration_ms: u16) -> Tone {
    Tone {
        frequency,
        volume,
        duration: Duration::from_millis(u64::from(duration_ms)),
    }
}

pub fn pause(duration_ms: u16) -> Tone {
    tone_with_volume(440.0, 0.0, duration_ms)
}
