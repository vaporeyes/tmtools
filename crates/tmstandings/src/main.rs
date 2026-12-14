// ABOUTME: tmstandings command: scans a replay folder, finds each track on TMNF-X, and prints where the best local time
// ABOUTME: would place on its TMX leaderboard as a table, CSV, or JSON. Run with --help for the options.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tmstandings::cache::Cache;
use tmstandings::report::{self, Row};
use tmstandings::scan::{scan, LocalBest};
use tmstandings::standing::place;
use tmstandings::tmx::{lookup_in_batches, Breaker, Client};

const USAGE: &str = "tmstandings: where your best local times would place on TMNF-X

  tmstandings DIR [options]

  DIR                folder of .Replay.Gbx files, searched recursively
  --csv              write CSV instead of a table
  --json             write JSON instead of a table
  --max-age-hours N  refetch cached leaderboards older than this (default: 168, a week)
  --checklist FILE   also write an HTML page for uploading, by hand, the times worth uploading
  --max-place N      the checklist keeps times that would place this high or better (default: 50)

TMX answers are cached in the user cache folder (tmtools/tmx), and requests go one at a time.";

enum Format {
    Table,
    Csv,
    Json,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("tmstandings: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let (mut dir, mut format, mut max_age_hours) = (None::<PathBuf>, Format::Table, 168u64);
    let (mut checklist, mut max_place) = (None::<PathBuf>, 50usize);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--csv" => format = Format::Csv,
            "--json" => format = Format::Json,
            "--max-age-hours" => {
                let v = args.next().ok_or("--max-age-hours needs a value")?;
                max_age_hours = v.parse().map_err(|_| format!("{v} isn't a whole number of hours"))?;
            }
            "--checklist" => checklist = Some(args.next().ok_or("--checklist needs a file")?.into()),
            "--max-place" => {
                let v = args.next().ok_or("--max-place needs a value")?;
                max_place = v.parse().ok().filter(|&n| n > 0).ok_or(format!("{v} isn't a place"))?;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            other if other.starts_with('-') => return Err(format!("unknown option {other}\n\n{USAGE}")),
            other if dir.is_none() => dir = Some(other.into()),
            other => return Err(format!("only one folder at a time, got {other} too")),
        }
    }
    let dir = dir.ok_or(format!("which folder?\n\n{USAGE}"))?;

    let scanned = scan(&dir).map_err(|e| format!("couldn't read {}: {e}", dir.display()))?;
    for (path, why) in &scanned.skipped {
        eprintln!("skipped {}: {why}", path.display());
    }
    eprintln!("{} replays, {} tracks, {} skipped", scanned.replays, scanned.bests.len(), scanned.skipped.len());

    let cache = Cache::new(Cache::default_dir().ok_or("no user cache folder on this system")?);
    let rows = standings(&scanned.bests, &cache, max_age_hours * 3600);
    let text = match format {
        Format::Table => report::table(&rows),
        Format::Csv => report::csv(&rows),
        Format::Json => report::json(&rows),
    };
    print!("{text}");
    if let Some(file) = checklist {
        let picked = tmstandings::checklist::worth_uploading(&rows, max_place).len();
        std::fs::write(&file, tmstandings::checklist::checklist(&rows, max_place))
            .map_err(|e| format!("couldn't write {}: {e}", file.display()))?;
        eprintln!("wrote a checklist of {picked} uploads to {}", file.display());
    }
    Ok(())
}

/// One row per track. A track whose request fails is marked "not checked" and the run goes on, until TMX fails
/// several times in a row; then no more requests are sent and the tracks left show why.
fn standings(bests: &[LocalBest], cache: &Cache, max_age: u64) -> Vec<Row> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut client = Client::new();
    let mut breaker = Breaker::default();
    let warn_cache = |r: std::io::Result<()>| {
        if let Err(e) = r {
            eprintln!("couldn't write the cache: {e}");
        }
    };

    let mut ids: HashMap<&str, Option<u64>> = HashMap::new();
    let mut unknown = Vec::new();
    for best in bests {
        match cache.track(&best.uid, now, max_age) {
            Some(id) => _ = ids.insert(&best.uid, id),
            None => unknown.push(best.uid.as_str()),
        }
    }
    if !unknown.is_empty() {
        eprintln!("looking up {} tracks on TMX", unknown.len());
        lookup_in_batches(
            &unknown,
            &mut breaker,
            |batch| client.track_ids(batch),
            |uid, id| {
                warn_cache(cache.put_track(uid, id, now));
                ids.insert(uid, id);
            },
        );
    }

    let total = bests.len();
    bests
        .iter()
        .enumerate()
        .map(|(i, best)| {
            let mut row = Row {
                map: best.map_name.clone(),
                uid: best.uid.clone(),
                tmx_id: None,
                player: best.player.clone(),
                time_ms: best.time_ms,
                checkpoints_ms: best.checkpoints.clone(),
                place: None,
                tied_place: None,
                record_ms: None,
                gap_ms: None,
                note: None,
                path: best.path.display().to_string(),
            };
            let id = match ids.get(best.uid.as_str()) {
                Some(Some(id)) => *id,
                Some(None) => {
                    row.note = Some("not on TMX".into());
                    return row;
                }
                None => {
                    row.note = Some(format!("not checked: {}", breaker.last_error().unwrap_or("no TMX answer")));
                    return row;
                }
            };
            row.tmx_id = Some(id);
            let board = match cache.board(id, best.time_ms, now, max_age) {
                Some(board) => Ok(board),
                None => match breaker.stopped() {
                    Some(why) => Err(why),
                    None => {
                        eprintln!("[{}/{total}] fetching the leaderboard for {}", i + 1, best.map_name);
                        breaker.record(client.leaderboard(id, best.time_ms)).map(|(board, complete)| {
                            warn_cache(cache.put_board(id, &board, complete, now));
                            board
                        })
                    }
                },
            };
            match board {
                Ok(board) => {
                    let standing = place(&board, best.time_ms);
                    row.place = Some(standing.place);
                    row.tied_place = standing.tied_place;
                    row.record_ms = standing.record_ms;
                    row.gap_ms = standing.record_ms.map(|r| best.time_ms - r);
                }
                Err(e) => {
                    row.note = Some(format!("not checked: {e}"));
                }
            }
            row
        })
        .collect()
}
