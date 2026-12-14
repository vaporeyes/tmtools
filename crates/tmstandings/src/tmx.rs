// ABOUTME: A small, polite TMNF-X API client: looks up track ids by map UID in batches and pages a track's leaderboard
// ABOUTME: only as far as a given time, one request at a time with a pause between them and an identifying User-Agent.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const API: &str = "https://tmnf.exchange/api";
const USER_AGENT: &str = concat!("tmtools-tmstandings/", env!("CARGO_PKG_VERSION"));
const PAUSE: Duration = Duration::from_secs(1);
const UID_BATCH: usize = 50;
const PAGE: usize = 100;
const RETRIES: usize = 2;
const BACKOFF: [Duration; RETRIES] = [Duration::from_secs(5), Duration::from_secs(15)];
const MAX_WAIT: Duration = Duration::from_secs(120);
const STOP_AFTER: usize = 3;

/// A request that failed: the message to show, the HTTP status if TMX answered, and its Retry-After header
struct Failure {
    message: String,
    status: Option<u16>,
    retry_after: Option<String>,
}

/// One leaderboard entry; `ranked` is false for replays TMX doesn't count, such as a player's slower runs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TmxReplay {
    pub replay_id: u64,
    pub time_ms: i32,
    pub ranked: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Page<T> {
    more: bool,
    results: Vec<T>,
}

#[derive(Deserialize)]
struct TrackRow {
    #[serde(rename = "TrackId")]
    track_id: u64,
    #[serde(rename = "UId")]
    uid: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ReplayRow {
    replay_id: u64,
    replay_time: i32,
    position: Option<u32>,
}

/// UID to TMX id from a tracks search, and whether more results follow; when a UID was uploaded more than once, the
/// first upload wins
pub fn parse_tracks(text: &str) -> Result<(HashMap<String, u64>, bool), String> {
    let page: Page<TrackRow> = serde_json::from_str(text).map_err(|e| format!("TMX's track list isn't readable: {e}"))?;
    let mut ids = HashMap::new();
    for row in page.results {
        ids.entry(row.uid).and_modify(|id: &mut u64| *id = (*id).min(row.track_id)).or_insert(row.track_id);
    }
    Ok((ids, page.more))
}

/// TMX ids for `batch`, asking with `fetch` again for the UIDs a full page cut off (a UID uploaded more than once
/// takes more than one row), so a UID missing from the result really isn't on TMX
fn track_ids_by(batch: &[&str], mut fetch: impl FnMut(&[&str]) -> Result<String, String>) -> Result<HashMap<String, u64>, String> {
    let mut ids: HashMap<String, u64> = HashMap::new();
    let mut wanted = batch.to_vec();
    while !wanted.is_empty() {
        let (found, more) = parse_tracks(&fetch(&wanted)?)?;
        let asked = wanted.len();
        wanted.retain(|uid| !found.contains_key(*uid));
        for (uid, id) in found {
            ids.entry(uid).and_modify(|old| *old = (*old).min(id)).or_insert(id);
        }
        if !more {
            break;
        }
        if wanted.len() == asked {
            return Err("TMX's track list is cut off before the tracks asked for".to_owned());
        }
    }
    Ok(ids)
}

/// One page of a leaderboard, and whether more follow
pub fn parse_replays(text: &str) -> Result<(Vec<TmxReplay>, bool), String> {
    let page: Page<ReplayRow> = serde_json::from_str(text).map_err(|e| format!("TMX's replay list isn't readable: {e}"))?;
    let replays = page.results.into_iter().map(|r| TmxReplay { replay_id: r.replay_id, time_ms: r.replay_time, ranked: r.position.is_some() }).collect();
    Ok((replays, page.more))
}

/// How long to wait before retrying a failed request, or None to give up. Connection errors (no status), 429, and
/// 5xx are retried `RETRIES` times; a Retry-After in seconds is honored up to `MAX_WAIT`, else the wait grows.
pub fn retry_wait(status: Option<u16>, retry_after: Option<&str>, attempt: usize) -> Option<Duration> {
    let transient = matches!(status, None | Some(429) | Some(500..=599));
    if !transient || attempt >= RETRIES {
        return None;
    }
    let asked = retry_after.and_then(|s| s.trim().parse::<u64>().ok()).map(Duration::from_secs);
    Some(asked.unwrap_or(BACKOFF[attempt]).min(MAX_WAIT))
}

/// Stops a run once TMX keeps failing: after `STOP_AFTER` requests in a row fail, each with its retries spent
#[derive(Debug, Default)]
pub struct Breaker {
    in_a_row: usize,
    last_error: Option<String>,
}

impl Breaker {
    /// Notes how a request went and passes its result through
    pub fn record<T>(&mut self, result: Result<T, String>) -> Result<T, String> {
        match &result {
            Ok(_) => self.in_a_row = 0,
            Err(e) => {
                self.in_a_row += 1;
                self.last_error = Some(e.clone());
            }
        }
        result
    }

