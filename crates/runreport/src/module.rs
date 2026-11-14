// ABOUTME: RunReportModule UI: the sector table for the focused run's map, the focused run's braking zones, turns, and
// ABOUTME: slides (every row jumps the clock there), and saving its inputs, a TAS script, telemetry, or slides to files.

use egui::{Color32, RichText};
use tmreplay::format_race_time;
use tmreplay::report::{events, EventKind};
use tmreplay::gap::live_gap_ms;
use tmreplay::slides::{slides, SLIDE_MERGE_MS};
use tmreplay::sectors::{best_sectors, boundaries, boundary_times, sector_colors, sector_durations, Boundary, SectorColor};
use tmtools_core::{color_swatch, setting, Module, RenderState, Session, Settings};

// Sector colors as on F1 timing screens
const FASTEST: Color32 = Color32::from_rgb(179, 107, 255);
const FASTER: Color32 = Color32::from_rgb(47, 214, 123);
const SLOWER: Color32 = Color32::from_rgb(255, 210, 63);
const BRAKE: Color32 = Color32::from_rgb(229, 72, 77);
const STEER: Color32 = Color32::from_rgb(255, 210, 63);

/// A sector length in seconds with hundredths, as race times show it
fn seconds(ms: f32) -> String {
    format!("{:.2}", (ms / 10.0).floor() / 100.0)
}

/// "+0.12" for time lost against the best
fn loss(ms: f32) -> String {
    format!("+{:.2}", (ms / 10.0).round() / 100.0)
}

pub struct RunReportModule {
    /// Which kinds of events the braking and turns table lists: brake, left, right
    shown: [bool; 3],
    /// What the last export did
    export_status: Option<String>,
    slide_sort: SlideSort,
    /// The run slides are timed against; the first other run on the map when unset or gone
    slide_reference: Option<usize>,
}

