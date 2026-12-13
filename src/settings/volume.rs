use crate::alarm_scheduler::AlarmScheduler;
use crate::menu::MenuEntry;
use crate::settings::Settings;
use serde_json::{json, Value};
use std::io::{self, ErrorKind};
use std::sync::{Arc, Mutex};

const DEFAULT_VOLUME: u8 = 30;
const VOLUME_OPTIONS: [(&str, u8); 4] = [("Mute", 0), ("Low", 10), ("Medium", 30), ("High", 50)];

pub fn load(settings: &Mutex<Settings>) -> io::Result<u8> {
    let initial_volume = {
        let mut settings = settings
            .lock()
            .map_err(|error| io::Error::other(format!("settings lock poisoned: {error}")))?;
        match validate_saved_volume(settings.volume.as_ref()) {
            Ok(volume) => volume,
            Err(error) => {
                eprintln!("Invalid saved volume; using the default: {error}");
                settings.volume = Some(json!(DEFAULT_VOLUME));
                DEFAULT_VOLUME
            }
        }
    };
    Ok(initial_volume)
}

pub fn create_menu(
    scheduler: Arc<AlarmScheduler>,
    settings: Arc<Mutex<Settings>>,
    initial_volume: u8,
) -> MenuEntry {
    let volume_scheduler = Arc::clone(&scheduler);
    let volume_settings = Arc::clone(&settings);
    MenuEntry::single_select_list(
        "Volume",
        volume_options(initial_volume),
        Some(initial_volume),
        move |volume| {
            if let Err(error) = validate_volume(volume) {
                eprintln!("Invalid alarm volume: {error}");
                return;
            }
            if let Err(error) = volume_scheduler.set_volume(volume) {
                eprintln!("Failed to update alarm volume: {error}");
                return;
            }
            match volume_settings.lock() {
                Ok(mut settings) => {
                    settings.volume = Some(json!(volume));
                    if let Err(error) = settings.save() {
                        eprintln!("Failed to save alarm volume: {error}");
                    }
                }
                Err(error) => eprintln!("Failed to update settings: {error}"),
            }
            println!("Selected volume: {volume}%");
        },
    )
}

fn validate_saved_volume(value: Option<&Value>) -> io::Result<u8> {
    let volume = value.and_then(Value::as_u64).ok_or_else(|| {
        io::Error::new(
            ErrorKind::InvalidData,
            "settings volume must be an integer between 0 and 100",
        )
    })?;
    let volume = u8::try_from(volume).map_err(|_| {
        io::Error::new(
            ErrorKind::InvalidData,
            "settings volume must be between 0 and 100",
        )
    })?;
    validate_volume(volume)?;
    Ok(volume)
}

fn validate_volume(volume: u8) -> io::Result<()> {
    if volume > 100 {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "settings volume must be between 0 and 100",
        ));
    }
    Ok(())
}

fn volume_options(initial_volume: u8) -> Vec<(String, u8)> {
    let mut options = VOLUME_OPTIONS
        .iter()
        .map(|(label, value)| (String::from(*label), *value))
        .collect::<Vec<_>>();
    if !options.iter().any(|(_, volume)| *volume == initial_volume) {
        options.push((format!("Custom ({initial_volume}%)"), initial_volume));
    }
    options
}

#[cfg(test)]
mod tests {
    use super::{load, validate_saved_volume, volume_options, DEFAULT_VOLUME};
    use crate::settings::Settings;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    #[test]
    fn non_preset_volume_is_kept_as_custom_option() {
        assert!(volume_options(55).contains(&("Custom (55%)".to_owned(), 55)));
        assert_eq!(volume_options(50).len(), 4);
    }

    #[test]
    fn invalid_saved_volume_is_rejected_by_volume_setting() {
        assert!(validate_saved_volume(Some(&json!(101))).is_err());
        assert!(validate_saved_volume(Some(&json!(-1))).is_err());
        assert!(validate_saved_volume(Some(&json!("55"))).is_err());
        assert_eq!(
            validate_saved_volume(Some(&json!(30))).unwrap(),
            DEFAULT_VOLUME
        );
    }

    #[test]
    fn invalid_volume_falls_back_without_resetting_other_settings() {
        let mut saved_settings = Settings::default();
        saved_settings.period_seconds = Some(json!(420));
        saved_settings.volume = Some(json!(101));
        saved_settings.tune_name = Some(json!("Beep"));
        let settings = Arc::new(Mutex::new(saved_settings));

        load(settings.as_ref()).unwrap();

        let settings = settings.lock().unwrap();
        assert_eq!(settings.period_seconds, Some(json!(420)));
        assert_eq!(settings.volume, Some(json!(DEFAULT_VOLUME)));
        assert_eq!(settings.tune_name, Some(json!("Beep")));
    }
}
