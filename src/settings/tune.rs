use crate::alarm_scheduler::AlarmScheduler;
use crate::menu::MenuEntry;
use crate::resources::tunes::{Tune, TUNES};
use crate::settings::Settings;
use serde_json::{json, Value};
use std::io::{self, ErrorKind};
use std::sync::{Arc, Mutex};

const DEFAULT_TUNE_NAME: &str = "Beep Boop";

pub fn load(settings: &Mutex<Settings>) -> io::Result<Tune> {
    let initial_tune = {
        let mut settings = settings
            .lock()
            .map_err(|error| io::Error::other(format!("settings lock poisoned: {error}")))?;
        let default_tune = TUNES
            .iter()
            .copied()
            .find(|tune| tune.name == DEFAULT_TUNE_NAME)
            .ok_or_else(|| {
                io::Error::new(
                    ErrorKind::InvalidData,
                    format!("default alarm tune is not available: {DEFAULT_TUNE_NAME}"),
                )
            })?;
        match validate_saved_tune(settings.tune_name.as_ref()) {
            Ok(tune) => tune,
            Err(error) => {
                eprintln!("Invalid saved tune; using the default: {error}");
                settings.tune_name = Some(json!(default_tune.name));
                default_tune
            }
        }
    };
    Ok(initial_tune)
}

pub fn create_menu(
    scheduler: Arc<AlarmScheduler>,
    settings: Arc<Mutex<Settings>>,
    initial_tune: Tune,
) -> MenuEntry {
    let tune_scheduler = Arc::clone(&scheduler);
    let tune_settings = Arc::clone(&settings);
    MenuEntry::single_select_list(
        "Tune",
        TUNES.iter().copied().map(|tune| (tune.name, tune)),
        Some(initial_tune),
        move |tune| {
            if let Err(error) = validate_tune(tune) {
                eprintln!("Invalid alarm tune: {error}");
                return;
            }
            if let Err(error) = tune_scheduler.set_tune(tune) {
                eprintln!("Failed to update alarm tune: {error}");
                return;
            }
            match tune_settings.lock() {
                Ok(mut settings) => {
                    settings.tune_name = Some(json!(tune.name));
                    if let Err(error) = settings.save() {
                        eprintln!("Failed to save alarm tune: {error}");
                    }
                }
                Err(error) => eprintln!("Failed to update settings: {error}"),
            }
            println!("Selected tune: {}", tune.name);
        },
    )
}

fn validate_saved_tune(value: Option<&Value>) -> io::Result<Tune> {
    let tune_name = value.and_then(Value::as_str).ok_or_else(|| {
        io::Error::new(
            ErrorKind::InvalidData,
            "settings tune name must be a string",
        )
    })?;
    TUNES
        .iter()
        .copied()
        .find(|tune| tune.name == tune_name)
        .ok_or_else(|| {
            io::Error::new(
                ErrorKind::InvalidData,
                format!("unknown alarm tune in settings: {tune_name}"),
            )
        })
}

fn validate_tune(tune: Tune) -> io::Result<()> {
    if TUNES.iter().any(|available| *available == tune) {
        Ok(())
    } else {
        Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("unknown alarm tune: {}", tune.name),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{load, validate_saved_tune, DEFAULT_TUNE_NAME};
    use crate::resources::tunes::TUNES;
    use crate::settings::Settings;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    #[test]
    fn invalid_saved_tune_is_rejected_by_tune_setting() {
        assert!(validate_saved_tune(Some(&json!("not a tune"))).is_err());
        assert!(validate_saved_tune(Some(&json!(55))).is_err());
        assert_eq!(
            validate_saved_tune(Some(&json!(DEFAULT_TUNE_NAME)))
                .unwrap()
                .name,
            DEFAULT_TUNE_NAME
        );
    }

    #[test]
    fn missing_saved_tune_uses_the_default_from_the_tune_table() {
        let settings = Arc::new(Mutex::new(Settings::default()));

        let initial_tune = load(settings.as_ref()).unwrap();

        assert_eq!(initial_tune.name, DEFAULT_TUNE_NAME);
        assert!(TUNES.iter().any(|tune| *tune == initial_tune));
        assert_eq!(
            settings.lock().unwrap().tune_name,
            Some(json!(DEFAULT_TUNE_NAME))
        );
    }

    #[test]
    fn invalid_tune_falls_back_without_resetting_other_settings() {
        let mut saved_settings = Settings::default();
        saved_settings.period_seconds = Some(json!(420));
        saved_settings.volume = Some(json!(55));
        saved_settings.tune_name = Some(json!("not a tune"));
        let settings = Arc::new(Mutex::new(saved_settings));

        load(settings.as_ref()).unwrap();

        let settings = settings.lock().unwrap();
        assert_eq!(settings.period_seconds, Some(json!(420)));
        assert_eq!(settings.volume, Some(json!(55)));
        assert_eq!(settings.tune_name, Some(json!(DEFAULT_TUNE_NAME)));
    }
}