    /// Why no more requests should be sent, once tripped
    pub fn stopped(&self) -> Option<String> {
        let last = self.last_error.as_deref().unwrap_or_default();
        (self.in_a_row >= STOP_AFTER).then(|| format!("TMX failed {STOP_AFTER} times in a row, stopped asking ({last})"))
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }
}

/// Looks up UIDs `UID_BATCH` at a time, handing each answered batch to `record` (None: not on TMX) as it arrives, so
/// answers survive a later batch failing. A failed batch's UIDs go unrecorded; stops early once `breaker` trips.
pub fn lookup_in_batches<'a>(
    uids: &[&'a str],
    breaker: &mut Breaker,
    mut fetch: impl FnMut(&[&'a str]) -> Result<HashMap<String, u64>, String>,
    mut record: impl FnMut(&'a str, Option<u64>),
) {
    for batch in uids.chunks(UID_BATCH) {
        if breaker.stopped().is_some() {
            return;
        }
        if let Ok(found) = breaker.record(fetch(batch)) {
            batch.iter().for_each(|uid| record(uid, found.get(*uid).copied()));
        }
    }
}

pub struct Client {
    agent: ureq::Agent,
    last_request: Option<Instant>,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    pub fn new() -> Self {
        let agent = ureq::AgentBuilder::new().user_agent(USER_AGENT).timeout(Duration::from_secs(30)).build();
        Self { agent, last_request: None }
    }

    /// One GET, retried after a pause when the failure looks transient (see `retry_wait`)
    fn get(&mut self, path: &str, query: &[(&str, String)]) -> Result<String, String> {
        let mut attempt = 0;
        loop {
            let failure = match self.get_once(path, query) {
                Ok(text) => return Ok(text),
                Err(failure) => failure,
            };
            let Some(wait) = retry_wait(failure.status, failure.retry_after.as_deref(), attempt) else { return Err(failure.message) };
            eprintln!("{}; trying again in {}s", failure.message, wait.as_secs());
            std::thread::sleep(wait);
            attempt += 1;
        }
    }

    fn get_once(&mut self, path: &str, query: &[(&str, String)]) -> Result<String, Failure> {
        if let Some(wait) = self.last_request.map(|t| PAUSE.saturating_sub(t.elapsed())) {
            std::thread::sleep(wait);
        }
        self.last_request = Some(Instant::now());
        let mut request = self.agent.get(&format!("{API}/{path}"));
        for (key, value) in query {
            request = request.query(key, value);
        }
        let response = request.call().map_err(|e| match e {
            ureq::Error::Status(code, response) => Failure {
                message: if code == 429 { "TMX asked to slow down (429)".to_owned() } else { format!("TMX answered {code}") },
                status: Some(code),
                retry_after: response.header("Retry-After").map(str::to_owned),
            },
            other => Failure { message: format!("Couldn't reach TMX: {other}"), status: None, retry_after: None },
        })?;
        response.into_string().map_err(|e| Failure { message: format!("TMX's answer couldn't be read: {e}"), status: None, retry_after: None })
    }

    /// TMX ids for one batch of UIDs in a single request; a UID missing from the result isn't on TMX.
    /// Use `lookup_in_batches` for more UIDs than one request should carry.
    pub fn track_ids(&mut self, batch: &[&str]) -> Result<HashMap<String, u64>, String> {
        track_ids_by(batch, |uids| {
            let query = [("uid", uids.join(",")), ("fields", "TrackId,UId".to_owned()), ("count", uids.len().to_string())];
            self.get("tracks", &query)
        })
    }

    /// A track's leaderboard, sorted by time, paged only until it passes `time_ms`; true when it is complete
    pub fn leaderboard(&mut self, track_id: u64, time_ms: i32) -> Result<(Vec<TmxReplay>, bool), String> {
        let mut board: Vec<TmxReplay> = Vec::new();
        loop {
            let mut query = vec![("trackId", track_id.to_string()), ("fields", "ReplayId,ReplayTime,Position".to_owned()), ("count", PAGE.to_string())];
            if let Some(last) = board.last() {
                query.push(("after", last.replay_id.to_string()));
            }
            let (page, more) = parse_replays(&self.get("replays", &query)?)?;
            let empty = page.is_empty();
            board.extend(page);
            if !more || empty {
                return Ok((board, true));
            }
            if crate::standing::covers(&board, false, time_ms) {
                return Ok((board, false));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_track_ids_keeping_the_first_upload() {
        let text = r#"{"More":false,"Results":[{"TrackId":13778911,"UId":"sSomn3s_FWD2HFvr1jM2sbBrjB9"},{"TrackId":200,"UId":"dup"},{"TrackId":100,"UId":"dup"}]}"#;
        let (ids, more) = parse_tracks(text).unwrap();
        assert!(!more);
        assert_eq!(ids["sSomn3s_FWD2HFvr1jM2sbBrjB9"], 13778911);
        assert_eq!(ids["dup"], 100);
    }

    #[test]
    fn asks_again_for_uids_a_full_page_cut_off() {
        // "dup" was uploaded twice, so the first answer fills its page before "c" and sets More
        let mut asked: Vec<String> = Vec::new();
        let ids = track_ids_by(&["a", "dup", "c"], |uids| {
            asked.push(uids.join(","));
            Ok(if uids.len() == 3 {
                r#"{"More":true,"Results":[{"TrackId":1,"UId":"a"},{"TrackId":3,"UId":"dup"},{"TrackId":2,"UId":"dup"}]}"#
            } else {
                r#"{"More":false,"Results":[{"TrackId":4,"UId":"c"}]}"#
            }
            .to_owned())
        })
        .unwrap();
        assert_eq!(asked, ["a,dup,c", "c"]);
        assert_eq!((ids["a"], ids["dup"], ids["c"]), (1, 2, 4));
    }

    #[test]
    fn a_full_page_with_none_of_the_missing_uids_is_an_error() {
        let page = r#"{"More":true,"Results":[{"TrackId":1,"UId":"a"}]}"#;
        assert!(track_ids_by(&["a", "b"], |_| Ok(page.to_owned())).is_err());
    }

    #[test]
    fn reads_a_leaderboard_page_with_unranked_replays() {
        let text = r#"{"More":true,"Results":[{"ReplayId":9690215,"ReplayTime":11670,"Position":null},{"ReplayId":9707453,"ReplayTime":11680,"Position":3}]}"#;
        let (replays, more) = parse_replays(text).unwrap();
        assert!(more);
        assert_eq!(replays[0], TmxReplay { replay_id: 9690215, time_ms: 11670, ranked: false });
        assert_eq!(replays[1], TmxReplay { replay_id: 9707453, time_ms: 11680, ranked: true });
    }

    #[test]
    fn a_failed_batch_keeps_the_batches_answered_around_it() {
        let uids: Vec<String> = (0..UID_BATCH * 3).map(|i| format!("u{i}")).collect();
        let uids: Vec<&str> = uids.iter().map(String::as_str).collect();
        let mut calls = 0;
        let mut recorded = HashMap::new();
        let mut breaker = Breaker::default();
        lookup_in_batches(
            &uids,
            &mut breaker,
            |batch| {
                calls += 1;
                match calls {
                    2 => Err("TMX answered 500".to_owned()),
                    _ => Ok(batch.iter().take(1).map(|uid| (uid.to_string(), 7)).collect()),
                }
            },
            |uid, id| _ = recorded.insert(uid, id),
        );
        assert_eq!(breaker.last_error(), Some("TMX answered 500"));
        assert_eq!(calls, 3, "the batch after the failure is still asked");
        assert_eq!(recorded.len(), UID_BATCH * 2);
        assert_eq!(recorded["u0"], Some(7));
        assert_eq!(recorded["u1"], None, "answered as not on TMX");
        assert!(!recorded.contains_key(format!("u{UID_BATCH}").as_str()), "the failed batch stays unknown");
        assert_eq!(recorded[format!("u{}", UID_BATCH * 2).as_str()], Some(7));
    }

    #[test]
    fn lookups_stop_once_tmx_keeps_failing() {
        let uids: Vec<String> = (0..UID_BATCH * 5).map(|i| format!("u{i}")).collect();
        let uids: Vec<&str> = uids.iter().map(String::as_str).collect();
        let mut calls = 0;
        let mut breaker = Breaker::default();
        lookup_in_batches(&uids, &mut breaker, |_| { calls += 1; Err("Couldn't reach TMX".to_owned()) }, |_, _| {});
        assert_eq!(calls, STOP_AFTER);
        assert!(breaker.stopped().unwrap().contains("Couldn't reach TMX"));
    }

    #[test]
    fn the_breaker_trips_only_on_failures_in_a_row() {
        let mut breaker = Breaker::default();
        for _ in 0..STOP_AFTER - 1 {
            _ = breaker.record::<()>(Err("x".into()));
        }
        _ = breaker.record(Ok(()));
        _ = breaker.record::<()>(Err("y".into()));
        assert_eq!(breaker.stopped(), None, "a success in between resets the count");
        for _ in 0..STOP_AFTER - 1 {
            _ = breaker.record::<()>(Err("z".into()));
        }
        assert!(breaker.stopped().is_some());
    }

    #[test]
    fn retries_transient_failures_with_a_growing_pause() {
        let secs = |s| Some(Duration::from_secs(s));
        assert_eq!(retry_wait(None, None, 0), secs(5), "connection error");
        assert_eq!(retry_wait(Some(503), None, 1), secs(15));
        assert_eq!(retry_wait(Some(500), None, RETRIES), None, "retries spent");
        assert_eq!(retry_wait(Some(404), None, 0), None, "not transient");
        assert_eq!(retry_wait(Some(400), Some("30"), 0), None, "Retry-After alone doesn't make it transient");
    }

    #[test]
    fn honors_retry_after_up_to_a_cap() {
        let secs = |s| Some(Duration::from_secs(s));
        assert_eq!(retry_wait(Some(429), Some("30"), 0), secs(30));
        assert_eq!(retry_wait(Some(429), Some("3600"), 0), secs(120));
        assert_eq!(retry_wait(Some(429), Some("Wed, 21 Oct 2026 07:28:00 GMT"), 0), secs(5), "dates fall back to the backoff");
    }

    #[test]
    fn reports_an_unreadable_answer() {
        assert!(parse_replays("<html>").is_err());
    }
}
