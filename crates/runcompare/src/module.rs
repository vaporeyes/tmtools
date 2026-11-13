// ABOUTME: RunCompareModule UI: one input lane per run on the focused run's map (drag to pan, wheel to zoom, click to
// ABOUTME: seek, click a run's name to make it the reference), and a table of checkpoint deltas and hold statistics.

use crate::compare::{checkpoint_deltas, delta_text, inputs_at};
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use inputscope::TimeView;
use std::collections::HashMap;
use std::sync::Arc;
use tmreplay::format_race_time;
use tmreplay::gap::TimeWarp;
use tmreplay::track::{tick_of, Channel, InputTrack, TICK_MS};
use tmtools_core::{color_swatch, setting, Module, RenderState, Session, Settings};

const ROW_H: f32 = 10.0;
const LANE_H: f32 = 4.0 * ROW_H;
const LANE_GAP: f32 = 6.0;
const GUTTER: f32 = 170.0;
const AXIS_H: f32 = 20.0;
const GAS: Color32 = Color32::from_rgb(63, 182, 122);
const BRAKE: Color32 = Color32::from_rgb(229, 72, 77);
const STEER: Color32 = Color32::from_rgb(255, 210, 63);
const RESPAWN: Color32 = Color32::from_rgb(200, 90, 255);
const CHECKPOINT: Color32 = Color32::from_rgb(90, 180, 255);
const AHEAD: Color32 = Color32::from_rgb(47, 214, 123);
const BEHIND: Color32 = Color32::from_rgb(255, 120, 90);

fn channel_color(channel: Channel) -> Color32 {
    match channel {
        Channel::Left | Channel::Right => STEER,
        Channel::Gas => GAS,
        Channel::Brake => BRAKE,
    }
}

fn delta_label(ms: i32) -> RichText {
    RichText::new(delta_text(ms)).monospace().color(if ms < 0 { AHEAD } else if ms > 0 { BEHIND } else { Color32::GRAY })
}

fn run_identity(session: &Session, run: usize) -> usize {
    (Arc::as_ptr(&session.files()[session.runs()[run].file].bytes) as usize) ^ session.runs()[run].ghost
}

/// What a click in the lanes asks for
enum LaneClick {
    Seek(f64),
    Focus(usize),
}

pub struct RunCompareModule {
    view: TimeView,
    follow: bool,
    fit_pending: bool,
    /// Draw each run's inputs where its car was on the track, through a time warp to the reference, instead of at its
    /// race time
    align_position: bool,
    /// Warps from a run's times to the reference's, by (reference, run) identity
    warps: HashMap<(usize, usize), Arc<TimeWarp>>,
}

impl Default for RunCompareModule {
    fn default() -> Self {
        Self { view: TimeView::default(), follow: true, fit_pending: false, align_position: false, warps: HashMap::new() }
    }
}

impl Module for RunCompareModule {
    fn name(&self) -> &str {
        "Run Compare"
    }

    fn description(&self) -> &str {
        "Every run on the focused run's map as input lanes on one axis, with checkpoint deltas and hold statistics"
    }

    fn save_settings(&self, s: &mut Settings) {
        s.insert("runcompare.follow".into(), self.follow.to_string());
        s.insert("runcompare.align_position".into(), self.align_position.to_string());
        s.insert("runcompare.ms_per_px".into(), self.view.ms_per_px.to_string());
    }

