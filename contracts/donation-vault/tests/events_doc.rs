// SPDX-License-Identifier: Apache-2.0
//! Checks that docs/EVENTS.md names every event topic the contracts publish.

use std::fs;
use std::path::{Path, PathBuf};

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Converts a struct name to the snake_case topic the contract macro uses by
/// default (`RegisterEvent` -> `register_event`).
fn default_topic(source: &str, attr_start: usize) -> String {
    let after = &source[attr_start..];
    let after = &after[after
        .find("struct ")
        .expect("contractevent without a struct")..];
    let after = &after["struct ".len()..];
    let name: String = after
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    let chars: Vec<char> = name.chars().collect();
    let mut topic = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            let prev = i.checked_sub(1).map(|p| chars[p]);
            let next = chars.get(i + 1).copied();
            let boundary = prev.is_some_and(|p| p.is_lowercase() || p.is_ascii_digit())
                || (prev.is_some_and(char::is_uppercase) && next.is_some_and(char::is_lowercase));
            if boundary {
                topic.push('_');
            }
            topic.extend(c.to_lowercase());
        } else {
            topic.push(c);
        }
    }
    topic
}

/// Returns the topic names from every `#[contractevent]` attribute in `source`,
/// including bare attributes that rely on the default topic.
fn event_topics(source: &str) -> Vec<String> {
    let mut topics = Vec::new();
    for (idx, _) in source.match_indices("#[contractevent") {
        let rest = &source[idx + "#[contractevent".len()..];
        let explicit = rest
            .starts_with('(')
            .then(|| &rest[..rest.find(")]").unwrap_or(rest.len())])
            .and_then(|attr| attr.find("topics = [").map(|start| (attr, start)));
        match explicit {
            Some((attr, start)) => {
                let list = &attr[start + "topics = [".len()..];
                let list = &list[..list.find(']').unwrap()];
                topics.extend(list.split('"').skip(1).step_by(2).map(str::to_owned));
            }
            None => topics.push(default_topic(source, idx)),
        }
    }
    topics
}

#[test]
fn every_event_topic_is_documented_in_events_md() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let docs = fs::read_to_string(manifest.join("../../docs/EVENTS.md")).unwrap();

    let mut files = Vec::new();
    for entry in fs::read_dir(manifest.join("..")).unwrap() {
        let src = entry.unwrap().path().join("src");
        if src.is_dir() {
            collect_rs_files(&src, &mut files);
        }
    }
    files.sort();

    let mut topics: Vec<String> = files
        .iter()
        .flat_map(|file| event_topics(&fs::read_to_string(file).unwrap()))
        .collect();
    topics.sort();
    topics.dedup();
    assert!(!topics.is_empty(), "no contractevent topics found");

    let missing: Vec<&str> = topics
        .iter()
        .map(String::as_str)
        .filter(|topic| {
            !docs.contains(&format!("`{topic}`")) && !docs.contains(&format!("\"{topic}\""))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "event topics missing from docs/EVENTS.md: {}",
        missing.join(", ")
    );
}
