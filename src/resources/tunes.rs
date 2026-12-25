use crate::beep::{Chord, Waveform, pause, tone};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub name: &'static str,
    pub tune: &'static [Chord],
}

pub static TUNES: [Tune; 8] = [
    Tune {
        name: "Beep",
        tune: &[tone(880.0, 250).chord()],
    },
    Tune {
        name: "Beep Boop",
        tune: &[
            tone(880.0, 120).chord(),
            pause(80),
            tone(440.0, 180).chord(),
        ],
    },
    Tune {
        name: "Buzz",
        tune: &[tone(110.0, 350).waveform(Waveform::Square).chord()],
    },
    Tune {
        name: "Buzz Buzz",
        tune: &[
            tone(110.0, 350).waveform(Waveform::Square).chord(),
            pause(100),
            tone(110.0, 350).waveform(Waveform::Square).chord(),
        ],
    },
    Tune {
        name: "Submarine Dive",
        tune: &[
            tone(660.0, 180).chord(),
            tone(440.0, 180).chord(),
            tone(660.0, 180).chord(),
            tone(440.0, 420).chord(),
            pause(250),
            tone(660.0, 180).chord(),
            tone(440.0, 180).chord(),
            tone(660.0, 180).chord(),
            tone(440.0, 420).chord(),
            pause(300),
            tone(880.0, 100).volume(0.75).chord(),
            tone(660.0, 100).volume(0.75).chord(),
            tone(440.0, 600).chord(),
        ],
    },
    Tune {
        name: "Incoming (Triangle)",
        tune: &[
            tone(240.0, 105).waveform(Waveform::Triangle).chord(),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Triangle).chord(),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Triangle).chord(),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Triangle).chord(),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Triangle).chord(),
        ],
    },
    Tune {
        name: "Incoming (Square)",
        tune: &[
            tone(240.0, 105).waveform(Waveform::Square).chord(),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Square).chord(),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Square).chord(),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Square).chord(),
            pause(75),
            tone(240.0, 105).waveform(Waveform::Square).chord(),
        ],
    },
    Tune {
        name: "Chord",
        tune: &[
            Chord::from_static(&[tone(513.1, 500), tone(641.4, 500), tone(769.7, 500)]),
            pause(250),
            Chord::from_static(&[tone(513.1, 500), tone(641.4, 500), tone(769.7, 500)]),
        ],
    },
];
