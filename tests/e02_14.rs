//! Coverage checks for TASK-E02-14 acceptance documents against the pin.
//!
//! Tests parse the delivered Markdown tables cell by cell, require concrete
//! observable state per row and confront scripts/schema with the MVP
//! inventory and listener fixture extracted from pin `0d9860b9`.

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
/// Every control row must parse as a 5-cell table row: structural guard.
#[test]
fn script_table_rows_are_well_formed() {
    let inv = json("docs/e02-14/inventario.json");
    let text = doc("docs/e02-14/roteiros-interacao.md");
    let lines: Vec<&str> = text.lines().collect();
    let rows: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.starts_with("| "))
        .collect();
    for c in inv["controls"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap();
        let row = rows.iter().find(|l| cells(l).first() == Some(&id));
        let row = row.unwrap_or_else(|| panic!("control {id} must have a table row"));
        assert_eq!(
            cells(row).len(),
            5,
            "control {id} row is broken Markdown (must be 5 cells)"
        );
    }
}

#[test]
fn every_interactive_control_has_concrete_script() {
    let inv = json("docs/e02-14/inventario.json");
    let text = doc("docs/e02-14/roteiros-interacao.md");
    let lines: Vec<&str> = text.lines().collect();
    for c in inv["controls"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap();
        let row = lines
            .iter()
            .find(|l| l.starts_with(&format!("| {id} |")))
            .unwrap_or_else(|| panic!("control {id} missing row"));
        let v = cells(row);
        assert_eq!(v.len(), 5, "control {id} must have 5 cells");
        // Keyboard column must cite a real handler: Tab, a key, shortcut or native widget nav.
        let kb = v[1];
        assert!(
            kb.contains("Tab")
                || kb.contains("Arrow")
                || kb.contains("Home")
                || kb.contains("End")
                || kb.contains("Escape")
                || kb.contains("Esc")
                || kb.contains("Space")
                || kb.contains("Enter")
                || kb.contains("Ctrl")
                || kb.contains("Alt")
                || kb.contains("M ")
                || kb.contains("teclado virtual")
                || kb.contains("digita")
                || kb.contains("Shift"),
            "control {id} keyboard column must cite real navigation: {kb}"
        );
        // Pointer and touch columns must name the control or a concrete gesture.
        for (i, col) in [v[2], v[3]].iter().enumerate() {
            assert!(
                col.contains(&format!("`{id}`"))
                    || col.contains("toque")
                    || col.contains("teclado virtual")
                    || col.contains("seletor")
                    || col.contains("digitar")
                    || col.contains("preencher")
                    || col.contains("clique")
                    || col.contains("arraste")
                    || col.contains("seleção")
                    || col.contains("Seleção"),
                "control {id} col {i} must name control or gesture: {col}"
            );
        }
        // Expected state must be an observation: cite an id, attribute, text or dialog.
        let st = v[4];
        assert!(
            (st.contains("`") && st != "`")
                || st.contains("aria-")
                || st.contains("foco")
                || st.contains("diálogo")
                || st.contains("texto")
                || st.contains("mostra")
                || st.contains("exibid")
                || st.contains("vira")
                || st.contains("abre")
                || st.contains("fecha")
                || st.contains("Volta")
                || st.contains("volta")
                || st.contains("status"),
            "control {id} expected state must cite observable: {st}"
        );
        // No generic placeholder phrasing accepted.
        assert!(
            !st.contains("é atualizado") && !st.contains("conforme semântica nativa"),
            "control {id} expected state is a generic placeholder: {st}"
        );
        assert!(
            !kb.contains("semântica nativa") && !kb.contains("foco inicial ausente"),
            "control {id} keyboard script is a generic placeholder: {kb}"
        );
    }
}

#[test]
fn every_storage_key_schema_matches_consumer_contract() {
    let inv = json("docs/e02-14/inventario.json");
    let text = doc("docs/e02-14/preferencias.md");
    let lines: Vec<&str> = text.lines().collect();
    for k in inv["storage_keys"].as_array().unwrap() {
        let key = k.as_str().unwrap();
        let contract = &inv["storage_contracts"][key];
        assert!(
            contract.is_object(),
            "key {key} must declare its consumer contract in inventory"
        );
        let row = lines
            .iter()
            .find(|l| l.contains(&format!("`{key}`")))
            .unwrap_or_else(|| panic!("key {key} missing schema row"));
        let v = cells(row);
        assert_eq!(v.len(), 4, "key {key} must have 4 cells");
        // Default cell must be a literal value, JSON, `null`, or justified opaque blob.
        let default = v[1];
        let opaque = default.starts_with("blob opaco");
        let literal = default.starts_with("`")
            || default.starts_with("ausente")
            || default.starts_with("lista literal");
        assert!(
            literal || opaque,
            "key {key} default must be literal JSON/value or justified opaque blob: {default}"
        );
        if opaque {
            assert!(
                default.contains("pin") || default.contains("justificativa"),
                "key {key} opaque blob must cite pin justification: {default}"
            );
        }
        // Type and migration must mirror the inventory contract, not free text.
        let tipo = v[2];
        let inv_type = contract["type"].as_str().unwrap_or("");
        assert!(
            tipo.contains(inv_type.split_whitespace().next().unwrap_or("")),
            "key {key} type {tipo} must match inventory contract type {inv_type}"
        );
        let mig = v[3];
        assert!(
            mig.len() >= 15,
            "key {key} migration must be a real rule, not a stub: {mig}"
        );
        assert!(
            !mig.contains("conforme consumidor") && !default.contains("conforme consumidor"),
            "key {key} schema uses generic placeholder"
        );
    }
}

#[test]
fn actions_match_independent_listener_fixture() {
    let inv = json("docs/e02-14/inventario.json");
    let fixture = json("docs/e02-14/actions_fixture.json");
    let text = doc("docs/e02-14/roteiros-interacao.md");
    let lines: Vec<&str> = text.lines().collect();
    let controls = inv["controls"].as_array().unwrap();
    let actions = fixture["actions"].as_array().unwrap();
    assert!(
        actions.len() >= 25,
        "fixture must catalog the MVP listener set, got {}",
        actions.len()
    );
    for a in actions {
        let id = a["id"].as_str().unwrap();
        let source = a["source"].as_str().unwrap();
        let control = a["control"].as_str().unwrap();
        let observable = a["observable"].as_str().unwrap_or("");
        assert!(!source.is_empty(), "action {id} must cite its source file");
        assert!(
            controls.iter().any(|c| c["id"] == control),
            "action {id} relation must name a real control: {control}"
        );
        assert!(
            observable.len() >= 20,
            "action {id} must state concrete observable: {observable}"
        );
        // Exact ID column match in the actions table.
        let row = lines.iter().find(|l| cells(l).first() == Some(&id));
        let row = row.unwrap_or_else(|| panic!("action {id} missing exact table row"));
        let v = cells(row);
        assert_eq!(v.len(), 5, "action {id} row must have 5 cells");
        assert!(!v[4].is_empty(), "action {id} expected state empty");
        assert!(
            !v[4].contains("atualizado") || v[4].contains("`"),
            "action {id} expected state must cite observable target: {}",
            v[4]
        );
    }
    assert!(
        actions.iter().any(|a| a["id"] != "play-toggle"),
        "fixture must come from independent listener inventory, not one handler"
    );
}