    fn load_settings(&mut self, s: &Settings) {
        self.follow = setting(s, "runcompare.follow").unwrap_or(self.follow);
        self.align_position = setting(s, "runcompare.align_position").unwrap_or(self.align_position);
        if let Some(scale) = setting::<f64>(s, "runcompare.ms_per_px").filter(|v| v.is_finite() && *v > 0.0) {
            self.view.zoom_about(scale / self.view.ms_per_px, 0.0);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, session: &mut Session, _wgpu: Option<&RenderState>) {
        let Some(focus) = session.focus() else {
            ui.centered_and_justified(|ui| ui.label("Open replays of one map to compare their inputs."));
            return;
        };
        // The reference comes first; runs without inputs have nothing to draw
        let runs: Vec<usize> = session.runs_on_map_of(focus).into_iter().filter(|&r| session.runs()[r].track.is_some()).collect();
        self.toolbar(ui, session, focus, runs.len());
        ui.add_space(6.0);
        if runs.is_empty() {
            ui.label("This run has no recorded inputs.");
            return;
        }

        let warps = self.warps_for(session, &runs);
        let click = self.lanes(ui, session, &runs, &warps);
        ui.add_space(10.0);
        let table_focus = egui::ScrollArea::both().id_salt("runcompare-table").auto_shrink(false).show(ui, |ui| stat_table(ui, session, &runs)).inner;

        match click {
            Some(LaneClick::Seek(t)) => {
                session.pause();
                session.seek(t);
            }
            Some(LaneClick::Focus(run)) => session.set_focus(run),
            None => {}
        }
        if let Some(run) = table_focus {
            session.set_focus(run);
        }
    }
}

impl RunCompareModule {
    fn toolbar(&mut self, ui: &mut egui::Ui, session: &Session, focus: usize, count: usize) {
        tmtools_core::toolbar(ui, |ui| {
            ui.label("Reference");
            color_swatch(ui, session.runs()[focus].color);
            ui.strong(&session.runs()[focus].label);
            ui.label(RichText::new(format!("{count} run{} on this map", if count == 1 { "" } else { "s" })).weak());
            ui.separator();
            ui.checkbox(&mut self.align_position, "Align by track position")
                .on_hover_text("Draw every run's inputs where its car was on the track, so inputs for the same corner line up with the reference's");
            ui.checkbox(&mut self.follow, "Follow playhead");
            if ui.button("Fit run").clicked() {
                self.fit_pending = true;
            }
            if ui.button("Ticks").on_hover_text("Zoom in until every 10 ms tick is a column").clicked() {
                self.view.zoom_about((10.0 / 12.0) / self.view.ms_per_px, 0.0);
            }
            ui.label(RichText::new("Hide runs in the run list; click a run's name to make it the reference").weak().small());
        });
    }

    /// Each run's warp onto the reference when aligning by position; None for the reference, when not aligning, or
    /// when the runs never meet
    fn warps_for(&mut self, session: &Session, runs: &[usize]) -> Vec<Option<Arc<TimeWarp>>> {
        let reference = runs[0];
        runs.iter()
            .map(|&run| {
                if !self.align_position || run == reference {
                    return None;
                }
                let key = (run_identity(session, reference), run_identity(session, run));
                let warp = self.warps.entry(key).or_insert_with(|| Arc::new(TimeWarp::new(&session.ghost(reference).samples, &session.ghost(run).samples)));
                Some(warp.clone()).filter(|w| !w.is_empty())
            })
            .collect()
    }

    /// Draws one lane per run on the shared axis; returns a seek or a new reference when clicked
    fn lanes(&mut self, ui: &mut egui::Ui, session: &Session, runs: &[usize], warps: &[Option<Arc<TimeWarp>>]) -> Option<LaneClick> {
        let height = runs.len() as f32 * (LANE_H + LANE_GAP) + AXIS_H;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click_and_drag());
        let lane = Rect::from_min_max(Pos2::new(rect.left() + GUTTER, rect.top()), rect.right_bottom());
        let width = lane.width() as f64;

