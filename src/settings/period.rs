use crate::alarm_scheduler::AlarmScheduler;
use crate::menu::MenuEntry;
use crate::settings::Settings;
use serde_json::{json, Value};
use std::io::{self, ErrorKind};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const DEFAULT_PERIOD: Duration = Duration::from_secs(15 * 60);
const PERIOD_OPTIONS: [(&str, u64); 9] = [
    ("1 min", 60),
    ("2 min", 2 * 60),
    ("5 min", 5 * 60),
    ("10 min", 10 * 60),
    ("15 min", 15 * 60),
    ("30 min", 30 * 60),
    ("1 h", 60 * 60),
    ("2 h", 2 * 60 * 60),
    ("4 h", 4 * 60 * 60),
];

pub fn load(settings: &Mutex<Settings>) -> io::Result<Duration> {
    let initial_period = {
        let mut settings = settings
            .lock()
            .map_err(|error| io::Error::other(format!("settings lock poisoned: {error}")))?;
        match validate_saved_period(settings.period_seconds.as_ref()) {
            Ok(period) => period,
            Err(error) => {
                eprintln!("Invalid saved period; using the default: {error}");
                settings.period_seconds = Some(json!(DEFAULT_PERIOD.as_secs()));
                DEFAULT_PERIOD
            }
        }
    };
    Ok(initial_period)
}

pub fn create_menu(
    scheduler: Arc<AlarmScheduler>,
    settings: Arc<Mutex<Settings>>,
    initial_period: Duration,
) -> MenuEntry {
    let period_scheduler = Arc::clone(&scheduler);
    let period_settings = Arc::clone(&settings);
    MenuEntry::single_select_list(
        "Period",
        period_options(initial_period),
        Some(initial_period),
        move |period| {
            if let Err(error) = validate_period(period) {
                eprintln!("Invalid alarm period: {error}");
                return;
            }
            if let Err(error) = period_scheduler.set_period(period) {
                eprintln!("Failed to update alarm period: {error}");
                return;
            }
            match period_settings.lock() {
                Ok(mut settings) => {
                    settings.period_seconds = Some(json!(period.as_secs()));
                    if let Err(error) = settings.save() {
                        eprintln!("Failed to save alarm period: {error}");
                    }
                }
                Err(error) => eprintln!("Failed to update settings: {error}"),
            }
            println!("Selected alarm period: {period:?}");
        },
    )
}

fn validate_saved_period(value: Option<&Value>) -> io::Result<Duration> {
    let seconds = value.and_then(Value::as_u64).ok_or_else(|| {
        io::Error::new(
            ErrorKind::InvalidData,
            "settings period must be a positive whole number of seconds",
        )
    })?;
    let period = Duration::from_secs(seconds);
    validate_period(period).map(|()| period)
}

fn validate_period(period: Duration) -> io::Result<()> {
    if period.is_zero() || period.subsec_nanos() != 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "settings period must be a positive whole number of seconds",
        ));
    }
    Ok(())
}

fn period_options(initial_period: Duration) -> Vec<(String, Duration)> {
    let mut options = PERIOD_OPTIONS
        .iter()
        .map(|(label, seconds)| (String::from(*label), Duration::from_secs(*seconds)))
        .collect::<Vec<_>>();
    if !options.iter().any(|(_, period)| *period == initial_period) {
        options.push((
            format!("Custom ({})", format_period(initial_period)),
            initial_period,
        ));
    }
    options
}

fn format_period(period: Duration) -> String {
    let seconds = period.as_secs();
    if seconds % (60 * 60) == 0 {
        format!("{} h", seconds / (60 * 60))
    } else if seconds % 60 == 0 {
        format!("{} min", seconds / 60)
    } else {
        format!("{seconds} sec")
    }
}

#[cfg(test)]
mod tests {
    use super::{format_period, load, period_options, validate_saved_period, DEFAULT_PERIOD};
    use crate::settings::Settings;
    use serde_json::json;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    #[test]
    fn non_preset_period_is_kept_as_custom_option() {
        assert!(period_options(Duration::from_secs(7 * 60))
            .contains(&("Custom (7 min)".to_owned(), Duration::from_secs(7 * 60))));
        assert_eq!(period_options(Duration::from_secs(15 * 60)).len(), 9);
    }

    #[test]
    fn invalid_saved_period_is_rejected_by_period_setting() {
        assert!(validate_saved_period(Some(&json!(0))).is_err());
        assert!(validate_saved_period(Some(&json!(-1))).is_err());
        assert!(validate_saved_period(Some(&json!("15 min"))).is_err());
        assert_eq!(
            validate_saved_period(Some(&json!(900))).unwrap(),
            DEFAULT_PERIOD
        );
    }

    #[test]
    fn invalid_period_falls_back_without_resetting_other_settings() {
        let mut saved_settings = Settings::default();
        saved_settings.period_seconds = Some(json!(0));
        saved_settings.volume = Some(json!(55));
        saved_settings.tune_name = Some(json!("Beep"));
        let settings = Arc::new(Mutex::new(saved_settings));

        load(settings.as_ref()).unwrap();

        let settings = settings.lock().unwrap();
        assert_eq!(
            settings.period_seconds,
            Some(json!(DEFAULT_PERIOD.as_secs()))
        );
        assert_eq!(settings.volume, Some(json!(55)));
        assert_eq!(settings.tune_name, Some(json!("Beep")));
    }

    #[test]
    fn formats_periods_using_whole_units_when_possible() {
        assert_eq!(format_period(Duration::from_secs(2 * 60 * 60)), "2 h");
        assert_eq!(format_period(Duration::from_secs(90)), "90 sec");
    }
}
