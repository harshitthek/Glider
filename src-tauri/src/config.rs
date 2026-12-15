use crate::gesture::Settings;
use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use serde::{Deserialize, Serialize};
use std::{fs, io::{self, ErrorKind, Write}, path::{Path, PathBuf}, sync::Mutex};

pub struct Config {
    path: PathBuf,
    pub lock: Mutex<Startup>,
}

// Keep the old registry value name, but always launch the running portable
// executable, including after a rename or move. Building this is read-only.
pub fn sign_in_program() -> Result<AutoLaunch, String> {
    let path = std::env::current_exe().map_err(|err| err.to_string())?;
    AutoLaunchBuilder::new()
        .set_app_name("Glider")
        .set_app_path(path.to_str().ok_or("Invalid executable path")?)
        .build().map_err(|err| err.to_string())
}

// The same lock serializes sign-in changes, settings replacement and tray pause.
#[derive(Default)]
pub struct Startup {
    pub enabled: Option<bool>,
}

impl Startup {
    pub fn save(
        &mut self, requested: bool, update: impl Fn(bool) -> Result<(), String>,
        inspect: impl FnOnce() -> Option<bool>, persist: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        if self.enabled == Some(requested) { return persist(); }
        let previous = self.enabled;
        update(requested)?;
        self.enabled = Some(requested);
        if let Err(error) = persist() {
            let Some(prior) = previous else {
                return Err(format!("{error} The sign-in change was applied, but the old state was unknown."));
            };
            if let Err(rollback) = update(prior) {
                self.enabled = inspect();
                return Err(format!("{error} Could not restore sign-in startup. {rollback}"));
            }
            self.enabled = Some(prior);
            return Err(error);
        }
        Ok(())
    }
}

fn create_backup(path: &Path, original: &[u8], write: impl FnOnce(&mut fs::File) -> io::Result<()>) -> Result<(), String> {
    match fs::File::create_new(path) {
        Ok(mut file) => {
            if let Err(error) = write(&mut file) {
                drop(file);
                if let Err(cleanup) = fs::remove_file(path) {
                    return Err(format!("Could not back up settings: {error}. Could not remove partial backup: {cleanup}"));
                }
                return Err(format!("Could not back up settings: {error}"));
            }
        }
        // A previous attempt may have backed up this file but failed to replace it.
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            if fs::read(path).ok().as_deref() != Some(original) {
                return Err("Move the previous settings.json.backup before recovery.".into());
            }
        }
        Err(e) => return Err(format!("Could not back up settings: {e}")),
    }
    Ok(())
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
        Self { path, lock: Mutex::default() }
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
            return Err("Settings changed on disk. Restart Gliscor to review them.".into());
        }
        let record = Record { version: 2, settings, live: settings.remember_live && live };
        let bytes = serde_json::to_vec_pretty(&record).map_err(|e| e.to_string())?;
        let path = &self.path;
        let parent = path.parent().ok_or("Cannot locate the settings directory.")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        if prior.is_none() {
            let backup = path.with_extension("json.backup");
            let original = fs::read(path).map_err(|e| format!("Could not read settings: {e}"))?;
            create_backup(&backup, &original, |file| file.write_all(&original))?;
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
    fn sign_in_uses_the_running_executable_and_the_original_entry() {
        let program = sign_in_program().unwrap();
        assert_eq!(program.get_app_name(), "Glider");
        assert_eq!(Path::new(program.get_app_path()), std::env::current_exe().unwrap());
        assert!(program.get_args().is_empty());
    }

    #[test]
    fn applying_sign_in_off_then_on_performs_both_updates() {
        let mut startup = Startup { enabled: Some(true) };
        let updates = std::cell::RefCell::new(Vec::new());
        for requested in [false, true] {
            startup.save(requested, |enabled| {
                updates.borrow_mut().push(enabled);
                Ok(())
            }, || panic!("no rollback expected"), || Ok(())).unwrap();
            assert_eq!(startup.enabled, Some(requested));
        }
        assert_eq!(updates.into_inner(), [false, true]);
    }

    #[test]
    fn rollback_failure_rechecks_startup_and_retries_if_unknown() {
        for actual in [Some(true), Some(false), None] {
            let mut startup = Startup { enabled: Some(false) };
            let error = startup.save(true, |on| {
                if on { Ok(()) } else { Err("denied".into()) }
            }, || actual, || Err("disk full".into())).unwrap_err();
            assert!(error.contains("disk full") && error.contains("denied"));
            assert_eq!(startup.enabled, actual);
            let called = std::cell::Cell::new(false);
            startup.save(false, |on| {
                assert!(!on);
                called.set(true);
                Ok(())
            }, || panic!("no rollback expected"), || Ok(())).unwrap();
            assert_eq!(called.get(), actual != Some(false));
            assert_eq!(startup.enabled, Some(false));
        }
    }

    #[test]
    fn partial_backup_is_removed_and_a_completed_backup_is_never_overwritten() {
        let path = std::env::temp_dir().join(format!("gliscor-partial-{}.backup", std::process::id()));
        let error = create_backup(&path, b"original", |file| {
            file.write_all(b"orig")?;
            Err(io::Error::other("disk full"))
        }).unwrap_err();
        assert!(error.contains("disk full"));
        assert!(!path.exists());
        create_backup(&path, b"original", |file| file.write_all(b"original")).unwrap();
        assert!(create_backup(&path, b"other", |_| panic!("must not write")).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"original");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn recovery_retries_only_against_the_same_backup() {
        let root = std::env::temp_dir().join(format!("gliscor-recovery-{}", std::process::id()));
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
