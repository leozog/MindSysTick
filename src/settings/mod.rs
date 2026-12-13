pub mod period;
pub mod tune;
pub mod volume;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::{fs, io::ErrorKind};

const APP_DIR_NAME: &str = "MindSysTick";
const SETTINGS_FILE_NAME: &str = "settings.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(skip_serializing_if = "Option::is_none")]
    period_seconds: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    volume: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tune_name: Option<Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            period_seconds: None,
            volume: None,
            tune_name: None,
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
                ErrorKind::NotFound,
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
                match serde_json::from_slice::<Self>(&contents) {
                    Ok(settings) => Ok(settings),
                    Err(error) => {
                        eprintln!("Settings were reset because JSON could not be parsed: {error}");
                        Ok(Self::default())
                    }
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub(super) fn save(&self) -> io::Result<()> {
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
    use super::Settings;
    use serde_json::json;
    use std::io::{self, Cursor};
    use std::path::Path;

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
    fn missing_file_loads_empty_settings() {
        let settings =
            Settings::load_from::<Cursor<Vec<u8>>>(Err(io::Error::from(io::ErrorKind::NotFound)))
                .unwrap();

        assert!(settings.period_seconds.is_none());
        assert!(settings.volume.is_none());
        assert!(settings.tune_name.is_none());
    }

    #[test]
    fn invalid_json_resets_to_empty_settings() {
        let settings = Settings::load_from(Ok(Cursor::new(b"{ invalid json"))).unwrap();
        assert!(settings.period_seconds.is_none());
        assert!(settings.volume.is_none());
        assert!(settings.tune_name.is_none());
    }

    #[test]
    fn raw_setting_values_load_and_save_without_validation() {
        let document = br#"{"period_seconds":-1,"volume":300,"tune_name":false}"#;
        let settings = Settings::load_from(Ok(Cursor::new(document))).unwrap();

        assert_eq!(settings.period_seconds, Some(json!(-1)));
        assert_eq!(settings.volume, Some(json!(300)));
        assert_eq!(settings.tune_name, Some(json!(false)));

        let mut serialized = Vec::new();
        settings.save_to(&mut serialized).unwrap();
        let loaded = Settings::load_from(Ok(Cursor::new(serialized))).unwrap();
        assert_eq!(loaded.period_seconds, settings.period_seconds);
        assert_eq!(loaded.volume, settings.volume);
        assert_eq!(loaded.tune_name, settings.tune_name);
    }
}
