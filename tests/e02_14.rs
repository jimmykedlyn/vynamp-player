//! Coverage checks for TASK-E02-14 acceptance documents.
//!
//! The tests parse the delivered Markdown tables cell by cell and confront
//! them with the MVP inventory extracted from pin `0d9860b9`.

use serde_json::Value;
use std::fs;
use std::path::Path;

fn json(path: &str) -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let text = fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("parse {path}: {e}"))
}
fn doc(path: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(p).unwrap_or_else(|e| panic!("read {path}: {e}"))
}
fn cells(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

#[test]
fn every_interactive_control_has_complete_script() {
    let inv = json("docs/e02-14/inventario.json");
    let text = doc("docs/e02-14/roteiros-interacao.md");
    for c in inv["controls"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap();
        let row = text
            .lines()
            .find(|l| l.starts_with(&format!("| {id} |")))
            .unwrap_or("");
        let v = cells(row);
        assert_eq!(v.len(), 5, "control {id} must have 5 cells");
        for (i, cell) in v.iter().enumerate().skip(1) {
            assert!(
                !cell.is_empty() && !cell.contains("TODO"),
                "control {id} cell {i} incomplete"
            );
        }
    }
}

#[test]
fn every_storage_key_has_four_field_schema() {
    let inv = json("docs/e02-14/inventario.json");
    let text = doc("docs/e02-14/preferencias.md");
    for k in inv["storage_keys"].as_array().unwrap() {
        let key = k.as_str().unwrap();
        let row = text
            .lines()
            .find(|l| l.contains(&format!("`{key}`")))
            .unwrap_or("");
        let v = cells(row);
        assert_eq!(v.len(), 4, "key {key} must have key/default/type/migration");
        for (i, cell) in v.iter().enumerate() {
            assert!(!cell.is_empty(), "key {key} cell {i} empty");
        }
    }
}

#[test]
fn actions_are_independent_and_covered() {
    let inv = json("docs/e02-14/inventario.json");
    let text = doc("docs/e02-14/roteiros-interacao.md");
    let controls = inv["controls"].as_array().unwrap();
    let actions = inv["actions"].as_array().unwrap();
    assert!(!actions.is_empty());
    for a in actions {
        let id = a["id"].as_str().unwrap();
        let source = a["source"].as_str().unwrap();
        let control = a["control"].as_str().unwrap();
        assert!(!source.is_empty(), "action {id} must cite its source");
        assert!(
            controls.iter().any(|c| c["id"] == control),
            "action {id} relation must name a control"
        );
        assert!(
            text.lines().any(|l| l.starts_with(&format!("| {id} |"))),
            "action {id} missing script"
        );
    }
    assert!(
        actions.iter().any(|a| a["id"] != "play"),
        "actions must come from independent listener inventory"
    );
}
