// ABOUTME: Writes a self-contained HTML checklist for uploading replays to TMNF-X by hand, one track at a time: the
// ABOUTME: times that would place at or above a cutoff, each with its upload link and replay path, ticks remembered.

use crate::report::{place_cell, Row};
use std::fmt::Write;
use tmreplay::format_race_time;

/// A time this far under the TMX record (or more) is flagged to check for a shortcut before uploading
pub const SHORTCUT_GAP_MS: i32 = -1000;

const STYLE: &str = r#"
:root { --bg: #fff; --fg: #1d1d1f; --muted: #6e6e73; --line: #e3e3e8; --accent: #0a62c9; --warn-bg: #fff4d6; --warn-fg: #7a5200; color-scheme: light; }
@media (prefers-color-scheme: dark) { :root { --bg: #18181a; --fg: #ececf0; --muted: #9a9aa2; --line: #333338; --accent: #6aa8ff; --warn-bg: #3a2f10; --warn-fg: #f3cf73; color-scheme: dark; } }
body { margin: 0; padding: 24px 16px; background: var(--bg); color: var(--fg); font: 14px/1.45 system-ui, sans-serif; }
main { max-width: 1200px; margin: 0 auto; }
h1 { font-size: 20px; margin: 0 0 8px; }
p { margin: 0 0 8px; color: var(--muted); }
#progress { color: var(--fg); font-weight: 600; margin: 12px 0; }
.scroll { overflow-x: auto; }
table { border-collapse: collapse; width: 100%; }
th, td { text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--line); vertical-align: top; }
th { color: var(--muted); font-weight: 500; white-space: nowrap; }
td.num { font-variant-numeric: tabular-nums; white-space: nowrap; }
a { color: var(--accent); }
code { font-size: 12px; word-break: break-all; }
button { font: inherit; font-size: 12px; margin-left: 6px; }
.flag { display: inline-block; margin-top: 4px; padding: 1px 6px; border-radius: 4px; background: var(--warn-bg); color: var(--warn-fg); font-size: 12px; }
tr.done td { opacity: 0.45; }
"#;

const SCRIPT: &str = r#"
const KEY = "tmstandings-uploaded";
let done = {};
try { done = JSON.parse(localStorage.getItem(KEY) || "{}"); } catch (e) {}
const rows = document.querySelectorAll("tbody tr");
function save() { try { localStorage.setItem(KEY, JSON.stringify(done)); } catch (e) {} }
function update() {
  let n = 0;
  rows.forEach(r => {
    const on = !!done[r.dataset.key];
    r.querySelector("input").checked = on;
    r.classList.toggle("done", on);
    if (on) n++;
  });
  document.getElementById("progress").textContent = n + " of " + rows.length + " uploaded";
}
rows.forEach(r => {
  r.querySelector("input").addEventListener("change", e => {
    if (e.target.checked) done[r.dataset.key] = true; else delete done[r.dataset.key];
    save();
    update();
  });
  r.querySelector("button").addEventListener("click", async e => {
    const code = r.querySelector("code");
    try {
      await navigator.clipboard.writeText(code.textContent);
      e.target.textContent = "Copied";
    } catch (err) {
      const range = document.createRange();
      range.selectNodeContents(code);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      e.target.textContent = "Selected";
    }
    setTimeout(() => { e.target.textContent = "Copy"; }, 1500);
  });
});
update();
"#;

/// The place a row is listed at: the place it ties when it ties a ranked time, else the place it would take
fn listed_place(r: &Row) -> Option<usize> {
    r.tied_place.or(r.place)
}

/// The rows worth uploading: on TMX, placing (or tying) at or above `max_place`, best places (then biggest margins)
/// first
pub fn worth_uploading(rows: &[Row], max_place: usize) -> Vec<&Row> {
    let mut picked: Vec<&Row> = rows.iter().filter(|r| r.tmx_id.is_some() && listed_place(r).is_some_and(|p| p <= max_place)).collect();
    picked.sort_by_key(|r| (listed_place(r), r.gap_ms));
    picked
}

pub fn checklist(rows: &[Row], max_place: usize) -> String {
    let picked = worth_uploading(rows, max_place);
    let mut html = String::new();
    html += "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n";
    html += "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>TMX upload checklist</title>\n";
    let _ = write!(html, "<style>{STYLE}</style>\n</head>\n<body>\n<main>\n<h1>TMX upload checklist</h1>\n");
    let _ = writeln!(
        html,
        "<p>{} replays whose time would place in the top {max_place} on TMNF-X, best places first. Open a track's upload page \
         (log in to TMX first), drop the replay file onto it, then tick the row. On macOS, Cmd+Shift+G in Finder with a \
         copied path selects the file.</p>",
        picked.len()
    );
    let _ = writeln!(html, "<p>Rows flagged below beat the TMX record by a second or more: check those runs for a shortcut before uploading.</p>");
    html += "<p id=\"progress\"></p>\n<div class=\"scroll\">\n<table>\n<thead><tr><th>Done</th><th>Place</th><th>Map</th><th>Time</th><th>Gap</th><th>TMX</th><th>Replay file</th></tr></thead>\n<tbody>\n";
    for r in picked {
        let id = r.tmx_id.unwrap_or_default();
        let place = r.place.map(|p| place_cell(p, r.tied_place)).unwrap_or_default();
        let gap = r.gap_ms.map(|g| format!("{}{}", if g > 0 { "+" } else { "" }, format_race_time(g.into()))).unwrap_or_default();
        let mut flag = match r.gap_ms {
            Some(g) if g <= SHORTCUT_GAP_MS => {
                format!("<br><span class=\"flag\">{} under the record: check for a shortcut</span>", format_race_time((-g).into()))
            }
            _ => String::new(),
        };
        // A tie is most often this very run, uploaded before
        if r.tied_place.is_some() {
            flag += "<br><span class=\"flag\">Ties a time on TMX: probably uploaded already</span>";
        }
        let _ = writeln!(
            html,
            "<tr data-key=\"{uid}:{time_ms}\"><td><input type=\"checkbox\" aria-label=\"Uploaded\"></td><td class=\"num\">{place}</td>\
             <td>{map}{flag}</td><td class=\"num\">{time}</td><td class=\"num\">{gap}</td>\
             <td><a href=\"https://tmnf.exchange/replayupload/{id}\" target=\"_blank\" rel=\"noopener\">Upload</a> \
             <a href=\"https://tmnf.exchange/trackshow/{id}\" target=\"_blank\" rel=\"noopener\">{id}</a></td>\
             <td><code>{path}</code><button type=\"button\">Copy</button></td></tr>",
            uid = escape(&r.uid),
            map = escape(&r.map),
            time = format_race_time(r.time_ms.into()),
            time_ms = r.time_ms,
            path = escape(&r.path),
        );
    }
    let _ = write!(html, "</tbody>\n</table>\n</div>\n</main>\n<script>{SCRIPT}</script>\n</body>\n</html>\n");
    html
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(uid: &str, tmx_id: Option<u64>, place: Option<usize>, gap_ms: Option<i32>) -> Row {
        Row {
            map: format!("Map {uid}"),
            uid: uid.into(),
            tmx_id,
            player: "p".into(),
            time_ms: 12_000,
            checkpoints_ms: vec![],
            place,
            tied_place: None,
            record_ms: gap_ms.map(|g| 12_000 - g),
            gap_ms,
            note: None,
            path: format!("/replays/{uid}.Replay.Gbx"),
        }
    }

    #[test]
    fn keeps_times_at_or_above_the_cutoff_best_first() {
        let rows = [
            row("a", Some(1), Some(50), Some(900)),
            row("b", Some(2), Some(51), Some(950)),
            row("c", Some(3), Some(1), Some(-30)),
            row("d", None, None, None),
            row("e", Some(5), Some(1), Some(-2_000)),
            row("f", Some(6), None, None),
        ];
        let uids: Vec<&str> = worth_uploading(&rows, 50).iter().map(|r| r.uid.as_str()).collect();
        assert_eq!(uids, ["e", "c", "a"]);
    }

    #[test]
    fn a_tie_counts_at_its_tied_place_and_is_flagged() {
        // Tying place 50 makes the place 51, which still belongs on a top-50 list
        let mut tied = row("a", Some(1), Some(51), Some(900));
        tied.tied_place = Some(50);
        assert_eq!(worth_uploading(std::slice::from_ref(&tied), 50).len(), 1);
        assert!(checklist(&[tied], 50).contains("Ties a time on TMX: probably uploaded already"));
        assert!(!checklist(&[row("b", Some(2), Some(3), Some(100))], 50).contains("Ties a time"));
    }

    #[test]
    fn ticks_are_remembered_per_map_and_time() {
        let html = checklist(&[row("a", Some(1), Some(3), Some(120))], 50);
        assert!(html.contains("data-key=\"a:12000\""));
        assert!(html.contains("r.dataset.key"));
        assert!(!html.contains("dataset.uid"));
    }

    #[test]
    fn each_row_links_its_upload_page_and_replay() {
        let html = checklist(&[row("a", Some(5513847), Some(3), Some(120))], 50);
        assert!(html.contains("href=\"https://tmnf.exchange/replayupload/5513847\""));
        assert!(html.contains("<code>/replays/a.Replay.Gbx</code>"));
        assert!(html.contains("+0:00.12"));
        assert!(html.contains("1 replays whose time would place in the top 50"));
    }

    #[test]
    fn flags_a_big_margin_under_the_record() {
        let flagged = checklist(&[row("a", Some(1), Some(1), Some(-5_160))], 50);
        assert!(flagged.contains("0:05.16 under the record: check for a shortcut"));
        let close = checklist(&[row("a", Some(1), Some(1), Some(-999))], 50);
        assert!(!close.contains("class=\"flag\""));
    }

    #[test]
    fn escapes_names_and_paths() {
        let mut r = row("a", Some(1), Some(1), Some(10));
        r.map = "<b>Tom & \"Jerry\"</b>".into();
        r.path = "/x/it's.Replay.Gbx".into();
        let html = checklist(&[r], 50);
        assert!(html.contains("&lt;b&gt;Tom &amp; &quot;Jerry&quot;&lt;/b&gt;"));
        assert!(html.contains("/x/it&#39;s.Replay.Gbx"));
        assert!(!html.contains("<b>Tom"));
    }
}
