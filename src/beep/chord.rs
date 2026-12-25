use super::tone::{Tone, Waveform};

#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub struct Chord {
    tones: ChordTones,
}

#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
enum ChordTones {
    Single(Tone),
    Static(&'static [Tone]),
    Owned(Vec<Tone>),
}

#[allow(dead_code)]
impl Chord {
    pub(super) const fn from_single(tone: Tone) -> Self {
        Self {
            tones: ChordTones::Single(tone),
        }
    }

    pub const fn from_static(tones: &'static [Tone]) -> Self {
        Self {
            tones: ChordTones::Static(tones),
        }
    }

    pub fn from_tones(tones: Vec<Tone>) -> Self {
        Self {
            tones: ChordTones::Owned(tones),
        }
    }

    pub fn tones(&self) -> &[Tone] {
        match &self.tones {
            ChordTones::Single(tone) => std::slice::from_ref(tone),
            ChordTones::Static(tones) => tones,
            ChordTones::Owned(tones) => tones,
        }
    }

    fn tones_mut(&mut self) -> &mut [Tone] {
        if let ChordTones::Static(tones) = &self.tones {
            self.tones = ChordTones::Owned(tones.to_vec());
        }

        match &mut self.tones {
            ChordTones::Single(tone) => std::slice::from_mut(tone),
            ChordTones::Static(_) => unreachable!(),
            ChordTones::Owned(tones) => tones,
        }
    }

    pub fn volume(mut self, scale: f32) -> Self {
        for tone in self.tones_mut() {
            tone.volume *= scale;
        }
        self
    }

    pub fn waveform(mut self, waveform: Waveform) -> Self {
        for tone in self.tones_mut() {
            tone.waveform = waveform;
        }
        self
    }

    pub fn duration(mut self, scale: f32) -> Self {
        for tone in self.tones_mut() {
            tone.duration = tone.duration.mul_f32(scale);
        }
        self
    }

    pub fn fade_in(mut self, scale: f32) -> Self {
        for tone in self.tones_mut() {
            tone.fade_in = tone.fade_in.mul_f32(scale);
        }
        self
    }

    pub fn fade_out(mut self, scale: f32) -> Self {
        for tone in self.tones_mut() {
            tone.fade_out = tone.fade_out.mul_f32(scale);
        }
        self
    }
}
