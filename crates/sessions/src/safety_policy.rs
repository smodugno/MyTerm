// Production safety policy (SAFE-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    Prod,
    Staging,
    Lab,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafetyDefault {
    MultiLinePasteConfirmed,
    RightClickPasteOff,
    NoAutoReconnect,
    NoAutoConnectOnRestore,
    CloseConfirmsHostName,
    SaveDeleteOverwriteChmodConfirm,
    HostKeyFirstUseNoDefault,
}

#[derive(Debug, Clone)]
pub struct PolicyScope {
    pub tags: Vec<String>,
    pub hostname: String,
    pub folder: String,
}

pub fn classify_band(scope: &PolicyScope) -> Band {
    let t = scope
        .tags
        .iter()
        .map(|s| s.to_lowercase())
        .collect::<Vec<_>>();
    if t.iter().any(|s| s == "prod" || s == "production") {
        Band::Prod
    } else if t.iter().any(|s| s == "staging" || s == "stage") {
        Band::Staging
    } else if t.iter().any(|s| s == "lab" || s == "dev" || s == "test") {
        Band::Lab
    } else {
        Band::None
    }
}

pub fn is_prod(scope: &PolicyScope) -> bool {
    classify_band(scope) == Band::Prod
}

pub fn defaults_for(scope: &PolicyScope) -> Vec<SafetyDefault> {
    if is_prod(scope) {
        vec![
            SafetyDefault::MultiLinePasteConfirmed,
            SafetyDefault::RightClickPasteOff,
            SafetyDefault::NoAutoReconnect,
            SafetyDefault::NoAutoConnectOnRestore,
            SafetyDefault::CloseConfirmsHostName,
            SafetyDefault::SaveDeleteOverwriteChmodConfirm,
            SafetyDefault::HostKeyFirstUseNoDefault,
        ]
    } else {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scope(tags: &[&str]) -> PolicyScope {
        PolicyScope {
            tags: tags.iter().map(|s| s.to_string()).collect(),
            hostname: "host".into(),
            folder: "f".into(),
        }
    }
    #[test]
    fn prod_classifies_prod() {
        assert_eq!(classify_band(&scope(&["prod"])), Band::Prod);
    }
    #[test]
    fn staging_classifies_staging() {
        assert_eq!(classify_band(&scope(&["staging"])), Band::Staging);
    }
    #[test]
    fn lab_classifies_lab() {
        assert_eq!(classify_band(&scope(&["lab"])), Band::Lab);
    }
    #[test]
    fn none_otherwise() {
        assert_eq!(classify_band(&scope(&["dev2"])), Band::None);
    }
    #[test]
    fn prod_has_all_defaults() {
        assert_eq!(defaults_for(&scope(&["prod"])).len(), 7);
    }
    #[test]
    fn nonprod_empty() {
        assert!(defaults_for(&scope(&["lab"])).is_empty());
    }
}
