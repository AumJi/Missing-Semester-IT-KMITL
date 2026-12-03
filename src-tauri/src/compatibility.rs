use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    Available,
    Limited,
    Unavailable,
    NotTested,
}

#[derive(Serialize)]
pub struct Capability {
    pub id: &'static str,
    pub status: CapabilityStatus,
    pub reason: &'static str,
    pub evidence_source: &'static str,
    pub test_environment: Option<&'static str>,
    pub provider: Option<&'static str>,
    pub last_verified_ts_ms: Option<u64>,
}

pub fn historical_findings() -> Vec<Capability> {
    use CapabilityStatus::*;
    [
        ("game_detection", NotTested, "Evaluate per selected process", None),
        ("frame_capture", Unavailable, "PresentMon ETW access denied under the tested non-elevated token; game frame coverage unverified", Some("PresentMon 2.3.1 / ETW")),
        ("cpu_ram", Available, "Win32 CPU and RAM APIs worked on two M1.1 targets", Some("Win32 APIs")),
        ("gpu", Limited, "DXGI inventory and NVIDIA/AMD samples observed; provider limitations remain", Some("DXGI / NVML / ADLX")),
        ("network", NotTested, "Network collection has not been tested", None),
        ("launch", NotTested, "Launch and process handoff are scheduled for M3", None),
    ].into_iter().map(|(id, status, reason, provider)| Capability { id, status, reason, evidence_source: "M1.1 feasibility report; historical test environment", test_environment: provider.map(|_| "Windows 11 x64 build 26300; ordinary user"), provider, last_verified_ts_ms: None }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capability_findings_are_independent_and_historical() {
        let findings = historical_findings();
        let json = serde_json::to_value(findings).unwrap();
        assert_eq!(json.as_array().unwrap().len(), 6);
        assert_eq!(json[1]["id"], "frame_capture");
        assert_eq!(json[1]["status"], "unavailable");
        assert_eq!(json[2]["status"], "available");
        assert_eq!(json[3]["status"], "limited");
        assert_eq!(json[4]["status"], "not_tested");
        assert!(
            json[1]["evidence_source"]
                .as_str()
                .unwrap()
                .contains("historical")
        );
    }
}
