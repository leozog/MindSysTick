use std::time::Duration;

#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Waveform {
    #[default]
    Sine,
    Square,
    Triangle,
    Sawtooth,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub frequency: f32,
    pub volume: f32,
    pub duration: Duration,
    pub waveform: Waveform,
}

pub const fn tone(frequency: f32, duration_ms: u16) -> Tone {
    Tone {
        frequency,
        volume: 1.0,
        duration: Duration::from_millis(duration_ms as u64),
        waveform: Waveform::Sine,
    }
}

impl Tone {
    pub const fn volume(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }

    pub const fn waveform(mut self, waveform: Waveform) -> Self {
        self.waveform = waveform;
        self
    }
}

pub const fn pause(duration_ms: u16) -> Tone {
    tone(440.0, duration_ms).volume(0.0)
}
