use crate::gesture::Settings;
use serde::{Deserialize, Serialize};
use std::{fs, io::{ErrorKind, Write}, path::PathBuf, sync::Mutex};

pub struct Config {
    path: PathBuf,
    pub lock: Mutex<()>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    version: u8,
    settings: Settings,
    live: bool,
}

fn decode(bytes: &[u8]) -> Option<(Settings, bool)> {
    if let Ok(record) = serde_json::from_slice::<Record>(bytes) {
        let settings = record.settings;
        return (record.version == 2 && settings.valid())
            .then_some((settings, settings.remember_live && record.live));
    }
    // The legacy file was a flat, five-field object. It cannot opt into Live.
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    if value.as_object()?.len() != 5 { return None; }
    let settings = serde_json::from_value::<Settings>(value).ok()?;
    settings.valid().then_some((settings, false))
}

impl Config {
    pub fn new(path: PathBuf) -> Self {
        Self { path, lock: Mutex::new(()) }
    }

    pub fn load(&self) -> Option<(Settings, bool)> {
        match fs::read(&self.path) {
            Ok(bytes) => decode(&bytes),
            Err(e) if e.kind() == ErrorKind::NotFound => Some((Settings::default(), false)),
            Err(_) => None,
        }
    }

    pub fn save(&self, settings: Settings, live: bool, recover: bool) -> Result<(), String> {
        if !settings.valid() { return Err("Gesture settings are out of range.".into()); }
        let prior = self.load();
        if prior.is_none() && !recover {
            return Err("Settings changed on disk. Restart Glider to review them.".into());
        }
        let record = Record { version: 2, settings, live: settings.remember_live && live };
        let bytes = serde_json::to_vec_pretty(&record).map_err(|e| e.to_string())?;
        let path = &self.path;
        let parent = path.parent().ok_or("Cannot locate the settings directory.")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        if prior.is_none() {
            let backup = path.with_extension("json.backup");
            let original = fs::read(path).map_err(|e| format!("Could not read settings: {e}"))?;
            match fs::File::create_new(&backup) {
                Ok(mut file) => file.write_all(&original)
                    .map_err(|e| format!("Could not back up settings: {e}"))?,
                // A previous attempt may have backed up this file but failed to replace it.
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    if fs::read(&backup).ok().as_ref() != Some(&original) {
                        return Err("Move the previous settings.json.backup before recovery.".into());
                    }
                }
                Err(e) => return Err(format!("Could not back up settings: {e}")),
            }
        }
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temporary, bytes).map_err(|e| e.to_string())?;
        fs::rename(&temporary, path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_retries_only_against_the_same_backup() {
        let root = std::env::temp_dir().join(format!("glider-recovery-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let config = Config::new(root.join("settings.json"));
        let backup = root.join("settings.json.backup");
        let temp = root.join(format!("settings.{}.tmp", std::process::id()));
        fs::write(&config.path, b"unreadable").unwrap();
        assert!(config.load().is_none());
        assert!(!backup.exists());
        assert!(config.save(Settings::default(), false, false).is_err());
        fs::create_dir(&temp).unwrap();
        assert!(config.save(Settings::default(), false, true).is_err());
        fs::remove_dir(&temp).unwrap();
        assert_eq!(fs::read(&backup).unwrap(), b"unreadable");
        fs::write(&config.path, b"different").unwrap();
        assert!(config.save(Settings::default(), false, true).is_err());
        assert_eq!(fs::read(&config.path).unwrap(), b"different");
        fs::write(&config.path, b"unreadable").unwrap();
        config.save(Settings::default(), true, true).unwrap();
        assert_eq!(config.load(), Some((Settings::default(), false)));
        assert_eq!(fs::read(&backup).unwrap(), b"unreadable");
        fs::remove_file(backup).unwrap();
        fs::remove_file(&config.path).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn migration_never_opts_into_startup_or_live() {
        let old = br#"{"left":"off","right":"volume","width":9,"sensitivity":5,"reverse":true}"#;
        let (s, live) = decode(old).unwrap();
        assert!(!live && !s.remember_live && !s.startup && !s.hold);
        assert_eq!((s.width, s.sensitivity, s.reverse, s.typing_ms), (9, 5, true, 0));
        assert!(s.indicator);
        for raw in ["", "null", "{}", "[]", "invalid"] {
            assert!(decode(raw.as_bytes()).is_none());
        }
    }

    #[test]
    fn restore_requires_explicit_preference_valid_data_and_a_saved_live_session() {
        for remember_live in [false, true] {
            for live in [false, true] {
                for startup in [false, true] {
                    let settings = Settings { remember_live, startup, ..Settings::default() };
                    let mut record = Record { version: 2, settings, live };
                    let bytes = serde_json::to_vec(&record).unwrap();
                    assert_eq!(decode(&bytes), Some((settings, remember_live && live)));
                    record.version = 3;
                    assert!(decode(&serde_json::to_vec(&record).unwrap()).is_none());
                }
            }
        }
        assert!(Settings { typing_ms: 1500, ..Settings::default() }.valid());
        assert!(!Settings { typing_ms: 1501, ..Settings::default() }.valid());
    }
}
