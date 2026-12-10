#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod alarm_scheduler;
mod beep;
mod menu;
mod periodic_scheduler;
mod play_alarm;
mod resources;

use crate::alarm_scheduler::AlarmScheduler;
use crate::play_alarm::play_alarm;
use std::sync::{Arc, atomic::Ordering};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let initial_period = Duration::from_secs(15 * 60);
    let alarm_scheduler = Arc::new(AlarmScheduler::new(initial_period)?);
    let volume = Arc::clone(&alarm_scheduler.volume);

    let period_scheduler = Arc::clone(&alarm_scheduler);
    let period_menu = menu::SingleSelectList::new(
        "Period",
        [
            ("1 min", Duration::from_secs(60)),
            ("2 min", Duration::from_secs(2 * 60)),
            ("5 min", Duration::from_secs(5 * 60)),
            ("10 min", Duration::from_secs(10 * 60)),
            ("15 min", Duration::from_secs(15 * 60)),
            ("30 min", Duration::from_secs(30 * 60)),
            ("1 h", Duration::from_secs(60 * 60)),
            ("2 h", Duration::from_secs(2 * 60 * 60)),
            ("4 h", Duration::from_secs(4 * 60 * 60)),
        ],
        move |period| {
            if let Err(error) = period_scheduler.update_period(period) {
                eprintln!("Failed to update alarm period: {error}");
            }
            println!("Selected alarm period: {period:?}");
        },
    )
    .selected(initial_period);

    let sound_suspension = Arc::clone(&alarm_scheduler.sound_suspended_until);
    let suspend_sound_menu = menu::SingleSelectList::new(
        "Suspend",
        [
            ("Resume sound", None),
            ("15 min", Some(Duration::from_secs(15 * 60))),
            ("30 min", Some(Duration::from_secs(30 * 60))),
            ("1 h", Some(Duration::from_secs(60 * 60))),
            ("2 h", Some(Duration::from_secs(2 * 60 * 60))),
            ("4 h", Some(Duration::from_secs(4 * 60 * 60))),
        ],
        move |duration: Option<Duration>| match sound_suspension.lock() {
            Ok(mut suspended_until) => {
                *suspended_until = duration.map(|duration| Instant::now() + duration);
                match duration {
                    Some(duration) => println!("Suspended alarm sound for {duration:?}"),
                    None => println!("Resumed alarm sound"),
                }
            }
            Err(error) => eprintln!("Failed to update sound suspension: {error}"),
        },
    )
    .selected(None)
    .without_checkmarks();

    let selected_volume = Arc::clone(&volume);
    let volume_menu = menu::SingleSelectList::new(
        "Volume",
        [
            ("Mute", 0_u8),
            ("Low", 10_u8),
            ("Medium", 30_u8),
            ("High", 50_u8),
        ],
        move |value| {
            selected_volume.store(value, Ordering::Relaxed);
            println!("Selected volume: {value}%");
        },
    )
    .selected(30);

    let tune_menu = menu::SingleSelectList::new(
        "Tune",
        resources::tunes::TUNES
            .iter()
            .copied()
            .map(|tune| (tune.name, tune)),
        {
            let selected_tune = Arc::clone(&alarm_scheduler.tune);
            move |tune| match selected_tune.lock() {
                Ok(mut selected_tune) => {
                    *selected_tune = tune;
                    println!("Selected tune: {}", tune.name);
                }
                Err(error) => eprintln!("Failed to update alarm tune: {error}"),
            }
        },
    )
    .selected(resources::tunes::DEFAULT_TUNE);

    let test_alarm_volume = Arc::clone(&volume);
    let test_alarm_tune = Arc::clone(&alarm_scheduler.tune);
    let test_alarm = menu::Button::new("Test Alarm", move || {
        println!("Testing alarm sound...");
        let volume = f32::from(test_alarm_volume.load(Ordering::Relaxed)) / 100.0;
        let tune = match test_alarm_tune.lock() {
            Ok(tune) => *tune,
            Err(error) => {
                eprintln!("Failed to get selected alarm tune: {error}");
                return;
            }
        };
        if let Err(error) = play_alarm(tune, volume) {
            eprintln!("Failed to play alarm: {error}");
        }
    });

    menu::TrayMenu::new(
        "MindSysTick",
        resources::icon::IMAGE,
        vec![
            period_menu.into(),
            suspend_sound_menu.into(),
            volume_menu.into(),
            tune_menu.into(),
            test_alarm.into(),
            menu::MenuEntry::separator(),
            menu::MenuEntry::exit(),
        ],
    )?
    .run()?;
    Ok(())
}
