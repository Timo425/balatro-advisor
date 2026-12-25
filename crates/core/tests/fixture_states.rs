//! What every fixture's state must hold whatever its advice: a state is stored as the program that
//! captured it read the save, so one captured before a reader's fix keeps the old misreading, and
//! no other test says so. Skipped without the fixtures' folder (tests/fixtures/private/).

use balatro_advisor::{data::GameData, save::RunState};

/// `bosses_used` counts bosses: a state captured from a bot's save before its reader knew
/// Steamodded's nested table (`save.rs` `bosses_used`) names `boss`, `small` and `big` instead, and
/// one captured before the field was there names nothing: every boss the run met then reads as still
/// to come
#[test]
fn a_fixtures_bosses_used_names_bosses() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/private");
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let data = GameData::bundled();
    let mut wrong = vec![];
    for f in entries.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")) {
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        let run: RunState = serde_json::from_value(v["state"].clone()).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        let name = f.file_stem().unwrap().to_string_lossy().to_string();
        if run.bosses_used.is_empty() {
            wrong.push(format!("{name}: none listed"));
        }
        wrong.extend(run.bosses_used.iter().filter(|(k, _)| !data.blind(k).is_some_and(|b| b.boss.is_object())).map(|(k, _)| format!("{name}: {k}")));
    }
    assert!(wrong.is_empty(), "`bosses_used` read wrongly (a fixture from the repo: tools/pull-fixtures.sh; your own: capture it again with today's program): {wrong:?}");
}
