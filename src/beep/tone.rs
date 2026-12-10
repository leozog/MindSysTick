use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub frequency: f32,
    pub volume: f32,
    pub duration: Duration,
}

pub const fn tone(frequency: f32, duration_ms: u16) -> Tone {
    tone_with_volume(frequency, 1.0, duration_ms)
}

pub const fn tone_with_volume(frequency: f32, volume: f32, duration_ms: u16) -> Tone {
    Tone {
        frequency,
        volume,
        duration: Duration::from_millis(duration_ms as u64),
    }
}

pub const fn pause(duration_ms: u16) -> Tone {
    tone_with_volume(440.0, 0.0, duration_ms)
}
