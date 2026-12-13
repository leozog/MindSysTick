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
use crate::settings::Settings;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Arc::new(Mutex::new(Settings::load()?));

    let initial_period = settings::period::load(&settings)?;
    let initial_volume = settings::volume::load(&settings)?;
    let initial_tune = settings::tune::load(&settings)?;

    let alarm_scheduler = Arc::new(AlarmScheduler::new(
        initial_period,
        initial_volume,
        initial_tune,
    )?);

    let period_menu = settings::period::create_menu(
        Arc::clone(&alarm_scheduler),
        Arc::clone(&settings),
        initial_period,
    );
    let volume_menu = settings::volume::create_menu(
        Arc::clone(&alarm_scheduler),
        Arc::clone(&settings),
        initial_volume,
    );
    let tune_menu = settings::tune::create_menu(
        Arc::clone(&alarm_scheduler),
        Arc::clone(&settings),
        initial_tune,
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

    let test_alarm_scheduler = Arc::clone(&alarm_scheduler);
    let test_alarm = menu::MenuEntry::button("Test Alarm", None, move || {
        println!("Testing alarm sound...");
        if let Err(error) = test_alarm_scheduler.play_test_alarm() {
            eprintln!("Failed to play alarm: {error}");
        }
    });

    menu::TrayMenu::new(
        "MindSysTick",
        resources::icon::IMAGE,
        vec![
            period_menu,
            volume_menu,
            tune_menu,
            menu::MenuEntry::separator(),
            suspend_sound_menu,
            test_alarm,
            menu::MenuEntry::separator(),
            menu::MenuEntry::exit(),
        ],
    )?
    .run()?;
    Ok(())
}
