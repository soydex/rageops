use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Platform {
    FivemLegacy,
    FivemEnhanced,
    Redm,
    Sixm,
    Unknown,
}

impl Platform {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FivemLegacy => "fivem-legacy",
            Self::FivemEnhanced => "fivem-enhanced",
            Self::Redm => "redm",
            Self::Sixm => "sixm",
            Self::Unknown => "unknown",
        }
    }

    pub fn from_str_lossy(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "fivem-legacy" | "fivem_legacy" | "legacy" | "gta5" => Self::FivemLegacy,
            "fivem-enhanced" | "fivem_enhanced" | "enhanced" | "gen9" => Self::FivemEnhanced,
            "redm" | "rdr3" => Self::Redm,
            "sixm" | "gta6" | "rome" => Self::Sixm,
            _ => Self::Unknown,
        }
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

pub fn classify_server(server_version: &str, vars: &HashMap<String, String>) -> Platform {
    let gamename = vars
        .get("gamename")
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let version_lower = server_version.to_ascii_lowercase();

    if gamename.contains("gta6")
        || gamename.contains("sixm")
        || gamename.contains("rome")
        || version_lower.contains("sixm")
        || version_lower.contains("gta6")
    {
        return Platform::Sixm;
    }

    if gamename == "rdr3" || gamename.contains("redm") {
        return Platform::Redm;
    }

    if gamename == "gta5enhanced" || gamename.contains("enhanced") || gamename.contains("gen9") {
        return Platform::FivemEnhanced;
    }

    if gamename == "gta5" {
        if version_lower.contains("early-access") || version_lower.starts_with("cfx-server") {
            return Platform::FivemEnhanced;
        }
        return Platform::FivemLegacy;
    }

    if version_lower.contains("early-access")
        || version_lower.starts_with("cfx-server")
        || version_lower.contains("enhanced")
        || vars.get("sv_syncTickRate").is_some()
    {
        return Platform::FivemEnhanced;
    }

    if gamename.is_empty() || version_lower.contains("fxserver") {
        return Platform::FivemLegacy;
    }

    Platform::Unknown
}

pub fn is_french_server(hostname: &str, vars: &HashMap<String, String>) -> bool {
    if let Some(locale) = vars.get("locale") {
        let lower = locale.trim().to_ascii_lowercase();
        if lower == "fr"
            || lower.starts_with("fr-")
            || lower.starts_with("fr_")
            || lower.contains("french")
            || lower.contains("franc")
        {
            return true;
        }
    }

    if let Some(tags) = vars.get("tags") {
        for tag in tags.split(',') {
            let t = tag.trim().to_ascii_lowercase();
            if matches!(
                t.as_str(),
                "fr" | "french" | "france" | "francais" | "français" | "qc" | "quebec" | "belgique"
            ) {
                return true;
            }
        }
    }

    let host_upper = hostname.to_ascii_uppercase();
    host_upper.contains("[FR]")
        || host_upper.contains("| FR |")
        || host_upper.contains("(FR)")
        || host_upper.contains("🇫🇷")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_legacy_enhanced_redm_and_sixm() {
        let mut legacy_vars = HashMap::new();
        legacy_vars.insert("gamename".into(), "gta5".into());
        legacy_vars.insert("sv_enforceGameBuild".into(), "3407".into());
        assert_eq!(
            classify_server("FXServer-master SERVER v1.0.0.38435 linux", &legacy_vars),
            Platform::FivemLegacy
        );

        let mut enhanced_vars = HashMap::new();
        enhanced_vars.insert("gamename".into(), "gta5enhanced".into());
        assert_eq!(
            classify_server("FXServer-early-access b182 linux", &enhanced_vars),
            Platform::FivemEnhanced
        );

        let mut redm_vars = HashMap::new();
        redm_vars.insert("gamename".into(), "rdr3".into());
        assert_eq!(classify_server("FXServer", &redm_vars), Platform::Redm);

        let mut sixm_vars = HashMap::new();
        sixm_vars.insert("gamename".into(), "gta6".into());
        assert_eq!(
            classify_server("cfx-server-sixm", &sixm_vars),
            Platform::Sixm
        );
    }

    #[test]
    fn detects_french_servers() {
        let mut vars = HashMap::new();
        vars.insert("locale".into(), "fr-FR".into());
        assert!(is_french_server("My Server", &vars));

        let empty = HashMap::new();
        assert!(is_french_server("[FR] Example Hub", &empty));
        assert!(!is_french_server("[US] Los Santos RP", &empty));
    }
}
