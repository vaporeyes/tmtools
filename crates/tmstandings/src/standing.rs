// ABOUTME: Where a local time would place on a TMX leaderboard, and whether a fetched leaderboard reaches far enough
// ABOUTME: to tell. Pure functions over replays sorted by time, as TMNF-X returns them.

use crate::tmx::TmxReplay;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    /// 1 for a new record; a time equal to a ranked time places after it, as TMX ranks ties by upload order
    pub place: usize,
    /// The best place held at this exact time, when the time ties a ranked replay (often the same run, uploaded)
    pub tied_place: Option<usize>,
    pub record_ms: Option<i32>,
}

/// Where `time_ms` would place among the ranked replays of a leaderboard sorted by time
pub fn place(board: &[TmxReplay], time_ms: i32) -> Standing {
    let ranked = board.iter().filter(|r| r.ranked);
    let record_ms = ranked.clone().next().map(|r| r.time_ms);
    let faster = ranked.clone().filter(|r| r.time_ms < time_ms).count();
    let tied = ranked.filter(|r| r.time_ms == time_ms).count();
    Standing { place: faster + tied + 1, tied_place: (tied > 0).then_some(faster + 1), record_ms }
}

/// Whether a leaderboard holds every replay at or under `time_ms`: it is complete, or it runs past that time
pub fn covers(board: &[TmxReplay], complete: bool, time_ms: i32) -> bool {
    complete || board.last().is_some_and(|r| r.time_ms > time_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(entries: &[(i32, bool)]) -> Vec<TmxReplay> {
        entries.iter().enumerate().map(|(i, &(time_ms, ranked))| TmxReplay { replay_id: i as u64, time_ms, ranked }).collect()
    }

    #[test]
    fn an_empty_board_is_a_record() {
        assert_eq!(place(&[], 12_000), Standing { place: 1, tied_place: None, record_ms: None });
    }

    #[test]
    fn counts_only_ranked_replays_and_places_ties_after() {
        let b = board(&[(11_650, true), (11_660, true), (11_670, true), (11_670, false), (11_680, true)]);
        assert_eq!(place(&b, 11_600), Standing { place: 1, tied_place: None, record_ms: Some(11_650) });
        assert_eq!(place(&b, 11_670), Standing { place: 4, tied_place: Some(3), record_ms: Some(11_650) });
        assert_eq!(place(&b, 11_675), Standing { place: 4, tied_place: None, record_ms: Some(11_650) });
        assert_eq!(place(&b, 20_000), Standing { place: 5, tied_place: None, record_ms: Some(11_650) });
    }

    #[test]
    fn a_tie_with_several_ranked_replays_names_the_best_of_them() {
        let b = board(&[(11_000, true), (11_730, true), (11_730, true), (11_730, true), (11_740, true)]);
        assert_eq!(place(&b, 11_730), Standing { place: 5, tied_place: Some(2), record_ms: Some(11_000) });
        assert_eq!(place(&b, 11_000).tied_place, Some(1), "matching the record");
    }

    #[test]
    fn the_record_skips_unranked_replays() {
        assert_eq!(place(&board(&[(10_000, false), (11_000, true)]), 10_500).record_ms, Some(11_000));
    }

    #[test]
    fn covers_only_past_the_time_or_when_complete() {
        let b = board(&[(100, true), (200, true)]);
        assert!(covers(&b, false, 150));
        assert!(!covers(&b, false, 200), "a tie at the last entry could continue on the next page");
        assert!(covers(&b, true, 500));
        assert!(!covers(&[], false, 100));
        assert!(covers(&[], true, 100));
    }
}
