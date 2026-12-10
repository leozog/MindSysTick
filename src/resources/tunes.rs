use crate::beep::{Tone, pause, tone, tone_with_volume};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub name: &'static str,
    pub tune: &'static [Tone],
}

pub const DEFAULT_TUNE: Tune = Tune {
    name: "Buzz Buzz",
    tune: &[
        tone_with_volume(110.0, 0.8, 350),
        pause(100),
        tone_with_volume(110.0, 0.8, 350),
    ],
};

pub static TUNES: [Tune; 5] = [
    Tune {
        name: "Beep",
        tune: &[tone(880.0, 250)],
    },
    Tune {
        name: "Beep Boop",
        tune: &[tone(880.0, 120), pause(80), tone(440.0, 180)],
    },
    Tune {
        name: "Buzz",
        tune: &[tone_with_volume(110.0, 0.8, 350)],
    },
    DEFAULT_TUNE,
    Tune {
        name: "Submarine Dive",
        tune: &[
            tone(660.0, 180),
            tone(440.0, 180),
            tone(660.0, 180),
            tone(440.0, 420),
            pause(250),
            tone(660.0, 180),
            tone(440.0, 180),
            tone(660.0, 180),
            tone(440.0, 420),
            pause(300),
            tone_with_volume(880.0, 0.75, 100),
            tone_with_volume(660.0, 0.75, 100),
            tone(440.0, 600),
        ],
    },
];
