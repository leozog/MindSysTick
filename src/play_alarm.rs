use crate::{beep, resources::tunes::Tune};
use std::time::Duration;

const FADE_TIME: Duration = Duration::from_millis(5);

pub fn play_alarm(tune: Tune, volume: f32) -> Result<(), Box<dyn std::error::Error>> {
    beep::beep(tune.tune, volume, FADE_TIME)?;
    Ok(())
}
