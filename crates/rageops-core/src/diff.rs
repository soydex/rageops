use crate::models::{NativeChangeKind, NativeDiff, NativeEntry, NativeParam};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::collections::{BTreeMap, btree_map::Entry};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum NativeParseError {
    #[error("invalid natives JSON payload: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Deserialize)]
struct RawNativeParam {
    name: Option<String>,
    #[serde(rename = "type")]
    param_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawNative {
    name: Option<String>,
    params: Option<Vec<RawNativeParam>>,
    results: Option<String>,
    return_type: Option<String>,
    apiset: Option<String>,
    description: Option<String>,
    comment: Option<String>,
}

pub type NativeCatalog = BTreeMap<String, NativeEntry>;

pub fn parse_natives_json(raw: &str) -> Result<NativeCatalog, NativeParseError> {
    let parsed: BTreeMap<String, BTreeMap<String, RawNative>> = serde_json::from_str(raw)?;
    let mut catalog = NativeCatalog::new();

    for (namespace, entries) in parsed {
        for (hash, item) in entries {
            let normalized_hash = hash.trim().to_ascii_uppercase();
            let slot = catalog.entry(format!("{namespace}::{normalized_hash}"));
            if item.name.is_none() && matches!(slot, Entry::Occupied(_)) {
                continue;
            }
            let name = item
                .name
                .unwrap_or_else(|| format!("N_{}", normalized_hash.trim_start_matches("0X")));
            let params = item
                .params
                .unwrap_or_default()
                .into_iter()
                .map(|p| NativeParam {
                    name: p.name.unwrap_or_else(|| "arg".to_string()),
                    param_type: p.param_type.unwrap_or_else(|| "any".to_string()),
                })
                .collect();
            let return_type = item
                .results
                .or(item.return_type)
                .unwrap_or_else(|| "void".to_string());
            let description = item.description.or(item.comment);

            slot.insert_entry(NativeEntry {
                namespace: namespace.clone(),
                hash: normalized_hash,
                name,
                params,
                return_type,
                api_set: item.apiset,
                description,
            });
        }
    }

    Ok(catalog)
}

pub fn diff_catalogs(
    source: &str,
    snapshot_id: &str,
    previous: &NativeCatalog,
    current: &NativeCatalog,
    detected_at: DateTime<Utc>,
) -> Vec<NativeDiff> {
    let mut diffs = Vec::new();

    for (key, cur) in current {
        match previous.get(key) {
            None => diffs.push(NativeDiff {
                source: source.to_string(),
                snapshot_id: snapshot_id.to_string(),
                namespace: cur.namespace.clone(),
                hash: cur.hash.clone(),
                kind: NativeChangeKind::Added,
                old_name: None,
                new_name: Some(cur.name.clone()),
                old_signature: None,
                new_signature: Some(cur.signature()),
                detected_at,
            }),
            Some(prev) => {
                if prev.name != cur.name {
                    diffs.push(NativeDiff {
                        source: source.to_string(),
                        snapshot_id: snapshot_id.to_string(),
                        namespace: cur.namespace.clone(),
                        hash: cur.hash.clone(),
                        kind: NativeChangeKind::Renamed,
                        old_name: Some(prev.name.clone()),
                        new_name: Some(cur.name.clone()),
                        old_signature: Some(prev.signature()),
                        new_signature: Some(cur.signature()),
                        detected_at,
                    });
                } else if prev.params != cur.params || prev.return_type != cur.return_type {
                    diffs.push(NativeDiff {
                        source: source.to_string(),
                        snapshot_id: snapshot_id.to_string(),
                        namespace: cur.namespace.clone(),
                        hash: cur.hash.clone(),
                        kind: NativeChangeKind::SignatureChanged,
                        old_name: Some(prev.name.clone()),
                        new_name: Some(cur.name.clone()),
                        old_signature: Some(prev.signature()),
                        new_signature: Some(cur.signature()),
                        detected_at,
                    });
                }
            }
        }
    }

    for (key, prev) in previous {
        if !current.contains_key(key) {
            diffs.push(NativeDiff {
                source: source.to_string(),
                snapshot_id: snapshot_id.to_string(),
                namespace: prev.namespace.clone(),
                hash: prev.hash.clone(),
                kind: NativeChangeKind::Removed,
                old_name: Some(prev.name.clone()),
                new_name: None,
                old_signature: Some(prev.signature()),
                new_signature: None,
                detected_at,
            });
        }
    }

    diffs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_differing_only_by_case_resolve_to_the_named_entry() {
        let named_lower = r#"{"CUTSCENE": {
            "0xABCD": {"results": "void"},
            "0xabcd": {"name": "NAMED", "results": "BOOL"}
        }}"#;
        let named_upper = r#"{"CUTSCENE": {
            "0xABCD": {"name": "NAMED", "results": "BOOL"},
            "0xabcd": {"results": "void"}
        }}"#;

        for raw in [named_lower, named_upper] {
            let catalog = parse_natives_json(raw).unwrap();
            assert_eq!(catalog.len(), 1);
            assert_eq!(catalog["CUTSCENE::0XABCD"].name, "NAMED");
        }
    }

    #[test]
    fn parses_and_diffs_natives_accurately() {
        let old_json = r#"{
            "CFX": {
                "0x1": {
                    "name": "GET_PLAYERS",
                    "params": [],
                    "results": "object"
                },
                "0x2": {
                    "name": "OLD_NATIVE",
                    "params": [{"name": "a", "type": "int"}],
                    "results": "void"
                },
                "0x3": {
                    "name": "SET_SYNC_TICK_RATE",
                    "params": [{"name": "rate", "type": "int"}],
                    "results": "void"
                }
            }
        }"#;

        let new_json = r#"{
            "CFX": {
                "0x1": {
                    "name": "GET_ACTIVE_PLAYERS",
                    "params": [],
                    "results": "object"
                },
                "0x3": {
                    "name": "SET_SYNC_TICK_RATE",
                    "params": [{"name": "rate", "type": "int"}, {"name": "strict", "type": "BOOL"}],
                    "results": "BOOL"
                },
                "0x4": {
                    "name": "GET_LEONIDA_ZONE",
                    "params": [{"name": "x", "type": "float"}],
                    "results": "char*"
                }
            }
        }"#;

        let prev = parse_natives_json(old_json).unwrap();
        let curr = parse_natives_json(new_json).unwrap();
        let diffs = diff_catalogs("cfx", "snap-2", &prev, &curr, Utc::now());

        assert_eq!(diffs.len(), 4);
        assert!(
            diffs
                .iter()
                .any(|d| d.kind == NativeChangeKind::Added && d.hash == "0X4")
        );
        assert!(
            diffs
                .iter()
                .any(|d| d.kind == NativeChangeKind::Removed && d.hash == "0X2")
        );
        assert!(
            diffs
                .iter()
                .any(|d| d.kind == NativeChangeKind::Renamed && d.hash == "0X1")
        );
        assert!(
            diffs
                .iter()
                .any(|d| d.kind == NativeChangeKind::SignatureChanged && d.hash == "0X3")
        );
    }
}
