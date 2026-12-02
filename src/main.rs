mod beep;
mod menu;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Playing submarine dive alarm...");
    play_alarm(0.3)?;

    let volume = std::rc::Rc::new(std::cell::Cell::new(0.3));
    let selected_volume = std::rc::Rc::clone(&volume);
    let volume_menu = menu::SingleSelectList::new(
        "Volume",
        [("Low", 0.3), ("Medium", 0.6), ("High", 1.0)],
        move |value| {
            selected_volume.set(value);
            println!("Selected volume: {value}");
        },
    )
    .selected(0.3);

    let current_volume = std::rc::Rc::clone(&volume);
    let test_alarm = menu::Button::new("Test Alarm", move || {
        println!("Testing alarm sound...");
        if let Err(error) = play_alarm(current_volume.get()) {
            eprintln!("Failed to play alarm: {error}");
        }
    });

    menu::TrayMenu::new("MindSysTick", vec![volume_menu.into(), test_alarm.into()])?.run()?;
    Ok(())
}

fn play_alarm(volume: f32) -> Result<(), Box<dyn std::error::Error>> {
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
        volume,
    )?;
    Ok(())
}
