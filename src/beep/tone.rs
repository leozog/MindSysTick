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
    pub waveform: Waveform,
    pub duration: Duration,
    pub fade_in: Duration,
    pub fade_out: Duration,
}

use super::Chord;

#[allow(dead_code)]
pub const fn tone(frequency: f32, duration_ms: u16) -> Tone {
    Tone {
        frequency,
        volume: 1.0,
        waveform: Waveform::Sine,
        duration: Duration::from_millis(duration_ms as u64),
        fade_in: Duration::from_millis(2),
        fade_out: Duration::from_millis(20),
    }
}

#[allow(dead_code)]
impl Tone {
    pub const fn chord(self) -> Chord {
        Chord::from_single(self)
    }

    pub const fn volume(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }

    pub const fn waveform(mut self, waveform: Waveform) -> Self {
        self.waveform = waveform;
        self
    }

    pub const fn fade_in(mut self, fade_in: Duration) -> Self {
        self.fade_in = fade_in;
        self
    }

    pub const fn fade_out(mut self, fade_out: Duration) -> Self {
        self.fade_out = fade_out;
        self
    }
}

#[allow(dead_code)]
pub const fn pause(duration_ms: u16) -> Chord {
    tone(440.0, duration_ms).volume(0.0).chord()
}
