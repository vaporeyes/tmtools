// ABOUTME: On-disk cache of TMX answers, one JSON file per UID lookup and per leaderboard, so reruns ask TMX only for
// ABOUTME: what is new or stale. A found TMX id never expires; "not on TMX" and leaderboards expire after a max age.

use crate::standing::covers;
use crate::tmx::TmxReplay;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub struct Cache {
    dir: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct TrackEntry {
    track_id: Option<u64>,
    fetched_at: u64,
}

#[derive(Serialize, Deserialize)]
struct BoardEntry {
    replays: Vec<TmxReplay>,
    complete: bool,
    fetched_at: u64,
}

impl Cache {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// The user's cache folder for TMX answers
    pub fn default_dir() -> Option<PathBuf> {
        dirs::cache_dir().map(|d| d.join("tmtools").join("tmx"))
    }

    /// Some(the TMX id, or None when it wasn't on TMX) when cached and still usable
    pub fn track(&self, uid: &str, now: u64, max_age: u64) -> Option<Option<u64>> {
        let entry: TrackEntry = read(&self.track_path(uid)?)?;
        (entry.track_id.is_some() || now.saturating_sub(entry.fetched_at) <= max_age).then_some(entry.track_id)
    }

    pub fn put_track(&self, uid: &str, track_id: Option<u64>, now: u64) -> std::io::Result<()> {
        match self.track_path(uid) {
            Some(path) => write(&path, &TrackEntry { track_id, fetched_at: now }),
            None => Ok(()),
        }
    }

    /// A cached leaderboard that is fresh and reaches past `time_ms`
    pub fn board(&self, track_id: u64, time_ms: i32, now: u64, max_age: u64) -> Option<Vec<TmxReplay>> {
        let entry: BoardEntry = read(&self.board_path(track_id))?;
        (now.saturating_sub(entry.fetched_at) <= max_age && covers(&entry.replays, entry.complete, time_ms)).then_some(entry.replays)
    }

    pub fn put_board(&self, track_id: u64, replays: &[TmxReplay], complete: bool, now: u64) -> std::io::Result<()> {
        write(&self.board_path(track_id), &BoardEntry { replays: replays.to_vec(), complete, fetched_at: now })
    }

    /// None for a UID that couldn't be a safe file name, which then simply isn't cached
    fn track_path(&self, uid: &str) -> Option<PathBuf> {
        let safe = !uid.is_empty() && uid.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
        safe.then(|| self.dir.join("tracks").join(format!("{uid}.json")))
    }

    fn board_path(&self, track_id: u64) -> PathBuf {
        self.dir.join("leaderboards").join(format!("{track_id}.json"))
    }
}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn write<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_vec(value)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_cache(name: &str) -> Cache {
        let dir = std::env::temp_dir().join(format!("tmstandings-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Cache::new(dir)
    }

    #[test]
    fn found_ids_never_expire_but_not_found_does() {
        let cache = temp_cache("tracks");
        cache.put_track("found", Some(42), 0).unwrap();
        cache.put_track("missing", None, 0).unwrap();
        assert_eq!(cache.track("found", 1_000_000, 10), Some(Some(42)));
        assert_eq!(cache.track("missing", 10, 10), Some(None));
        assert_eq!(cache.track("missing", 11, 10), None);
        assert_eq!(cache.track("never-asked", 0, 10), None);
    }

    #[test]
    fn unsafe_uids_are_not_cached() {
        let cache = temp_cache("unsafe");
        cache.put_track("../escape", Some(1), 0).unwrap();
        assert_eq!(cache.track("../escape", 0, 10), None);
    }

    #[test]
    fn a_board_is_reused_only_while_fresh_and_far_enough() {
        let cache = temp_cache("boards");
        let replays = [TmxReplay { replay_id: 1, time_ms: 100, ranked: true }, TmxReplay { replay_id: 2, time_ms: 200, ranked: true }];
        cache.put_board(7, &replays, false, 0).unwrap();
        assert_eq!(cache.board(7, 150, 10, 10).as_deref(), Some(&replays[..]));
        assert_eq!(cache.board(7, 150, 11, 10), None, "stale");
        assert_eq!(cache.board(7, 250, 0, 10), None, "doesn't reach this time");
    }
}
