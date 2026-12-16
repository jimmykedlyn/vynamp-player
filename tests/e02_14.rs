//! Coverage checks for TASK-E02-14 acceptance documents against the pin.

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

fn table_rows<'a>(text: &'a str, header: &str) -> Vec<Vec<&'a str>> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == header)
        .unwrap_or_else(|| panic!("missing table header: {header}"));
    let expected = cells(lines[start]).len();
    assert_eq!(
        cells(lines[start + 1]).len(),
        expected,
        "broken separator for {header}"
    );
    let mut rows = Vec::new();
    for line in lines.iter().skip(start + 2) {
        if !line.starts_with('|') {
            break;
        }
        let row = cells(line);
        assert_eq!(
            row.len(),
            expected,
            "row has wrong cell count in {header}: {line}"
        );
        rows.push(row);
    }
    rows
}

/// Every Markdown table row must have the number of cells declared by its header.
#[test]
fn script_table_rows_are_well_formed() {
    let text = doc("docs/e02-14/roteiros-interacao.md");
    let lines: Vec<&str> = text.lines().collect();
    let mut tables = 0;
    for (index, line) in lines.iter().enumerate() {
        if !line.starts_with('|')
            || index + 1 >= lines.len()
            || !lines[index + 1].starts_with("|---")
        {
            continue;
        }
        tables += 1;
        let expected = cells(line).len();
        for row in lines.iter().skip(index + 2) {
            if !row.starts_with('|') {
                break;
            }
            assert_eq!(
                cells(row).len(),
                expected,
                "malformed row in table {line}: {row}"
            );
        }
    }
    assert_eq!(tables, 2, "expected controls and listener-actions tables");
    let inv = json("docs/e02-14/inventario.json");
    let controls = table_rows(
        &text,
        "| Controle/ação | Teclado | Ponteiro | Toque | Estado esperado verificável |",
    );
    for c in inv["controls"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap();
        assert!(
            controls.iter().any(|row| row[0] == id),
            "control {id} must have an exact row"
        );
    }
}

#[test]
fn every_interactive_control_has_concrete_script() {
    let inv = json("docs/e02-14/inventario.json");
    let text = doc("docs/e02-14/roteiros-interacao.md");
    let rows = table_rows(
        &text,
        "| Controle/ação | Teclado | Ponteiro | Toque | Estado esperado verificável |",
    );
    for c in inv["controls"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap();
        let v = rows
            .iter()
            .find(|row| row[0] == id)
            .unwrap_or_else(|| panic!("control {id} missing exact row"));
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
                || kb.contains("digita")
                || kb.contains("Shift"),
            "control {id} keyboard column must cite real navigation: {kb}"
        );
        for (i, col) in [v[2], v[3]].iter().enumerate() {
            assert!(
                col.contains(&format!("`{id}`"))
                    || col.contains("toque")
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
        let state = v[4];
        let has_identifier = state.contains('`')
            || state.contains("aria-")
            || state.contains("data-")
            || state.contains(".value")
            || state.contains(".textContent")
            || state.contains("dialog");
        let has_action = state.contains("pressione ")
            || state.contains("clique em")
            || state.contains("toque em")
            || state.contains("escolher")
            || state.contains("digitar")
            || state.contains("arrastar");
        let has_observable_value = state.contains('=')
            || state.contains("mostra ")
            || state.contains("mostram ")
            || state.contains("recebe ")
            || state.contains("entram em ")
            || state.contains("contém ")
            || state.contains("aumenta ")
            || state.contains("entra na ")
            || state.contains("entra no ")
            || state.contains("ficam ")
            || state.contains("remove ")
            || state.contains("fica ")
            || state.contains("volta")
            || state.contains("vira ");
        assert!(
            has_identifier,
            "control {id} state must identify a concrete target: {state}"
        );
        assert!(
            has_action,
            "control {id} state must name a concrete action: {state}"
        );
        assert!(
            has_observable_value,
            "control {id} state must state an observable value: {state}"
        );
        assert!(!state.contains("conforme inventario") && !state.contains("estado inicial"));
    }
}

#[test]
fn every_storage_key_schema_matches_consumer_contract() {
    let inv = json("docs/e02-14/inventario.json");
    let text = doc("docs/e02-14/preferencias.md");
    let rows = table_rows(
        &text,
        "| Chave | Default literal do consumidor | Tipo | Migração/validação do consumidor |",
    );
    for k in inv["storage_keys"].as_array().unwrap() {
        let key = k.as_str().unwrap();
        let contract = &inv["storage_contracts"][key];
        let row = rows
            .iter()
            .find(|row| row[0].contains(&format!("`{key}`")))
            .unwrap_or_else(|| panic!("key {key} missing schema row"));
        assert_eq!(row.len(), 4);
        let expected_default = contract["default"].as_str().unwrap();
        let documented_default = row[1];
        let default_matches = documented_default.contains(expected_default)
            || (expected_default == "absent" && documented_default.contains("absent"))
            || (expected_default == "empty string" && documented_default.contains("empty string"));
        assert!(
            default_matches,
            "key {key} default does not match consumer contract: {documented_default}"
        );
        assert_eq!(
            row[2],
            contract["type"].as_str().unwrap(),
            "key {key} type mismatch"
        );
        let migration = contract["migration"].as_str().unwrap_or("");
        assert!(
            !migration.is_empty(),
            "key {key} lacks inventory migration contract"
        );
        let marker = migration.split(';').next().unwrap_or("").trim();
        assert!(
            row[3].contains(marker),
            "key {key} migration does not match contract marker {marker}: {}",
            row[3]
        );
        assert!(!row[3].contains("conforme consumidor"));
    }
}

#[test]
fn actions_match_independent_listener_fixture() {
    let inv = json("docs/e02-14/inventario.json");
    let fixture = json("docs/e02-14/actions_fixture.json");
    let text = doc("docs/e02-14/roteiros-interacao.md");
    let rows = table_rows(
        &text,
        "| Ação | Teclado | Ponteiro | Toque | Estado esperado verificável |",
    );
    let controls = inv["controls"].as_array().unwrap();
    let actions = fixture["actions"].as_array().unwrap();
    assert!(actions.len() >= 25, "fixture must catalog listener set");
    for action in actions {
        let id = action["id"].as_str().unwrap();
        let control = action["control"].as_str().unwrap();
        assert!(!action["source"].as_str().unwrap().is_empty());
        assert!(
            controls.iter().any(|c| c["id"] == control),
            "action {id} names unknown control"
        );
        assert!(action["observable"].as_str().unwrap_or("").len() >= 20);
        let row = rows
            .iter()
            .find(|row| row[0] == id)
            .unwrap_or_else(|| panic!("action {id} missing exact row"));
        assert!(
            !row[4].is_empty() && row[4].contains('`'),
            "action {id} lacks concrete observable: {}",
            row[4]
        );
    }
}
