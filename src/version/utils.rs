use std::collections::HashMap;

use node_semver::Version;

use crate::version::provider::DEFAULT_VERSION;

pub fn select_version(versions: Vec<String>) -> String {
    let tuple_versions_to_string: Vec<(Version, String)> = versions
        .iter()
        .map(|s| (Version::parse(s).unwrap(), s.to_owned()))
        .collect();
    let versions_to_string: HashMap<Version, String> =
        tuple_versions_to_string.into_iter().collect();

    let mut sortables: Vec<Version> = versions_to_string.clone().into_keys().collect();
    sortables.sort();

    if let Some(version) = sortables.last() {
        if let Some(str_version) = versions_to_string.get(version) {
            return str_version.to_string();
        }
    }
    DEFAULT_VERSION.to_string()
}

#[cfg(test)]
mod tests {
    use super::select_version;

    #[test]
    fn test_selection_version() {
        let versions = vec![
            "101.23072.0021".to_string(),
            "101.98.89".to_string(),
            "101.25012.0000".to_string(),
            "101.24022.001".to_string(),
        ];
        assert_eq!(select_version(versions), "101.25012.0000")
    }
}
