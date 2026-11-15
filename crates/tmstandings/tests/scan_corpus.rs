// ABOUTME: Scans the fuzz corpus of real replays as a stand-in for a user's replay folder and checks the best-run
// ABOUTME: invariants: one row per map UID, a positive time, and the fastest finished run for that map.

use std::collections::HashSet;
use std::path::Path;
use tmstandings::scan::scan;

#[test]
fn keeps_one_fastest_run_per_map() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fuzz/corpus/parse_replay");
    let scanned = scan(&dir).unwrap();
    assert!(scanned.bests.len() > 1, "the corpus holds replays of several maps");
    assert!(scanned.skipped.len() < scanned.replays);

    let uids: HashSet<_> = scanned.bests.iter().map(|b| &b.uid).collect();
    assert_eq!(uids.len(), scanned.bests.len());

    for best in &scanned.bests {
        assert!(best.time_ms > 0);
        let replay = tmreplay::parse_replay(&std::fs::read(&best.path).unwrap()).unwrap();
        assert_eq!(replay.map.uid.as_deref(), Some(best.uid.as_str()));
        assert!(replay.ghosts.iter().any(|g| g.race_time_ms == Some(best.time_ms)));
    }
}
