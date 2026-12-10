use crate::resources::tunes::{DEFAULT_TUNE, TUNES};
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::{fs, time::Duration};

const APP_DIR_NAME: &str = "MindSysTick";
const SETTINGS_FILE_NAME: &str = "settings.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    period_seconds: u64,
    volume: u8,
    tune_name: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            period_seconds: 15 * 60,
            volume: 30,
            tune_name: DEFAULT_TUNE.name.to_owned(),
        }
    }
}

impl Settings {
    pub fn load() -> io::Result<Self> {
        let path = Self::settings_path()?;
        Self::load_from(fs::File::open(path))
    }

    fn settings_path() -> io::Result<PathBuf> {
        let config_dir = dirs::config_dir().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "could not determine the system configuration directory",
            )
        })?;
        Ok(Self::settings_path_in(&config_dir))
    }

    fn settings_path_in(config_dir: &Path) -> PathBuf {
        config_dir.join(APP_DIR_NAME).join(SETTINGS_FILE_NAME)
    }

    fn load_from<R: Read>(reader: io::Result<R>) -> io::Result<Self> {
        match reader {
            Ok(mut reader) => {
                let mut contents = Vec::new();
                reader.read_to_end(&mut contents)?;
                let settings = match serde_json::from_slice::<Self>(&contents) {
                    Ok(settings) => settings,
                    Err(error) => {
                        eprintln!("Settings were reset because JSON could not be parsed: {error}");
                        return Ok(Self::default());
                    }
                };
                if let Err(error) = settings.validate() {
                    eprintln!("Settings were reset because their values are invalid: {error}");
                    return Ok(Self::default());
                }
                Ok(settings)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn period(&self) -> Duration {
        Duration::from_secs(self.period_seconds)
    }

    pub fn volume(&self) -> u8 {
        self.volume
    }

    pub fn tune_name(&self) -> &str {
        &self.tune_name
    }

    pub fn set_period(&mut self, period: Duration) -> io::Result<()> {
        let period_seconds = period.as_secs();
        if period.subsec_nanos() != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "settings period must be a whole number of seconds",
            ));
        }
        Self::validate_period(period_seconds, io::ErrorKind::InvalidInput)?;
        self.period_seconds = period_seconds;
        self.save()
    }

    pub fn set_volume(&mut self, volume: u8) -> io::Result<()> {
        Self::validate_volume(volume, io::ErrorKind::InvalidInput)?;
        self.volume = volume;
        self.save()
    }

    pub fn set_tune_name(&mut self, tune_name: &str) -> io::Result<()> {
        Self::validate_tune_name(tune_name, io::ErrorKind::InvalidInput)?;
        self.tune_name = tune_name.to_owned();
        self.save()
    }

    fn validate(&self) -> io::Result<()> {
        Self::validate_period(self.period_seconds, io::ErrorKind::InvalidData)?;
        Self::validate_volume(self.volume, io::ErrorKind::InvalidData)?;
        Self::validate_tune_name(&self.tune_name, io::ErrorKind::InvalidData)
    }

    fn validate_period(period_seconds: u64, error_kind: io::ErrorKind) -> io::Result<()> {
        if period_seconds == 0 {
            return Err(io::Error::new(
                error_kind,
                "settings period must be greater than zero",
            ));
        }
        Ok(())
    }

    fn validate_volume(volume: u8, error_kind: io::ErrorKind) -> io::Result<()> {
        if volume > 100 {
            return Err(io::Error::new(
                error_kind,
                "settings volume must be between 0 and 100",
            ));
        }
        Ok(())
    }

    fn validate_tune_name(tune_name: &str, error_kind: io::ErrorKind) -> io::Result<()> {
        if !TUNES.iter().any(|tune| tune.name == tune_name) {
            return Err(io::Error::new(
                error_kind,
                format!("unknown alarm tune in settings: {tune_name}"),
            ));
        }
        Ok(())
    }

    fn save(&self) -> io::Result<()> {
        let path = Self::settings_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        self.save_to(fs::File::create(path)?)
    }

    fn save_to<W: Write>(&self, mut writer: W) -> io::Result<()> {
        let contents = serde_json::to_vec_pretty(self)?;
        writer.write_all(&contents)
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_TUNE, Settings};
    use std::io::{self, Cursor};
    use std::path::Path;
    use std::time::Duration;

    #[test]
    fn save_and_load_round_trip_without_filesystem() {
        let mut settings = Settings::default();
        assert_eq!(settings.period(), Duration::from_secs(15 * 60));
        settings.period_seconds = 5 * 60;
        settings.volume = 50;
        settings.tune_name = "Beep".to_owned();
        let mut contents = Vec::new();
        settings.save_to(&mut contents).unwrap();

        let loaded = Settings::load_from(Ok(Cursor::new(contents))).unwrap();
        assert_eq!(loaded.period(), Duration::from_secs(5 * 60));
        assert_eq!(loaded.volume(), 50);
        assert_eq!(loaded.tune_name(), "Beep");
    }

    #[test]
    fn settings_path_uses_app_directory_and_settings_filename() {
        let expected = Path::new("config-root")
            .join("MindSysTick")
            .join("settings.json");

        assert_eq!(
            Settings::settings_path_in(Path::new("config-root")),
            expected
        );
    }

    #[test]
    fn missing_file_loads_defaults_without_filesystem() {
        let settings = Settings::load_from::<Cursor<Vec<u8>>>(Err(io::Error::from(
            io::ErrorKind::NotFound,
        )))
        .unwrap();

        assert_default_settings(&settings);
    }

    #[test]
    fn invalid_json_or_values_load_defaults_without_filesystem() {
        let invalid_documents: [&[u8]; 4] = [
            b"{ invalid json",
            br#"{"volume":300}"#,
            br#"{"volume":101}"#,
            br#"{"tune_name":"unknown"}"#,
        ];

        for document in invalid_documents {
            let settings =
                Settings::load_from(Ok(Cursor::new(document))).unwrap();
            assert_default_settings(&settings);
        }
    }

    #[test]
    fn validate_rejects_invalid_setting_values() {
        let mut settings = Settings::default();
        settings.volume = 101;
        assert!(settings.validate().is_err());

        settings.volume = 30;
        settings.tune_name = "unknown".to_owned();
        assert!(settings.validate().is_err());
    }

    fn assert_default_settings(settings: &Settings) {
        assert_eq!(settings.period(), Duration::from_secs(15 * 60));
        assert_eq!(settings.volume(), 30);
        assert_eq!(settings.tune_name(), DEFAULT_TUNE.name);
    }
}