        if self.fit_pending {
            self.view.fit(session.ghost(runs[0]).duration_ms() as f64, width);
            self.fit_pending = false;
            self.follow = false;
        }
        if response.dragged() {
            self.view.pan_px(response.drag_delta().x as f64);
            self.follow = false;
        }
        if response.hovered() {
            let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta()));
            let anchor = response.hover_pos().map_or(width / 2.0, |p| (p.x - lane.left()) as f64);
            if scroll.y != 0.0 {
                self.view.zoom_about((-scroll.y as f64 * 0.004).exp(), anchor);
            }
            if zoom != 1.0 {
                self.view.zoom_about(1.0 / zoom as f64, anchor);
            }
            if scroll.x != 0.0 {
                self.view.pan_px(scroll.x as f64);
            }
        }
        if self.follow {
            self.view.follow(session.playback().time_ms, width);
        }

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, Color32::from_gray(22));
        let x = |t: f64| lane.left() + self.view.x_of(t) as f32;
        let (from, to) = (self.view.start_ms, self.view.time_at(width));
        let small = FontId::proportional(10.5);
        let tiny = FontId::proportional(8.5);
        let rows_bottom = rect.bottom() - AXIS_H;

        let step = self.view.label_step_ms(70.0);
        let mut t = (from / step as f64).ceil() as i64 * step;
        while (t as f64) <= to {
            let px = x(t as f64);
            painter.line_segment([Pos2::new(px, rect.top()), Pos2::new(px, rows_bottom)], Stroke::new(1.0, Color32::from_gray(50)));
            if t >= 0 {
                painter.text(Pos2::new(px, rows_bottom + 3.0), Align2::CENTER_TOP, format_race_time(t), small.clone(), Color32::from_gray(170));
            }
            t += step;
        }

        let reference_time = session.ghost(runs[0]).race_time_ms;
        let mut top = rect.top();
        for (i, &run) in runs.iter().enumerate() {
            let track = session.runs()[run].track.as_ref().expect("lanes have tracks");
            let warp = warps[i].as_ref();
            let x = |t: f64| x(warp.map_or(t, |w| w.to_focus(t as f32) as f64));
            let (from, to) = warp.map_or((from, to), |w| (w.to_other(from as f32) as f64, w.to_other(to as f32) as f64));
            let group = Rect::from_min_max(Pos2::new(rect.left(), top), Pos2::new(rect.right(), top + LANE_H));
            painter.rect_filled(Rect::from_min_size(group.min, Vec2::new(4.0, group.height())), 0.0, session.runs()[run].color);

            // Gutter: the run's name, its finish against the reference, and the channel initials
            let name = if i == 0 { format!("REF  {}", session.runs()[run].label) } else { session.runs()[run].label.clone() };
            let name = painter.layout(name, small.clone(), if i == 0 { Color32::WHITE } else { Color32::from_gray(200) }, GUTTER - 30.0);
            painter.galley(Pos2::new(rect.left() + 10.0, group.top() + 2.0), name, Color32::WHITE);
            let finish = session.ghost(run).race_time_ms.zip(reference_time).filter(|_| i > 0);
            if let Some((own, reference)) = finish {
                let ms = own - reference;
                let color = if ms < 0 { AHEAD } else if ms > 0 { BEHIND } else { Color32::GRAY };
                painter.text(Pos2::new(rect.left() + 10.0, group.bottom() - 2.0), Align2::LEFT_BOTTOM, delta_text(ms), small.clone(), color);
            }

            for (row, channel) in Channel::ALL.into_iter().enumerate() {
                let row_rect = Rect::from_min_size(Pos2::new(lane.left(), top + row as f32 * ROW_H), Vec2::new(lane.width(), ROW_H));
                if row % 2 == 0 {
                    painter.rect_filled(row_rect, 0.0, Color32::from_white_alpha(6));
                }
                let initial = &channel.label()[..1];
                painter.text(Pos2::new(lane.left() - 6.0, row_rect.center().y), Align2::RIGHT_CENTER, initial, tiny.clone(), channel_color(channel));
                draw_channel(&painter, track, channel, row_rect, &x, from, to);
            }
            for &respawn in &track.respawns {
                let px = x(respawn as f64);
                painter.line_segment([Pos2::new(px, group.top()), Pos2::new(px, group.bottom())], Stroke::new(2.0, RESPAWN));
            }
            for cp in session.ghost(run).checkpoints.iter().filter_map(|c| c.time_ms) {
                let px = x(cp as f64);
                painter.line_segment([Pos2::new(px, group.top()), Pos2::new(px, group.bottom())], Stroke::new(1.0, CHECKPOINT));
            }
            top += LANE_H + LANE_GAP;
        }

        let tick = session.tick_ms() as f64;
        let tick_rect = Rect::from_min_max(Pos2::new(x(tick), rect.top()), Pos2::new(x(tick + TICK_MS as f64).max(x(tick) + 1.0), rows_bottom));
        painter.rect_filled(tick_rect, 0.0, Color32::from_white_alpha(28));
        let now = x(session.playback().time_ms);
        painter.line_segment([Pos2::new(now, rect.top()), Pos2::new(now, rect.bottom())], Stroke::new(1.5, Color32::WHITE));

        // Hover: every run's inputs at the tick under the pointer, warped runs read where their car was at that spot
        if let Some(pos) = response.hover_pos().filter(|p| p.x >= lane.left()) {
            let at = tick_of(self.view.time_at((pos.x - lane.left()) as f64).max(0.0));
            painter.line_segment([Pos2::new(x(at as f64), rect.top()), Pos2::new(x(at as f64), rows_bottom)], Stroke::new(1.0, Color32::from_white_alpha(90)));
            response.clone().on_hover_ui_at_pointer(|ui| {
                ui.strong(format!("{}  (tick {})", format_race_time(at as i64), at / TICK_MS));
                for (i, &run) in runs.iter().enumerate() {
                    let track = session.runs()[run].track.as_ref().expect("lanes have tracks");
                    let (run_at, note) = match &warps[i] {
                        Some(w) => {
                            let t = tick_of(w.to_other(at as f32).max(0.0) as f64);
                            (t, format!(" (at {})", format_race_time(t as i64)))
                        }
                        None => (at, String::new()),
                    };
                    ui.horizontal(|ui| {
                        color_swatch(ui, session.runs()[run].color);
                        ui.label(format!("{}{note}", inputs_at(track, run_at)));
                    });
                }
            });
        }

        if !response.clicked() {
            return None;
        }
        let pos = response.interact_pointer_pos()?;
        if pos.x >= lane.left() {
            return Some(LaneClick::Seek(tick_of(self.view.time_at((pos.x - lane.left()) as f64).max(0.0)) as f64));
        }
        let index = ((pos.y - rect.top()) / (LANE_H + LANE_GAP)) as usize;
        runs.get(index).filter(|_| index > 0).map(|&run| LaneClick::Focus(run))
    }
}

