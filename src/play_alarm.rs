use crate::{beep, resources::tunes::Tune};

pub fn play_alarm(tune: Tune, volume: f32) -> Result<(), Box<dyn std::error::Error>> {
    beep::beep(&tune.tune, volume)?;
    Ok(())
}
