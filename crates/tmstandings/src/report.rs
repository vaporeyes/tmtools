// ABOUTME: One result row per track, written as an aligned table, CSV, or JSON. Times show as m:ss.hh in the table
// ABOUTME: and stay in milliseconds in CSV and JSON so they sort and compute easily.

use serde::Serialize;
use tmreplay::format_race_time;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub map: String,
    pub uid: String,
    pub tmx_id: Option<u64>,
    pub player: String,
    pub time_ms: i32,
    pub checkpoints_ms: Vec<i32>,
    pub place: Option<usize>,
    /// The place this time ties, when it equals a ranked TMX time
    pub tied_place: Option<usize>,
    pub record_ms: Option<i32>,
    pub gap_ms: Option<i32>,
    /// Why there is no standing, such as "not on TMX"
    pub note: Option<String>,
    /// The replay file the time comes from
    pub path: String,
}

pub fn table(rows: &[Row]) -> String {
    let header = ["Map", "TMX", "Player", "Time", "Place", "Record", "Gap", "Checkpoints"].map(String::from);
    let cells: Vec<[String; 8]> = rows
        .iter()
        .map(|r| {
            [
                r.map.clone(),
                r.tmx_id.map(|id| id.to_string()).unwrap_or_else(|| "-".into()),
                r.player.clone(),
                format_race_time(r.time_ms.into()),
                r.place.map(|p| place_cell(p, r.tied_place)).or_else(|| r.note.clone()).unwrap_or_default(),
                r.record_ms.map(|t| format_race_time(t.into())).unwrap_or_default(),
                r.gap_ms.map(|g| format!("{}{}", if g > 0 { "+" } else { "" }, format_race_time(g.into()))).unwrap_or_default(),
                r.checkpoints_ms.iter().map(|&t| format_race_time(t.into())).collect::<Vec<_>>().join(" "),
            ]
        })
        .collect();
    let mut widths = header.clone().map(|h| h.chars().count());
    for row in &cells {
        for (w, cell) in widths.iter_mut().zip(row) {
            *w = (*w).max(cell.chars().count());
        }
    }
    std::iter::once(&header)
        .chain(&cells)
        .map(|row| {
            let line: Vec<String> = row.iter().zip(widths).map(|(cell, w)| format!("{cell:<w$}")).collect();
            line.join("  ").trim_end().to_owned() + "\n"
        })
        .collect()
}

pub fn csv(rows: &[Row]) -> String {
    let mut out = String::from("map,uid,tmx_id,player,time_ms,place,tied_place,record_ms,gap_ms,checkpoints_ms,note,path\n");
    for r in rows {
        let fields = [
            r.map.clone(),
            r.uid.clone(),
            r.tmx_id.map(|v| v.to_string()).unwrap_or_default(),
            r.player.clone(),
            r.time_ms.to_string(),
            r.place.map(|v| v.to_string()).unwrap_or_default(),
            r.tied_place.map(|v| v.to_string()).unwrap_or_default(),
            r.record_ms.map(|v| v.to_string()).unwrap_or_default(),
            r.gap_ms.map(|v| v.to_string()).unwrap_or_default(),
            r.checkpoints_ms.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(";"),
            r.note.clone().unwrap_or_default(),
            r.path.clone(),
        ];
        out += &fields.iter().map(|f| csv_field(f)).collect::<Vec<_>>().join(",");
        out.push('\n');
    }
    out
}

pub fn json(rows: &[Row]) -> String {
    serde_json::to_string_pretty(rows).expect("rows always serialize") + "\n"
}

pub(crate) fn place_cell(place: usize, tied_place: Option<usize>) -> String {
    match tied_place {
        Some(tied) => format!("{place} (ties {tied})"),
        None => place.to_string(),
    }
}

fn csv_field(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row() -> Row {
        Row {
            map: "Very Short, \"Kuk\"".into(),
            uid: "u".into(),
            tmx_id: Some(42),
            player: "p".into(),
            time_ms: 11_670,
            checkpoints_ms: vec![5_000, 11_670],
            place: Some(4),
            tied_place: None,
            record_ms: Some(11_650),
            gap_ms: Some(20),
            note: None,
            path: "/r/a.Replay.Gbx".into(),
        }
    }

    #[test]
    fn csv_quotes_fields_that_need_it() {
        let text = csv(&[row()]);
        assert_eq!(text.lines().nth(1), Some("\"Very Short, \"\"Kuk\"\"\",u,42,p,11670,4,,11650,20,5000;11670,,/r/a.Replay.Gbx"));
    }

    #[test]
    fn table_shows_game_times_and_the_note_in_place_of_a_standing() {
        let mut missing = row();
        (missing.tmx_id, missing.place, missing.record_ms, missing.gap_ms, missing.note) = (None, None, None, None, Some("not on TMX".into()));
        let text = table(&[row(), missing]);
        assert!(text.contains("0:11.67"));
        assert!(text.contains("+0:00.02"));
        assert!(text.lines().nth(2).unwrap().contains("not on TMX"));
    }

    #[test]
    fn a_tie_shows_the_place_it_ties() {
        let mut tie = row();
        (tie.place, tie.tied_place) = (Some(2), Some(1));
        assert!(table(&[tie.clone()]).contains("2 (ties 1)"));
        assert!(csv(&[tie]).lines().nth(1).unwrap().contains(",2,1,"));
    }
}
