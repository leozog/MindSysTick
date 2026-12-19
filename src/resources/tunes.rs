use crate::beep::{pause, tone, tone_with_volume, Tone};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub name: &'static str,
    pub tune: &'static [Tone],
}

pub const TUNES: [Tune; 5] = [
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
    Tune {
        name: "Buzz Buzz",
        tune: &[
            tone_with_volume(110.0, 0.8, 350),
            pause(100),
            tone_with_volume(110.0, 0.8, 350),
        ],
    },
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
