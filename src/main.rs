mod beep;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Playing submarine dive alarm...");
    beep::beep(
        [
            beep::tone(660.0, 180),
            beep::tone(440.0, 180),
            beep::tone(660.0, 180),
            beep::tone(440.0, 420),
            beep::pause(250),
            beep::tone(660.0, 180),
            beep::tone(440.0, 180),
            beep::tone(660.0, 180),
            beep::tone(440.0, 420),
            beep::pause(300),
            beep::tone_with_volume(880.0, 0.75, 100),
            beep::tone_with_volume(660.0, 0.75, 100),
            beep::tone(440.0, 600),
        ],
        0.3,
    )?;
    Ok(())
}