impl Default for RunReportModule {
    fn default() -> Self {
        Self { shown: [true; 3], export_status: None, slide_sort: SlideSort::Time, slide_reference: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlideSort {
    Time,
    /// Most speed gained first
    Gain,
    /// Longest first
    Length,
    /// Largest slip angle first, either way
    Slip,
}

#[derive(Clone, Copy)]
enum Export {
    InputsCsv,
    TasScript,
    TelemetryCsv,
    SlidesCsv,
}

impl Module for RunReportModule {
    fn name(&self) -> &str {
        "Run Report"
    }

    fn description(&self) -> &str {
        "Sector times with the theoretical best, every braking zone, turn, and slide, and exports of the focused run"
    }

    fn save_settings(&self, s: &mut Settings) {
        for (i, shown) in self.shown.iter().enumerate() {
            s.insert(format!("runreport.events{i}"), shown.to_string());
        }
    }

    fn load_settings(&mut self, s: &Settings) {
        for (i, shown) in self.shown.iter_mut().enumerate() {
            *shown = setting(s, &format!("runreport.events{i}")).unwrap_or(*shown);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, session: &mut Session, _wgpu: Option<&RenderState>) {
        let Some(focus) = session.focus() else {
            ui.centered_and_justified(|ui| ui.label("Open a replay to see its report."));
            return;
        };
        let seek = egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                self.export_section(ui, session, focus);
                ui.add_space(16.0);
                runs_table(ui, session, focus);
                ui.add_space(16.0);
                let sector = sector_table(ui, session, focus);
                ui.add_space(16.0);
                let event = self.event_table(ui, session, focus);
                ui.add_space(16.0);
                let slide = self.slide_table(ui, session, focus);
                sector.or(event).or(slide)
            })
            .inner;
        if let Some(t) = seek {
            session.pause();
            session.seek(t as f64);
        }
    }
}

impl RunReportModule {
    fn export_section(&mut self, ui: &mut egui::Ui, session: &Session, focus: usize) {
        tmtools_core::toolbar(ui, |ui| {
            ui.strong("Export the focused run:");
            let has_inputs = session.runs()[focus].track.is_some();
            let mut chosen = None;
            if ui.add_enabled(has_inputs, egui::Button::new("Inputs CSV...")).on_hover_text("Every recorded input event with its time, tick, and value").clicked() {
                chosen = Some(Export::InputsCsv);
            }
            if ui.add_enabled(has_inputs, egui::Button::new("TAS script...")).on_hover_text("The inputs as a TMInterface-style script: press ranges, steer and gas values, respawns").clicked() {
                chosen = Some(Export::TasScript);
            }
            if ui.button("Telemetry CSV...").on_hover_text("One row per sample: position, speed, pedals, steering, RPM, wheel contact").clicked() {
                chosen = Some(Export::TelemetryCsv);
            }
            if ui.button("Slides CSV...").on_hover_text("One row per slide: times, wheels, speeds in and out, peak slip angle").clicked() {
                chosen = Some(Export::SlidesCsv);
            }
            if let Some(kind) = chosen {
                self.export_status = Some(save(session, focus, kind));
            }
            if let Some(status) = &self.export_status {
                ui.label(RichText::new(status).small().weak());
            }
        });
    }

    /// The focused run's braking zones and turns; returns a time to seek to when a row's start is clicked
    fn event_table(&mut self, ui: &mut egui::Ui, session: &Session, focus: usize) -> Option<f32> {
        ui.heading("Braking and turns");
        let Some(track) = session.runs()[focus].track.as_ref() else {
            ui.label("The focused run has no recorded inputs.");
            return None;
        };
        ui.horizontal(|ui| {
            for (i, label) in ["Braking", "Left turns", "Right turns"].into_iter().enumerate() {
                ui.checkbox(&mut self.shown[i], label);
            }
        });
        ui.label(
            RichText::new(format!(
                "Inputs of one kind less than {:.2} s apart count as one event, so taps make one turn. Speeds are where the event starts, its slowest point, and where it ends.",
                tmreplay::report::MERGE_GAP_MS as f32 / 1000.0
            ))
            .small()
            .weak(),
        );

        let samples = &session.ghost(focus).samples;
        let now = session.tick_ms();
        let shown = |k: EventKind| self.shown[match k {
            EventKind::Brake => 0,
            EventKind::Left => 1,
            EventKind::Right => 2,
        }];
        let mut seek = None;
        egui::Grid::new("runreport-events").striped(true).num_columns(9).show(ui, |ui| {
            for header in ["Start", "", "Length", "Entry", "Slowest", "Exit", "Lost", "Brake ticks", "Steering"] {
                ui.strong(header);
            }
            ui.end_row();
            for e in events(track, samples).into_iter().filter(|e| shown(e.kind)) {
                let current = e.start_ms <= now && now < e.end_ms;
                let start = RichText::new(format_race_time(e.start_ms as i64));
                if ui.link(if current { start.strong() } else { start }).on_hover_text("Jump to the start of this event").clicked() {
                    seek = Some(e.start_ms as f32);
                }
                ui.colored_label(if e.kind == EventKind::Brake { BRAKE } else { STEER }, e.kind.label());
                ui.label(format!("{} ({} ticks)", seconds(e.span_ms() as f32), e.span_ms() / tmreplay::track::TICK_MS));
                ui.label(format!("{:.0}", e.entry_kmh));
                if ui.link(format!("{:.0} at {}", e.min_kmh, format_race_time(e.min_at_ms as i64))).on_hover_text("Jump to the slowest point").clicked() {
                    seek = Some(e.min_at_ms as f32);
                }
                ui.label(format!("{:.0}", e.exit_kmh));
                ui.label(format!("{:.0}", (e.entry_kmh - e.min_kmh).max(0.0)));
                ui.label(if e.brake_ticks > 0 { e.brake_ticks.to_string() } else { "-".into() });
                ui.label(if e.kind == EventKind::Brake { "-".into() } else { e.pattern() });
                ui.end_row();
            }
        });
        ui.label(RichText::new("Speeds in km/h.").small().weak());
        seek
    }

    /// The focused run's slides, with the time gained or lost against another run over each; returns a time to seek to
    /// when a row's start or peak is clicked
    fn slide_table(&mut self, ui: &mut egui::Ui, session: &Session, focus: usize) -> Option<f32> {
        ui.heading("Slides");
        ui.label(
            RichText::new(format!(
                "A slide lasts while any wheel slides on the ground; grips shorter than {:.2} s don't end it. A speed slide comes out faster than it went in. Slip angle is + when the car travels right of its nose.",
                SLIDE_MERGE_MS as f32 / 1000.0
            ))
            .small()
            .weak(),
        );
        let samples = &session.ghost(focus).samples;
        let mut found = slides(samples);
        if found.is_empty() {
            ui.label("The focused run never slid.");
            return None;
        }
        let others: Vec<usize> = session.runs_on_map_of(focus).into_iter().filter(|&r| r != focus).collect();
        let reference = |chosen: Option<usize>| chosen.filter(|r| others.contains(r)).or(others.first().copied());
        ui.horizontal(|ui| {
            ui.label("Sort by");
            for (sort, label) in [(SlideSort::Time, "Time"), (SlideSort::Gain, "Speed gained"), (SlideSort::Length, "Length"), (SlideSort::Slip, "Slip angle")] {
                ui.selectable_value(&mut self.slide_sort, sort, label);
            }
            if let Some(current) = reference(self.slide_reference) {
                ui.separator();
                ui.label("Compare with");
                egui::ComboBox::from_id_salt("runreport-slide-reference").selected_text(&session.runs()[current].label).show_ui(ui, |ui| {
                    for &r in &others {
                        if ui.selectable_label(r == current, &session.runs()[r].label).clicked() {
                            self.slide_reference = Some(r);
                        }
                    }
                });
            }
        });
        let reference = reference(self.slide_reference);
        match self.slide_sort {
            SlideSort::Time => {}
            SlideSort::Gain => found.sort_by(|a, b| b.speed_change_kmh().total_cmp(&a.speed_change_kmh())),
            SlideSort::Length => found.sort_by_key(|s| std::cmp::Reverse(s.span_ms())),
            SlideSort::Slip => found.sort_by(|a, b| b.peak_slip_deg.abs().total_cmp(&a.peak_slip_deg.abs())),
        }
        let gained = found.iter().filter(|s| s.is_speed_slide()).count();
        ui.label(format!("{} slides, {gained} gained speed", found.len()));

        let now = session.tick_ms();
        let mut seek = None;
        let vs = reference.map(|r| format!("vs {}", session.runs()[r].label));
        egui::Grid::new("runreport-slides").striped(true).num_columns(9).show(ui, |ui| {
            for header in ["Start", "Length", "Wheels", "Entry", "Exit", "Change", "Peak slip", "", vs.as_deref().unwrap_or("")] {
                ui.strong(header);
            }
            ui.end_row();
            for s in &found {
                let current = s.start_ms <= now && now < s.end_ms.max(s.start_ms + 1);
                let start = RichText::new(format_race_time(s.start_ms as i64));
                if ui.link(if current { start.strong() } else { start }).on_hover_text("Jump to the start of this slide").clicked() {
                    seek = Some(s.start_ms as f32);
                }
                ui.label(seconds(s.span_ms() as f32));
                ui.label(s.wheel_names());
                ui.label(format!("{:.0}", s.entry_kmh));
                ui.label(format!("{:.0}", s.exit_kmh));
                let change = s.speed_change_kmh();
                ui.colored_label(if change > 0.0 { FASTER } else { BRAKE }, format!("{change:+.1}"));
                if ui.link(format!("{:+.1}\u{b0} at {}", s.peak_slip_deg, format_race_time(s.peak_slip_at_ms as i64))).on_hover_text("Jump to the largest slip angle").clicked() {
                    seek = Some(s.peak_slip_at_ms as f32);
                }
                ui.label(if s.is_speed_slide() { RichText::new("speed slide").color(FASTER) } else { RichText::new("") });
                // The reference's gap at the focused car's spot shrinks while the focused run loses time
                let lost = reference.and_then(|r| {
                    let other = &session.ghost(r).samples;
                    Some(live_gap_ms(samples, s.start_ms as f32, other)? - live_gap_ms(samples, s.end_ms as f32, other)?)
                });
                match lost {
                    // Thousandths: a short slide moves the gap by a few milliseconds
                    Some(ms) => ui.colored_label(if ms > 0.0 { BRAKE } else { FASTER }, format!("{:+.3}", ms / 1000.0)).on_hover_text("Time lost (+) or gained (-) over the slide"),
                    None => ui.label("-"),
                };
                ui.end_row();
            }
        });
        ui.label(RichText::new("Speeds in km/h.").small().weak());
        seek
    }
}

/// The browser build has no way to save files yet
#[cfg(target_arch = "wasm32")]
fn save(_: &Session, _: usize, _: Export) -> String {
    "Exports can't be saved from the browser yet.".into()
}

/// Asks where to save, writes the export, and says what happened
#[cfg(not(target_arch = "wasm32"))]
fn save(session: &Session, focus: usize, kind: Export) -> String {
    let ghost = session.ghost(focus);
    let map = session.replay(focus).map.name.as_deref().unwrap_or("map");
    let player = ghost.nickname.as_deref().or(ghost.login.as_deref()).unwrap_or("run");
    let stem = format!("{}-{}", tmreplay::export::file_stem(map), tmreplay::export::file_stem(player));
    let (suffix, extension, filter) = match kind {
        Export::InputsCsv => ("inputs", "csv", "CSV"),
        Export::TasScript => ("inputs", "txt", "TAS script"),
        Export::TelemetryCsv => ("telemetry", "csv", "CSV"),
        Export::SlidesCsv => ("slides", "csv", "CSV"),
    };
    let Some(path) = rfd::FileDialog::new().set_file_name(format!("{stem}-{suffix}.{extension}")).add_filter(filter, &[extension]).save_file() else {
        return "Export cancelled.".into();
    };
    let content = match (kind, session.runs()[focus].track.as_ref()) {
        (Export::InputsCsv, _) => tmreplay::export::inputs_csv(&ghost.inputs),
        (Export::TasScript, Some(track)) => {
            let title = format!("{} on {}", tmreplay::strip_formatting(player), tmreplay::strip_formatting(map));
            tmreplay::export::tas_script(&ghost.inputs, track, &title)
        }
        (Export::TasScript, None) => return "This run has no inputs to export.".into(),
        (Export::TelemetryCsv, _) => tmreplay::export::telemetry_csv(&ghost.samples),
        (Export::SlidesCsv, _) => tmreplay::export::slides_csv(&slides(&ghost.samples)),
    };
    match std::fs::write(&path, content) {
        Ok(()) => format!("Saved {}", path.display()),
        Err(e) => format!("Couldn't save {}: {e}", path.display()),
    }
}

/// Each visible run on the focused run's map: race time, distance driven, average and top speed
fn runs_table(ui: &mut egui::Ui, session: &Session, focus: usize) {
    use tmreplay::distance::{format_distance, total_distance};
    ui.heading("Runs");
    egui::Grid::new("runreport-runs").striped(true).num_columns(5).show(ui, |ui| {
        for header in ["Run", "Race time", "Distance", "Average", "Top speed"] {
            ui.strong(header);
        }
        ui.end_row();
        for run in session.runs_on_map_of(focus) {
            let ghost = session.ghost(run);
            let distance = total_distance(&ghost.samples);
            let seconds = ghost.duration_ms() as f32 / 1000.0;
            let top = ghost.samples.iter().map(|s| s.speed_kmh).fold(0.0f32, f32::max);
            ui.horizontal(|ui| {
                color_swatch(ui, session.runs()[run].color);
                let label = RichText::new(&session.runs()[run].label);
                ui.label(if run == focus { label.strong() } else { label });
            });
            ui.label(ghost.race_time_ms.map_or("-".into(), |t| format_race_time(t as i64)));
            ui.label(format_distance(distance)).on_hover_text("Along the car's path; respawn jumps are left out");
            ui.label(if seconds > 0.0 { format!("{:.0} km/h", distance / seconds * 3.6) } else { "-".into() });
            ui.label(format!("{top:.0} km/h"));
            ui.end_row();
        }
    });
}

/// The sector table; returns a time to seek to when a cell is clicked
fn sector_table(ui: &mut egui::Ui, session: &Session, focus: usize) -> Option<f32> {
    ui.heading("Sectors");
    let runs = session.runs_on_map_of(focus);
    let splits = session.splits_for(focus);
    let bounds = boundaries(session.ghost(focus), splits);
    if bounds.is_empty() {
        ui.label("The focused run has no checkpoints or splits to divide it into sectors.");
        return None;
    }
    ui.label(
        RichText::new(format!(
            "{} sector{} from checkpoints{}. Place more splits with Place splits on the Trajectory Map. Click a time to jump to the start of that sector.",
            bounds.len(),
            if bounds.len() == 1 { "" } else { "s" },
            if splits.is_empty() { String::new() } else { format!(" and {} placed splits", splits.len()) }
        ))
        .small()
        .weak(),
    );

    let times: Vec<Vec<Option<f32>>> = runs.iter().map(|&r| boundary_times(session.ghost(r), &bounds)).collect();
    let sectors: Vec<Vec<Option<f32>>> = times.iter().map(|t| sector_durations(t)).collect();
    let (best, theoretical) = best_sectors(&sectors);
    let colors = sector_colors(&sectors, runs.iter().position(|&r| r == focus).unwrap_or(0));

    let mut seek = None;
    egui::Grid::new("runreport-sectors").striped(true).num_columns(bounds.len() + 2).show(ui, |ui| {
        ui.strong("Run");
        for (i, b) in bounds.iter().enumerate() {
            let ends = match b {
                Boundary::Checkpoint(c) if *c + 1 == session.ghost(focus).checkpoints.len() => "the finish".to_owned(),
                Boundary::Checkpoint(c) => format!("checkpoint {}", c + 1),
                Boundary::Point(_) => "a placed split".to_owned(),
            };
            ui.strong(format!("S{}", i + 1)).on_hover_text(format!("Ends at {ends}"));
        }
        ui.strong("Total");
        ui.end_row();

        for (row, &run) in runs.iter().enumerate() {
            ui.horizontal(|ui| {
                color_swatch(ui, session.runs()[run].color);
                let label = RichText::new(&session.runs()[run].label);
                ui.label(if run == focus { label.strong() } else { label });
            });
            for (i, sector) in sectors[row].iter().enumerate() {
                match (sector, best[i]) {
                    (Some(t), Some(b)) => {
                        // Purple for the fastest; the rest show what they lost to it, colored against the focused run
                        let text = match colors[row][i] {
                            Some(SectorColor::Fastest) => RichText::new(seconds(*t)).color(FASTEST).strong(),
                            color => {
                                let text = RichText::new(format!("{}  {}", seconds(*t), loss(t - b)));
                                match color {
                                    Some(SectorColor::Faster) => text.color(FASTER),
                                    Some(SectorColor::Slower) => text.color(SLOWER),
                                    _ => text.color(tmtools_core::theme::TEXT),
                                }
                            }
                        };
                        let start = if i == 0 { Some(0.0) } else { times[row][i - 1] };
                        if ui.link(text).on_hover_text("Jump to the start of this sector for this run").clicked() {
                            seek = start;
                        }
                    }
                    _ => {
                        ui.label(RichText::new("-").weak());
                    }
                }
            }
            let total = session.ghost(run).race_time_ms.map_or("-".into(), |t| format_race_time(t as i64));
            ui.label(total);
            ui.end_row();
        }

        ui.label(RichText::new("Best").strong());
        for b in &best {
            ui.label(b.map_or("-".into(), seconds));
        }
        ui.label(theoretical.map_or("-".into(), |t| format_race_time(t.round() as i64)));
        ui.end_row();
    });

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Fastest").color(FASTEST).small());
        ui.label(RichText::new("Faster than the focused run").color(FASTER).small());
        ui.label(RichText::new("Slower than the focused run").color(SLOWER).small());
        ui.label(RichText::new("Focused run").small());
        ui.label(RichText::new("; times after the fastest show what they lost to it").small().weak());
    });

    if let (Some(theoretical), Some(actual)) = (theoretical, session.ghost(focus).race_time_ms) {
        let saving = actual as f32 - theoretical;
        ui.add_space(6.0);
        ui.label(format!(
            "Theoretical best {}: the best of each sector across {} run{}. The focused run is {} off it.",
            format_race_time(theoretical.round() as i64),
            runs.len(),
            if runs.len() == 1 { "" } else { "s" },
            seconds(saving.max(0.0))
        ));
    }
    seek
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sector_times_and_losses() {
        assert_eq!(seconds(12_857.0), "12.85");
        assert_eq!(loss(124.0), "+0.12");
    }
}
