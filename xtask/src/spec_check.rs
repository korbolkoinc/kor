//! `cargo xtask check-spec` — validates the tracked normative specification under
//! `spec/`: required files, UTF-8, RULE-ID uniqueness, retired surface tokens,
//! diagnostic-code registry membership and registry TOML syntax.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Files that must exist for the specification to be complete.
const REQUIRED_FILES: &[&str] = &[
    "spec/README.md",
    "spec/language/lexical.md",
    "spec/language/types.md",
    "spec/language/ownership.md",
    "spec/language/effects.md",
    "spec/language/regions.md",
    "spec/language/control-flow.md",
    "spec/language/concurrency.md",
    "spec/contracts/memory-model.md",
    "spec/contracts/abi.md",
    "spec/contracts/kir.md",
    "spec/contracts/kbc.md",
    "spec/registry/effects.toml",
    "spec/registry/features.toml",
    "spec/registry/intrinsics.toml",
];

/// Retired surface spellings that must not appear in normative language or
/// contract prose. They are recorded only in `spec/registry/features.toml`.
const FORBIDDEN_TOKENS: &[&str] = &[
    "okdefer",
    "open class",
    "C3 mixin",
    "@profile(",
    "! Alloc + Fs",
    "poly<",
];

const REGISTRY_FILES: &[&str] = &[
    "spec/registry/effects.toml",
    "spec/registry/features.toml",
    "spec/registry/intrinsics.toml",
];

const ERROR_REGISTRY: &str = "spec/diagnostics/error-registry.toml";

/// Normative prose directories scanned for rules, retired tokens and codes.
const NORMATIVE_DIRS: &[&str] = &["spec/language", "spec/contracts"];

pub(crate) fn run(root: &Path) -> Result<(), String> {
    let sources = load_normative_sources(root)?;
    check_required_files(root)?;
    let rules = collect_rules(&sources)?;
    check_retired_tokens(&sources)?;
    check_diagnostic_codes(root, &sources)?;
    check_registry_toml(root)?;
    println!(
        "spec verified: {} files, {} unique RULE-IDs",
        sources.len(),
        rules.len()
    );
    Ok(())
}

fn check_required_files(root: &Path) -> Result<(), String> {
    for relative in REQUIRED_FILES {
        let path = root.join(relative);
        if !path.is_file() {
            return Err(format!("missing required specification file: {relative}"));
        }
    }
    Ok(())
}

fn load_normative_sources(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut sources = BTreeMap::new();
    for directory in NORMATIVE_DIRS {
        let path = root.join(directory);
        let entries = fs::read_dir(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let file = entry.path();
            if file.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            let relative = format!(
                "{directory}/{}",
                file.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default()
            );
            let bytes = fs::read(&file)
                .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
            let text =
                String::from_utf8(bytes).map_err(|_| format!("{relative} is not valid UTF-8"))?;
            sources.insert(relative, text);
        }
    }
    Ok(sources)
}

fn collect_rules(sources: &BTreeMap<String, String>) -> Result<BTreeSet<String>, String> {
    let mut seen = BTreeSet::new();
    let mut duplicates = Vec::new();
    for (file, text) in sources {
        let mut count = 0usize;
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("### ") else {
                continue;
            };
            let id = rest
                .split(|character: char| character == '·' || character.is_whitespace())
                .next()
                .unwrap_or_default();
            if !is_rule_id(id) {
                continue;
            }
            count += 1;
            if !seen.insert(id.to_string()) {
                duplicates.push(format!("{id} ({file})"));
            }
        }
        if count == 0 {
            return Err(format!("{file} declares no RULE-ID"));
        }
    }
    if !duplicates.is_empty() {
        return Err(format!("duplicate RULE-IDs: {}", duplicates.join(", ")));
    }
    Ok(seen)
}

