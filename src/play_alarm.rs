use crate::{beep, resources::tunes::Tune};
use std::time::Duration;

const FADE_IN_TIME: Duration = Duration::from_millis(5);
const FADE_OUT_TIME: Duration = Duration::from_millis(50);

pub fn play_alarm(tune: Tune, volume: f32) -> Result<(), Box<dyn std::error::Error>> {
    beep::beep(tune.tune, volume, FADE_IN_TIME, FADE_OUT_TIME)?;
    Ok(())
}
