// ABOUTME: Walks a folder of replays (recursively) and keeps the fastest finished run per map UID with its checkpoints.
// ABOUTME: Files that can't be read or parsed, or hold no finished run, are listed as skipped rather than stopping the scan.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The fastest finished run found for one map
#[derive(Debug, Clone, PartialEq)]
pub struct LocalBest {
    pub uid: String,
    pub map_name: String,
    pub player: String,
    pub time_ms: i32,
    /// Checkpoint times in order, as the replay records them
    pub checkpoints: Vec<i32>,
    pub path: PathBuf,
}

#[derive(Debug, Default)]
pub struct Scan {
    /// One per map UID, sorted by map name
    pub bests: Vec<LocalBest>,
    pub skipped: Vec<(PathBuf, String)>,
    pub replays: usize,
}

pub fn scan(dir: &Path) -> std::io::Result<Scan> {
    let mut paths = Vec::new();
    collect(dir, &mut paths)?;
    paths.sort();
    let mut bests = BTreeMap::new();
    let mut skipped = Vec::new();
    for path in &paths {
        let parsed = std::fs::read(path).map_err(|e| e.to_string()).and_then(|b| tmreplay::parse_replay(&b).map_err(|e| e.to_string()));
        match parsed {
            Ok(replay) => {
                let found = runs(&replay, path);
                if found.is_empty() {
                    skipped.push((path.clone(), "no finished run on a map with a UID".to_owned()));
                }
                found.into_iter().for_each(|run| keep_best(&mut bests, run));
            }
            Err(e) => skipped.push((path.clone(), e)),
        }
    }
    let mut bests: Vec<LocalBest> = bests.into_values().collect();
    bests.sort_by_cached_key(|b| (b.map_name.to_lowercase(), b.uid.clone()));
    Ok(Scan { bests, skipped, replays: paths.len() })
}

fn collect(dir: &Path, paths: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, paths)?;
        } else if path.to_string_lossy().to_lowercase().ends_with(".replay.gbx") {
            paths.push(path);
        }
    }
    Ok(())
}

/// Every finished run in a replay, as candidates for its map's best
fn runs(replay: &tmreplay::Replay, path: &Path) -> Vec<LocalBest> {
    let Some(uid) = replay.map.uid.as_deref().filter(|u| !u.is_empty()) else { return Vec::new() };
    let map_name = replay.map.name.as_deref().map(|n| tmreplay::strip_formatting(n).trim().to_owned()).unwrap_or_default();
    replay
        .ghosts
        .iter()
        .filter_map(|ghost| {
            let time_ms = ghost.race_time_ms.filter(|&t| t > 0)?;
            Some(LocalBest {
                uid: uid.to_owned(),
                map_name: map_name.clone(),
                player: ghost.display_name(),
                time_ms,
                checkpoints: ghost.checkpoints.iter().filter_map(|c| c.time_ms).collect(),
                path: path.to_owned(),
            })
        })
        .collect()
}

/// Keeps the faster run per UID; on a tie the one seen first stays
fn keep_best(bests: &mut BTreeMap<String, LocalBest>, run: LocalBest) {
    match bests.get(&run.uid) {
        Some(best) if best.time_ms <= run.time_ms => {}
        _ => {
            bests.insert(run.uid.clone(), run);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(uid: &str, time_ms: i32, file: &str) -> LocalBest {
        LocalBest { uid: uid.into(), map_name: "m".into(), player: "p".into(), time_ms, checkpoints: vec![], path: file.into() }
    }

    #[test]
    fn keeps_the_fastest_run_per_uid_and_the_first_on_a_tie() {
        let mut bests = BTreeMap::new();
        for r in [run("a", 900, "1"), run("a", 800, "2"), run("a", 800, "3"), run("a", 850, "4"), run("b", 500, "5")] {
            keep_best(&mut bests, r);
        }
        assert_eq!(bests["a"].path, PathBuf::from("2"));
        assert_eq!(bests["b"].time_ms, 500);
    }
}
