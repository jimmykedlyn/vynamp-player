//! Coverage checks for TASK-E02-14 interaction and preference documents.

use serde_json::Value;
use std::fs;
use std::path::Path;

fn read_json(path: &str) -> Value {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let text = fs::read_to_string(&full)
        .unwrap_or_else(|error| panic!("file {} must be readable: {error}", full.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("file {} must be valid JSON: {error}", full.display()))
}

fn read_doc(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full)
        .unwrap_or_else(|error| panic!("document {} must be readable: {error}", full.display()))
}

#[test]
fn every_mvp_control_and_action_has_three_interaction_scripts() {
    let inventory = read_json("docs/e02-14/inventario.json");
    let scripts = read_doc("docs/e02-14/roteiros-interacao.md");

    for item in inventory["controls"].as_array().expect("controls array") {
        let id = item["id"].as_str().expect("control id");
        assert!(
            scripts.contains(&format!("| {id} |")),
            "missing control script: {id}"
        );
    }
    for item in inventory["actions"].as_array().expect("actions array") {
        let id = item["id"].as_str().expect("action id");
        assert!(
            scripts.contains(&format!("| {id} |")),
            "missing action script: {id}"
        );
    }
    for modality in ["Teclado", "Ponteiro", "Toque"] {
        assert!(
            scripts.contains(modality),
            "missing interaction modality: {modality}"
        );
    }
}

#[test]
fn every_storage_key_has_preference_schema() {
    let inventory = read_json("docs/e02-14/inventario.json");
    let schema = read_doc("docs/e02-14/preferencias.md");

    for key in inventory["storage_keys"]
        .as_array()
        .expect("storage_keys array")
    {
        let key = key.as_str().expect("storage key");
        assert!(schema.contains(key), "missing preference schema key: {key}");
    }
    for field in ["Default", "Tipo", "Migração"] {
        assert!(
            schema.contains(field),
            "missing preference schema column: {field}"
        );
    }
}
