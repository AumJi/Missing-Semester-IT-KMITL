use crate::{discovery::ProcessInfo, library::GameProfile};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    High,
    Medium,
    Low,
    Ambiguous,
}

#[derive(Serialize)]
pub struct Candidate {
    pub process: ProcessInfo,
    pub confidence: Confidence,
    pub evidence: Vec<String>,
    pub matched_profile_id: Option<String>,
}

pub fn detect(processes: Vec<ProcessInfo>, profiles: &[GameProfile]) -> Vec<Candidate> {
    processes
        .into_iter()
        .filter_map(|process| {
            let matches: Vec<_> = profiles
                .iter()
                .filter(|profile| {
                    let path_match = profile
                        .detection
                        .executable_path
                        .as_deref()
                        .zip(process.executable_path.as_deref())
                        .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b));
                    let name_match = profile
                        .detection
                        .process_names
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(&process.executable_name));
                    path_match || name_match
                })
                .collect();
            let visible = process.window_title.is_some();
            let verified = process.creation_ts_ms.is_some();
            if matches.is_empty() {
                return None;
            }
            let mut evidence = Vec::new();
            for profile in &matches {
                if profile
                    .detection
                    .executable_path
                    .as_deref()
                    .zip(process.executable_path.as_deref())
                    .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
                {
                    evidence.push(format!("Executable path matches {}", profile.display_name));
                } else {
                    evidence.push(format!("Executable name matches {}", profile.display_name));
                }
            }
            if visible {
                evidence.push("Visible top-level window".into());
            }
            if process.is_foreground {
                evidence.push("Foreground window".into());
            }
            if process.parent_pid.is_some() {
                evidence.push("Parent PID observed; parent identity not verified".into());
            }
            if !verified {
                evidence.push("Process creation time unavailable".into());
            }
            let exact_path = matches.iter().any(|profile| {
                profile
                    .detection
                    .executable_path
                    .as_deref()
                    .zip(process.executable_path.as_deref())
                    .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
            });
            let ambiguous = matches.len() > 1
                || (process.executable_name.eq_ignore_ascii_case("javaw.exe") && !exact_path);
            let confidence = if ambiguous {
                Confidence::Ambiguous
            } else if verified && visible && exact_path {
                Confidence::High
            } else if verified && (exact_path || visible) {
                Confidence::Medium
            } else {
                Confidence::Low
            };
            Some(Candidate {
                process,
                confidence,
                evidence,
                matched_profile_id: if matches.len() == 1 {
                    Some(matches[0].id.clone())
                } else {
                    None
                },
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{DetectionRules, LaunchConfig, LaunchMethod, MonitoringPreferences};
    #[test]
    fn foreground_app_is_not_automatically_a_game() {
        let process = ProcessInfo {
            pid: 44,
            creation_ts_ms: Some(1),
            executable_name: "editor.exe".into(),
            executable_path: Some("C:\\editor.exe".into()),
            parent_pid: None,
            window_title: Some("Editor".into()),
            is_foreground: true,
            access_error: None,
            path_error: None,
            identity_error: None,
            discovered_ts_ms: 2,
        };
        assert!(detect(vec![process], &[]).is_empty());
    }
    #[test]
    fn java_name_match_stays_ambiguous() {
        let process = ProcessInfo {
            pid: 44,
            creation_ts_ms: Some(1),
            executable_name: "javaw.exe".into(),
            executable_path: Some("C:\\javaw.exe".into()),
            parent_pid: None,
            window_title: Some("Window".into()),
            is_foreground: true,
            access_error: None,
            path_error: None,
            identity_error: None,
            discovered_ts_ms: 2,
        };
        let profile = GameProfile {
            schema_version: 1,
            id: "test".into(),
            display_name: "Java game".into(),
            launch: LaunchConfig {
                method: LaunchMethod::Manual,
                executable: None,
                uri: None,
                arguments: vec![],
            },
            detection: DetectionRules {
                process_names: vec!["javaw.exe".into()],
                executable_path: None,
            },
            monitoring: MonitoringPreferences {
                auto_capture: false,
            },
            created_ts_ms: 1,
            updated_ts_ms: 1,
        };
        assert!(matches!(
            detect(vec![process], &[profile])[0].confidence,
            Confidence::Ambiguous
        ));
    }

    #[test]
    fn configured_path_and_window_increase_confidence() {
        let profile = GameProfile {
            schema_version: 1,
            id: "profile".into(),
            display_name: "Example".into(),
            launch: LaunchConfig {
                method: LaunchMethod::Manual,
                executable: None,
                uri: None,
                arguments: vec![],
            },
            detection: DetectionRules {
                process_names: vec!["example.exe".into()],
                executable_path: Some("C:\\Games\\example.exe".into()),
            },
            monitoring: MonitoringPreferences {
                auto_capture: false,
            },
            created_ts_ms: 1,
            updated_ts_ms: 1,
        };
        let process = ProcessInfo {
            pid: 44,
            creation_ts_ms: Some(1),
            executable_name: "example.exe".into(),
            executable_path: Some("C:\\Games\\example.exe".into()),
            parent_pid: Some(9),
            window_title: Some("Example".into()),
            is_foreground: false,
            access_error: None,
            path_error: None,
            identity_error: None,
            discovered_ts_ms: 2,
        };
        assert!(matches!(
            detect(vec![process.clone()], std::slice::from_ref(&profile))[0].confidence,
            Confidence::High
        ));
        let mut no_window = process.clone();
        no_window.window_title = None;
        assert!(matches!(
            detect(vec![no_window], std::slice::from_ref(&profile))[0].confidence,
            Confidence::Medium
        ));
        let mut name_only = profile;
        name_only.detection.executable_path = None;
        let mut no_window = process;
        no_window.window_title = None;
        assert!(matches!(
            detect(vec![no_window], &[name_only])[0].confidence,
            Confidence::Low
        ));
    }
}