/// Fills a channel's row: each step to the share held
fn draw_channel(painter: &egui::Painter, track: &InputTrack, channel: Channel, row: Rect, x: &impl Fn(f64) -> f32, from: f64, to: f64) {
    let color = channel_color(channel);
    let steps = track.steps(channel);
    let first = steps.partition_point(|s| (s.time_ms as f64) <= from).saturating_sub(1);
    for (i, step) in steps.iter().enumerate().skip(first) {
        if step.time_ms as f64 > to {
            break;
        }
        if step.value <= 0.0 {
            continue;
        }
        let next = steps.get(i + 1).map_or(track.end_ms, |s| s.time_ms);
        let left = x(step.time_ms as f64).max(row.left());
        let right = x(next as f64).min(row.right());
        if right <= left {
            continue;
        }
        let bar = (row.height() - 2.0) * step.value;
        painter.rect_filled(Rect::from_min_max(Pos2::new(left, row.bottom() - 1.0 - bar), Pos2::new(right, row.bottom() - 1.0)), 0.0, color);
    }
}

/// One row per run: finish and checkpoints against the reference, then each channel's holds; returns a run to make
/// the reference when its name is clicked
fn stat_table(ui: &mut egui::Ui, session: &Session, runs: &[usize]) -> Option<usize> {
    let reference = session.ghost(runs[0]);
    let checkpoints = runs.iter().map(|&r| session.ghost(r).checkpoints.len()).max().unwrap_or(0);
    let mut focus = None;
    ui.heading("Comparison");
    ui.label(RichText::new("The reference shows its times; other runs show their difference to it, green ahead and red behind").small().weak());
    egui::Grid::new("runcompare-stats").striped(true).show(ui, |ui| {
        ui.strong("Run");
        ui.strong("Finish");
        for c in 1..=checkpoints {
            ui.strong(format!("CP{c}"));
        }
        for channel in [Channel::Gas, Channel::Brake, Channel::Left, Channel::Right] {
            ui.strong(RichText::new(channel.label()).color(channel_color(channel))).on_hover_text("Holds and total time held");
        }
        ui.strong("Steer/s").on_hover_text("Steering changes per second");
        ui.strong("Respawns");
        ui.end_row();

        for (i, &run) in runs.iter().enumerate() {
            let ghost = session.ghost(run);
            let track = session.runs()[run].track.as_ref().expect("rows have tracks");
            ui.horizontal(|ui| {
                color_swatch(ui, session.runs()[run].color);
                let label = &session.runs()[run].label;
                if i == 0 {
                    ui.strong(label);
                } else if ui.link(label).on_hover_text("Make this run the reference").clicked() {
                    focus = Some(run);
                }
            });
            match (i, ghost.race_time_ms, reference.race_time_ms) {
                (0, Some(t), _) => ui.monospace(format_race_time(t as i64)),
                (_, Some(t), Some(r)) => ui.label(delta_label(t - r)),
                (_, Some(t), None) => ui.monospace(format_race_time(t as i64)),
                _ => ui.label("-"),
            };
            let deltas = checkpoint_deltas(&reference.checkpoints, &ghost.checkpoints);
            for c in 0..checkpoints {
                if i == 0 {
                    ui.monospace(ghost.checkpoints.get(c).and_then(|c| c.time_ms).map_or("-".into(), |t| format_race_time(t as i64)));
                } else {
                    match deltas.get(c).copied().flatten() {
                        Some(ms) => ui.label(delta_label(ms)),
                        None => ui.label("-"),
                    };
                }
            }
            for channel in [Channel::Gas, Channel::Brake, Channel::Left, Channel::Right] {
                let s = track.stats(channel);
                ui.monospace(format!("{} / {:.2} s", s.count, s.total_ms as f64 / 1000.0));
            }
            ui.monospace(format!("{:.1}", track.steer_changes_per_second()));
            ui.monospace(track.respawns.len().to_string());
            ui.end_row();
        }
    });
    focus
}