fn check_retired_tokens(sources: &BTreeMap<String, String>) -> Result<(), String> {
    let mut hits = Vec::new();
    for (file, text) in sources {
        for token in FORBIDDEN_TOKENS {
            if let Some((line, _)) = text
                .lines()
                .enumerate()
                .find(|(_, content)| content.contains(token))
            {
                hits.push(format!("{file}:{}: {token}", line + 1));
            }
        }
    }
    if hits.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "retired surface tokens in normative prose: {}",
            hits.join(", ")
        ))
    }
}

fn check_diagnostic_codes(root: &Path, sources: &BTreeMap<String, String>) -> Result<(), String> {
    let registered = registered_codes(root)?;
    let mut unknown = BTreeSet::new();
    for text in sources.values() {
        for code in diagnostic_codes(text) {
            if !registered.contains(&code) {
                unknown.insert(code);
            }
        }
    }
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "diagnostic codes not in {ERROR_REGISTRY}: {}",
            unknown.into_iter().collect::<Vec<_>>().join(", ")
        ))
    }
}

fn registered_codes(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join(ERROR_REGISTRY);
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let value: toml::Value = toml::from_str(&text)
        .map_err(|error| format!("{} is not valid TOML: {error}", path.display()))?;
    let mut codes = BTreeSet::new();
    if let Some(entries) = value.get("diag").and_then(toml::Value::as_array) {
        for entry in entries {
            if let Some(code) = entry.get("code").and_then(toml::Value::as_str) {
                codes.insert(code.to_string());
            }
        }
    }
    if codes.is_empty() {
        return Err(format!("{ERROR_REGISTRY} contains no [[diag]] codes"));
    }
    Ok(codes)
}

fn check_registry_toml(root: &Path) -> Result<(), String> {
    for relative in REGISTRY_FILES {
        let path = root.join(relative);
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        toml::from_str::<toml::Value>(&text)
            .map_err(|error| format!("{relative} is not valid TOML: {error}"))?;
    }
    Ok(())
}

/// A RULE-ID is `[A-Z]+-[A-Z0-9]+-[0-9]{3}`.
fn is_rule_id(candidate: &str) -> bool {
    let mut parts = candidate.split('-');
    let (Some(area), Some(topic), Some(number), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    !area.is_empty()
        && area.bytes().all(|byte| byte.is_ascii_uppercase())
        && !topic.is_empty()
        && topic
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
        && number.len() == 3
        && number.bytes().all(|byte| byte.is_ascii_digit())
}

/// Extracts every `E0[0-9]{3}` occurrence (e.g. `E0310`, `E0001`).
fn diagnostic_codes(text: &str) -> BTreeSet<String> {
    let bytes = text.as_bytes();
    let mut codes = BTreeSet::new();
    let mut index = 0usize;
    while index + 4 < bytes.len() {
        let window = &bytes[index..index + 5];
        if window[0] == b'E'
            && window[1] == b'0'
            && window[2..].iter().all(|byte| byte.is_ascii_digit())
        {
            codes.insert(String::from_utf8_lossy(window).into_owned());
            index += 5;
        } else {
            index += 1;
        }
    }
    codes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_id_grammar() {
        assert!(is_rule_id("OWN-EXCLUSIVE-001"));
        assert!(is_rule_id("EFF-REALM-003"));
        assert!(is_rule_id("ABI-VTABLE-002"));
        assert!(!is_rule_id("OWN-EXCLUSIVE-01"));
        assert!(!is_rule_id("own-exclusive-001"));
        assert!(!is_rule_id("OWN-EXCLUSIVE-0001"));
        assert!(!is_rule_id("OWN--001"));
    }

    #[test]
    fn extracts_only_e0_codes() {
        let codes = diagnostic_codes("E0310 ve E0001; K0100, G0101, V0100, E1234 yok.");
        assert!(codes.contains("E0310"));
        assert!(codes.contains("E0001"));
        assert!(!codes.contains("K0100"));
        assert!(!codes.contains("E1234"));
        assert_eq!(codes.len(), 2);
    }
}
