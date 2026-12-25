use crate::beep::{Tone, Waveform, pause, tone};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub name: &'static str,
    pub tune: &'static [Tone],
}

pub const TUNES: [Tune; 7] = [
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
        tune: &[tone(110.0, 350).waveform(Waveform::Square)],
    },
    Tune {
        name: "Buzz Buzz",
        tune: &[
            tone(110.0, 350).waveform(Waveform::Square),
            pause(100),
            tone(110.0, 350).waveform(Waveform::Square),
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
            tone(880.0, 100).volume(0.75),
            tone(660.0, 100).volume(0.75),
            tone(440.0, 600),
        ],
    },
    Tune {
        name: "Incoming (Triangle)",
        tune: &[
            tone(240.0, 105).waveform(Waveform::Triangle),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Triangle),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Triangle),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Triangle),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Triangle),
        ],
    },
    Tune {
        name: "Incoming (Square)",
        tune: &[
            tone(240.0, 105).waveform(Waveform::Square),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Square),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Square),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Square),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Square),
        ],
    },
];
