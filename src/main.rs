#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[macro_use]
mod debug_println;

mod alarm_scheduler;
mod beep;
mod menu;
mod periodic_scheduler;
mod play_alarm;
mod resources;
mod settings;

use crate::alarm_scheduler::AlarmScheduler;
use crate::play_alarm::play_alarm;
use crate::settings::Settings;
use std::sync::{Arc, Mutex, atomic::Ordering};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Arc::new(Mutex::new(Settings::load()?));
    let (initial_period, initial_volume, initial_tune) = {
        let settings = settings
            .lock()
            .map_err(|error| std::io::Error::other(format!("settings lock poisoned: {error}")))?;
        let tune = resources::tunes::TUNES
            .iter()
            .copied()
            .find(|tune| tune.name == settings.tune_name())
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("unknown alarm tune in settings: {}", settings.tune_name()),
                )
            })?;
        (settings.period(), settings.volume(), tune)
    };
    let alarm_scheduler = Arc::new(AlarmScheduler::new(initial_period)?);
    let volume = Arc::clone(&alarm_scheduler.volume);

    let period_scheduler = Arc::clone(&alarm_scheduler);
    let period_settings = Arc::clone(&settings);
    let period_menu = menu::MenuEntry::single_select_list(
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
        Some(initial_period),
        move |period| {
            match period_scheduler.update_period(period) {
                Ok(()) => match period_settings.lock() {
                    Ok(mut settings) => {
                        if let Err(error) = settings.set_period(period) {
                            eprintln!("Failed to save alarm period: {error}");
                        }
                    }
                    Err(error) => eprintln!("Failed to update settings: {error}"),
                },
                Err(error) => eprintln!("Failed to update alarm period: {error}"),
            }
            println!("Selected alarm period: {period:?}");
        },
    );

    let sound_suspension = Arc::clone(&alarm_scheduler.sound_suspended_until);
    let suspend_sound_menu = menu::MenuEntry::conditional(move || {
        let suspended = match sound_suspension.lock() {
            Ok(mut suspended_until) => match *suspended_until {
                Some(expiration) if Instant::now() < expiration => true,
                _ => {
                    *suspended_until = None;
                    false
                }
            },
            Err(error) => {
                eprintln!("Failed to check sound suspension: {error}");
                return menu::MenuEntry::button("Suspension status unavailable", None, || {});
            }
        };

        if suspended {
            let sound_suspension = Arc::clone(&sound_suspension);
            menu::MenuEntry::button("Resume", None, move || match sound_suspension.lock() {
                Ok(mut suspended_until) => {
                    *suspended_until = None;
                    println!("Resumed alarm sound");
                }
                Err(error) => eprintln!("Failed to update sound suspension: {error}"),
            })
        } else {
            menu::MenuEntry::submenu(
                "Suspend",
                [
                    ("15 min", Duration::from_secs(15 * 60)),
                    ("30 min", Duration::from_secs(30 * 60)),
                    ("1 h", Duration::from_secs(60 * 60)),
                    ("2 h", Duration::from_secs(2 * 60 * 60)),
                    ("4 h", Duration::from_secs(4 * 60 * 60)),
                ]
                .into_iter()
                .map(|(label, duration)| {
                    let sound_suspension = Arc::clone(&sound_suspension);
                    menu::MenuEntry::button(label, None, move || match sound_suspension.lock() {
                        Ok(mut suspended_until) => {
                            *suspended_until = Some(Instant::now() + duration);
                            println!("Suspended alarm sound for {duration:?}");
                        }
                        Err(error) => {
                            eprintln!("Failed to update sound suspension: {error}")
                        }
                    })
                }),
            )
        }
    });

    let selected_volume = Arc::clone(&volume);
    let volume_settings = Arc::clone(&settings);
    let volume_menu = menu::MenuEntry::single_select_list(
        "Volume",
        [
            ("Mute", 0_u8),
            ("Low", 10_u8),
            ("Medium", 30_u8),
            ("High", 50_u8),
        ],
        Some(initial_volume),
        move |value| {
            selected_volume.store(value, Ordering::Relaxed);
            match volume_settings.lock() {
                Ok(mut settings) => {
                    if let Err(error) = settings.set_volume(value) {
                        eprintln!("Failed to save volume: {error}");
                    }
                }
                Err(error) => eprintln!("Failed to update settings: {error}"),
            }
            println!("Selected volume: {value}%");
        },
    );

    let tune_menu = menu::MenuEntry::single_select_list(
        "Tune",
        resources::tunes::TUNES
            .iter()
            .copied()
            .map(|tune| (tune.name, tune)),
        Some(initial_tune),
        {
            let selected_tune = Arc::clone(&alarm_scheduler.tune);
            let tune_settings = Arc::clone(&settings);
            move |tune| match selected_tune.lock() {
                Ok(mut selected_tune) => {
                    *selected_tune = tune;
                    match tune_settings.lock() {
                        Ok(mut settings) => {
                            if let Err(error) = settings.set_tune_name(tune.name) {
                                eprintln!("Failed to save alarm tune: {error}");
                            }
                        }
                        Err(error) => eprintln!("Failed to update settings: {error}"),
                    }
                    println!("Selected tune: {}", tune.name);
                }
                Err(error) => eprintln!("Failed to update alarm tune: {error}"),
            }
        },
    );

    let test_alarm_volume = Arc::clone(&volume);
    let test_alarm_tune = Arc::clone(&alarm_scheduler.tune);
    let test_alarm = menu::MenuEntry::button("Test Alarm", None, move || {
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
            period_menu,
            suspend_sound_menu,
            volume_menu,
            tune_menu,
            test_alarm,
            menu::MenuEntry::separator(),
            menu::MenuEntry::exit(),
        ],
    )?
    .run()?;
    Ok(())
}
