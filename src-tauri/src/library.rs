use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Clone, Serialize, Deserialize)]
pub struct GameProfile {
    pub schema_version: u32,
    pub id: String,
    pub display_name: String,
    pub launch: LaunchConfig,
    pub detection: DetectionRules,
    pub monitoring: MonitoringPreferences,
    pub created_ts_ms: u64,
    pub updated_ts_ms: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LaunchConfig {
    pub method: LaunchMethod,
    pub executable: Option<String>,
    pub uri: Option<String>,
    pub arguments: Vec<String>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchMethod {
    DirectExecutable,
    ConfiguredLauncher,
    Manual,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct DetectionRules {
    pub process_names: Vec<String>,
    pub executable_path: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct MonitoringPreferences {
    pub auto_capture: bool,
}

#[derive(Deserialize)]
pub struct ProfileInput {
    pub display_name: String,
    pub launch: LaunchConfig,
    pub detection: DetectionRules,
    pub monitoring: MonitoringPreferences,
}

#[derive(Serialize, Deserialize)]
struct LibraryFile {
    schema_version: u32,
    profiles: Vec<GameProfile>,
}

pub struct Library {
    path: PathBuf,
    guard: Mutex<()>,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

impl Library {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            guard: Mutex::new(()),
        }
    }

    fn read(&self) -> Result<LibraryFile, String> {
        let data = match fs::read(&self.path) {
            Ok(data) => data,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(LibraryFile {
                    schema_version: 1,
                    profiles: Vec::new(),
                });
            }
            Err(error) => return Err(format!("Cannot read game library: {error}")),
        };
        let file: LibraryFile = serde_json::from_slice(&data)
            .map_err(|e| format!("Game library is malformed. Original file preserved: {e}"))?;
        if file.schema_version != 1 {
            return Err(format!(
                "Unsupported game library schema version {}",
                file.schema_version
            ));
        }
        for profile in &file.profiles {
            validate_saved(profile)?;
        }
        let mut ids = std::collections::HashSet::new();
        if file.profiles.iter().any(|p| !ids.insert(&p.id)) {
            return Err("Duplicate profile ID in saved library. Original file preserved".into());
        }
        Ok(file)
    }

    fn write(&self, data: &LibraryFile) -> Result<(), String> {
        let parent = self
            .path
            .parent()
            .ok_or("Game library has no parent directory")?;
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create local data directory: {e}"))?;
        let temp = parent.join(format!("profiles-{}.tmp", uuid::Uuid::new_v4()));
        let result = (|| {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)
                .map_err(|e| e.to_string())?;
            serde_json::to_writer_pretty(&mut file, data).map_err(|e| e.to_string())?;
            file.flush().map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            replace_file(&temp, &self.path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result.map_err(|e| format!("Could not save game library. Previous file preserved: {e}"))
    }

    pub fn list(&self) -> Result<Vec<GameProfile>, String> {
        let _lock = self
            .guard
            .lock()
            .map_err(|_| "Game library lock unavailable")?;
        Ok(self.read()?.profiles)
    }

    pub fn create(&self, input: ProfileInput) -> Result<GameProfile, String> {
        validate_input(&input)?;
        let _lock = self
            .guard
            .lock()
            .map_err(|_| "Game library lock unavailable")?;
        let mut data = self.read()?;
        let now = now_ms();
        let profile = GameProfile {
            schema_version: 1,
            id: uuid::Uuid::new_v4().to_string(),
            display_name: input.display_name.trim().into(),
            launch: input.launch,
            detection: input.detection,
            monitoring: input.monitoring,
            created_ts_ms: now,
            updated_ts_ms: now,
        };
        data.profiles.push(profile.clone());
        self.write(&data)?;
        Ok(profile)
    }

    pub fn update(&self, id: &str, input: ProfileInput) -> Result<GameProfile, String> {
        validate_input(&input)?;
        let _lock = self
            .guard
            .lock()
            .map_err(|_| "Game library lock unavailable")?;
        let mut data = self.read()?;
        let profile = data
            .profiles
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or("Profile not found")?;
        profile.display_name = input.display_name.trim().into();
        profile.launch = input.launch;
        profile.detection = input.detection;
        profile.monitoring = input.monitoring;
        profile.updated_ts_ms = now_ms();
        let updated = profile.clone();
        self.write(&data)?;
        Ok(updated)
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let _lock = self
            .guard
            .lock()
            .map_err(|_| "Game library lock unavailable")?;
        let mut data = self.read()?;
        let previous = data.profiles.len();
        data.profiles.retain(|p| p.id != id);
        if data.profiles.len() == previous {
            return Err("Profile not found".into());
        }
        self.write(&data)
    }
}

fn validate_saved(profile: &GameProfile) -> Result<(), String> {
    if profile.schema_version != 1
        || uuid::Uuid::parse_str(&profile.id).is_err()
        || profile.created_ts_ms > profile.updated_ts_ms
    {
        return Err("Invalid saved profile metadata. Original file preserved".into());
    }
    if profile.display_name.trim().is_empty() {
        return Err("Saved profile has an empty name. Original file preserved".into());
    }
    Ok(())
}

pub fn validate_input(input: &ProfileInput) -> Result<(), String> {
    let name = input.display_name.trim();
    if name.is_empty() || name.len() > 120 || name.chars().any(char::is_control) {
        return Err("Display name must contain 1–120 printable characters".into());
    }
    if input.monitoring.auto_capture {
        return Err("Auto Capture configuration is unavailable in M2".into());
    }
    if input.launch.arguments.len() > 64
        || input
            .launch
            .arguments
            .iter()
            .any(|a| a.len() > 2048 || a.contains('\0'))
    {
        return Err("Invalid structured launch arguments".into());
    }
    if input.detection.process_names.len() > 16
        || input.detection.process_names.iter().any(|s| {
            s.is_empty() || s.contains(['/', '\\']) || !s.to_ascii_lowercase().ends_with(".exe")
        })
    {
        return Err("Detection process names must be executable filenames".into());
    }
    let executable = input.launch.executable.as_deref();
    match input.launch.method {
        LaunchMethod::Manual => {
            if executable.is_some()
                || input.launch.uri.is_some()
                || !input.launch.arguments.is_empty()
            {
                return Err(
                    "Manual launch must not contain an executable, URI or arguments".into(),
                );
            }
        }
        LaunchMethod::DirectExecutable | LaunchMethod::ConfiguredLauncher => {
            let path = executable.ok_or("An executable path is required")?;
            let file = Path::new(path);
            if !file.is_absolute()
                || !file.is_file()
                || !path.to_ascii_lowercase().ends_with(".exe")
            {
                return Err("Executable must be an existing absolute .exe file".into());
            }
            if input.launch.uri.is_some() {
                return Err("Launcher URI configuration is not supported in M2".into());
            }
        }
    }
    if let Some(path) = &input.detection.executable_path
        && (!Path::new(path).is_absolute() || path.contains('\0'))
    {
        return Err("Detection path must be absolute".into());
    }
    Ok(())
}

#[cfg(windows)]
fn replace_file(source: &Path, destination: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };
    let src: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let dst: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    if unsafe {
        MoveFileExW(
            src.as_ptr(),
            dst.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> ProfileInput {
        ProfileInput {
            display_name: "Sample".into(),
            launch: LaunchConfig {
                method: LaunchMethod::Manual,
                executable: None,
                uri: None,
                arguments: vec![],
            },
            detection: DetectionRules {
                process_names: vec!["sample.exe".into()],
                executable_path: None,
            },
            monitoring: MonitoringPreferences {
                auto_capture: false,
            },
        }
    }
    #[test]
    fn crud_survives_reload() {
        let directory = std::env::temp_dir().join(format!("m2-library-{}", uuid::Uuid::new_v4()));
        let path = directory.join("profiles.json");
        let library = Library::new(path.clone());
        let first = library.create(input()).unwrap();
        assert_eq!(Library::new(path.clone()).list().unwrap()[0].id, first.id);
        let mut changed = input();
        changed.display_name = "Edited".into();
        assert_eq!(library.update(&first.id, changed).unwrap().id, first.id);
        assert_eq!(library.list().unwrap()[0].display_name, "Edited");
        library.delete(&first.id).unwrap();
        assert!(Library::new(path).list().unwrap().is_empty());
        fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn malformed_data_is_preserved() {
        let directory = std::env::temp_dir().join(format!("m2-library-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("profiles.json");
        fs::write(&path, b"{broken").unwrap();
        let library = Library::new(path.clone());
        assert!(library.create(input()).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"{broken");
        fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn invalid_launch_and_auto_capture_are_rejected() {
        let mut value = input();
        value.launch.method = LaunchMethod::DirectExecutable;
        assert!(validate_input(&value).is_err());
        value = input();
        value.monitoring.auto_capture = true;
        assert!(validate_input(&value).is_err());
    }
    #[test]
    fn unsupported_schema_and_duplicate_ids_preserve_original() {
        let directory = std::env::temp_dir().join(format!("m2-library-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("profiles.json");
        fs::write(&path, br#"{"schema_version":2,"profiles":[]}"#).unwrap();
        let library = Library::new(path.clone());
        assert!(
            library
                .create(input())
                .err()
                .unwrap()
                .contains("Unsupported")
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            br#"{"schema_version":2,"profiles":[]}"#
        );
        let valid = Library::new(directory.join("valid.json"));
        let saved = valid.create(input()).unwrap();
        let duplicate = LibraryFile {
            schema_version: 1,
            profiles: vec![saved.clone(), saved],
        };
        let bytes = serde_json::to_vec(&duplicate).unwrap();
        fs::write(&path, &bytes).unwrap();
        assert!(
            library
                .create(input())
                .err()
                .unwrap()
                .contains("Duplicate profile ID")
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
        fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn persistence_error_is_returned_without_creating_a_profile() {
        let directory = std::env::temp_dir().join(format!("m2-library-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&directory).unwrap();
        let library = Library::new(directory.join("missing-parent").join("profiles.json"));
        // A file in place of a directory makes creation fail independently of ACLs.
        fs::write(directory.join("missing-parent"), b"occupied").unwrap();
        assert!(
            library
                .create(input())
                .err()
                .unwrap()
                .contains("Cannot create local data directory")
        );
        fs::remove_dir_all(directory).unwrap();
    }
}
