// ABOUTME: tmtools application shell: an eframe window (or browser canvas) with a module tab bar, the loaded files and
// ABOUTME: runs, and the playback bar every module shares. Register additional modules in the registry in create_app.

mod fonts;
#[cfg(not(target_arch = "wasm32"))]
mod library;
#[cfg(not(target_arch = "wasm32"))]
mod screenshot;

use eframe::egui;
use std::path::PathBuf;
use tmreplay::format_race_time;
use tmtools_core::theme::{self, FINISH, INK, INK_RAISED, INK_SOFT, TEXT, WEAK};
use tmtools_core::{color_swatch, icon_button, section, Icon, Module, SavedSession, Session, Settings, SPEEDS};

// Where the chosen asset folder and the last session are remembered between launches
const ASSETS_KEY: &str = "assets_dir";
const SESSION_KEY: &str = "session";

struct TmtoolsApp {
    modules: Vec<Box<dyn Module>>,
    active: usize,
    session: Session,
    #[cfg(not(target_arch = "wasm32"))]
    screenshot: Option<screenshot::Screenshot>,
    #[cfg(not(target_arch = "wasm32"))]
    library: library::LibraryWindow,
    /// Files picked or dropped in the browser, which reads them asynchronously
    #[cfg(target_arch = "wasm32")]
    opened: (std::sync::mpsc::Sender<OpenedFile>, std::sync::mpsc::Receiver<OpenedFile>),
    /// The asset export hosted next to the page, once the browser has found and read it
    #[cfg(target_arch = "wasm32")]
    hosted_assets: std::sync::mpsc::Receiver<Result<tmassets::AssetStore, String>>,
}

/// A file the browser has read: its name and contents
#[cfg(target_arch = "wasm32")]
type OpenedFile = (String, Vec<u8>);

/// What the file list asks the shell for
enum Request {
    Open,
    #[cfg(not(target_arch = "wasm32"))]
    Library,
}

impl eframe::App for TmtoolsApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let wgpu = frame.wgpu_render_state().cloned();
        self.session.advance(ctx.input(|i| i.stable_dt) as f64);
        if self.session.playback().playing {
            ctx.request_repaint();
        }
        if self.session.poll_loads() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        #[cfg(target_arch = "wasm32")]
        while let Ok((name, bytes)) = self.opened.1.try_recv() {
            self.session.load_bytes(name, bytes, None);
        }
        #[cfg(target_arch = "wasm32")]
        if let Ok(hosted) = self.hosted_assets.try_recv() {
            match hosted {
                Ok(store) => {
                    let environments = store.collections().map_or(0, |c| c.len());
                    self.session.status = Some(format!("Game assets: {environments} environments from this site"));
                    self.session.assets = Some(std::sync::Arc::new(store));
                }
                Err(e) => self.session.status = Some(format!("This site's game assets couldn't be read: {e}")),
            }
        }
        self.handle_dropped_files(&ctx);
        self.handle_keys(&ctx);

        egui::Panel::top("tmtools-tabs").frame(egui::Frame::new().fill(theme::NIGHT).inner_margin(egui::Margin::symmetric(12, 8))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("TMTools").size(18.0).strong().color(FINISH));
                ui.add_space(12.0);
                for (i, m) in self.modules.iter().enumerate() {
                    let tab = ui.selectable_label(self.active == i, egui::RichText::new(m.name()).size(14.0));
                    if tab.on_hover_text(m.description()).clicked() {
                        self.active = i;
                    }
                }
            });
        });

        egui::Panel::bottom("tmtools-playback")
            .frame(egui::Frame::new().fill(theme::NIGHT).inner_margin(egui::Margin::symmetric(12, 8)))
            .show(ui, |ui| playback_bar(ui, &mut self.session));

        egui::Panel::left("tmtools-runs").default_size(270.0).resizable(true).show(ui, |ui| {
            #[cfg(not(target_arch = "wasm32"))]
            egui::Panel::bottom("tmtools-assets").show(ui, |ui| assets_panel(ui, &mut self.session));
            match runs_panel(ui, &mut self.session) {
                Some(Request::Open) => self.open_files(&ctx),
                #[cfg(not(target_arch = "wasm32"))]
                Some(Request::Library) => {
                    self.library.open = true;
                    self.library.refresh();
                }
                None => {}
            }
        });
        #[cfg(not(target_arch = "wasm32"))]
        self.library.ui(&ctx, &mut self.session);

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(m) = self.modules.get_mut(self.active) {
                m.ui(ui, &mut self.session, wgpu.as_ref());
            }
        });

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(shot) = &mut self.screenshot {
            shot.update(&ctx);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        // Scripted screenshot runs must not replace the session someone was working in
        #[cfg(not(target_arch = "wasm32"))]
        if self.screenshot.is_some() {
            return;
        }
        if let Some(root) = self.session.assets.as_ref().and_then(|store| store.root()) {
            storage.set_string(ASSETS_KEY, root.display().to_string());
        }
        let mut saved = self.session.save();
        saved.active_tab = self.active;
        // The user and password stay in memory for this run only; the saved session is plain text
        #[cfg(not(target_arch = "wasm32"))]
        saved.settings.insert("shell.library_url".into(), library::split_credentials(&self.library.url).0);
        for m in &self.modules {
            m.save_settings(&mut saved.settings);
        }
        storage.set_string(SESSION_KEY, saved.to_json());
    }
}

impl TmtoolsApp {
    #[cfg(not(target_arch = "wasm32"))]
    fn open_assets(&mut self, dir: &std::path::Path) {
        if let Err(e) = self.session.open_assets(dir) {
            self.session.status = Some(e);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn open_files(&mut self, _ctx: &egui::Context) {
        if let Some(paths) = rfd::FileDialog::new().add_filter("Gbx", &["gbx", "Gbx", "GBX"]).pick_files() {
            for path in paths {
                self.session.load_path_in_background(path);
            }
        }
    }

    /// Opens the browser's file chooser through a file input; the click that asked for it still counts as the user's
    /// gesture, which browsers require. The files are read asynchronously and arrive through `opened`.
    #[cfg(target_arch = "wasm32")]
    fn open_files(&mut self, ctx: &egui::Context) {
        use wasm_bindgen::JsCast;
        let Some(input) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.create_element("input").ok()) else { return };
        let input: web_sys::HtmlInputElement = input.unchecked_into();
        input.set_type("file");
        input.set_multiple(true);
        input.set_accept(".gbx,.Gbx,.GBX");
        let sender = self.opened.0.clone();
        let ctx = ctx.clone();
        let chosen = input.clone();
        // Freed once it runs; a cancelled chooser never runs it, leaving one small closure behind
        let on_change = wasm_bindgen::closure::Closure::once_into_js(move || {
            let Some(files) = chosen.files() else { return };
            for file in (0..files.length()).filter_map(|i| files.get(i)) {
                let (sender, ctx) = (sender.clone(), ctx.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    let name = file.name();
                    match wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
                        // The receiver lives as long as the app
                        Ok(buffer) => {
                            let _ = sender.send((name, js_sys::Uint8Array::new(&buffer).to_vec()));
                        }
                        Err(e) => web_sys::console::error_2(&format!("Couldn't read {name}").into(), &e),
                    }
                    ctx.request_repaint();
                });
            }
        });
        input.set_onchange(Some(on_change.unchecked_ref()));
        input.click();
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        for path in dropped {
            self.session.load_path_in_background(path);
        }
    }

    /// The browser reads dropped files asynchronously; they arrive through `opened`, as picked files do
    #[cfg(target_arch = "wasm32")]
    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        for file in ctx.input(|i| i.raw.dropped_files.clone()) {
            let sender = self.opened.0.clone();
            let ctx = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let name = file.path().to_string_lossy().into_owned();
                match file.bytes_async().await {
                    Ok(bytes) => {
                        let _ = sender.send((name, bytes));
                    }
                    Err(e) => web_sys::console::error_1(&format!("Couldn't read {name}: {e}").into()),
                }
                ctx.request_repaint();
            });
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let pressed = |key| ctx.input(|i| i.key_pressed(key));
        if pressed(egui::Key::Space) {
            self.session.toggle_play();
        }
        if pressed(egui::Key::Comma) {
            self.session.step_ticks(-1);
        }
        if pressed(egui::Key::Period) {
            self.session.step_ticks(1);
        }
        if pressed(egui::Key::Home) {
            self.session.seek(0.0);
        }
    }
}

/// The loaded files and their runs; returns what was asked of the shell
fn runs_panel(ui: &mut egui::Ui, session: &mut Session) -> Option<Request> {
    let mut request = None;
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        section(ui, "Files");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            #[cfg(not(target_arch = "wasm32"))]
            if ui.button("Library...").on_hover_text("Open replays from a gbx-tools-3d-node replay service").clicked() {
                request = Some(Request::Library);
            }
            if ui.button("Open...").on_hover_text("Open replays or any Gbx file; you can also drop files on the window").clicked() {
                request = Some(Request::Open);
            }
        });
    });
    if let Some(status) = &session.status {
        ui.label(egui::RichText::new(status).small().weak());
    }
    ui.add_space(4.0);

    if session.files().is_empty() {
        ui.add_space(20.0);
        let hint = if cfg!(target_arch = "wasm32") { "Drop .Replay.Gbx files here\nor use Open." } else { "Drop .Replay.Gbx files here\nor use Open or Library." };
        ui.vertical_centered(|ui| ui.label(egui::RichText::new(hint).color(WEAK)));
        return request;
    }

    if session.runs().len() > 1 {
        ui.horizontal(|ui| {
            if ui.small_button("Select all").on_hover_text("Show every run").clicked() {
                session.set_all_visible(true);
            }
            if ui.small_button("Select none").on_hover_text("Hide every run").clicked() {
                session.set_all_visible(false);
            }
        });
        ui.add_space(4.0);
    }

    let mut remove = None;
    // Clicks on a run, applied after the list: (run, Some(visible)) for its checkbox, (run, None) to focus it
    let mut clicked = None;
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        for (f, file) in session.files().iter().enumerate() {
            // One card per file: its map, where it comes from, and its runs
            egui::Frame::new().fill(INK_RAISED).corner_radius(6).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let path = file.path.as_ref().map_or_else(|| file.name.clone(), |p| p.display().to_string());
                    ui.label(egui::RichText::new(file.title()).strong().color(TEXT)).on_hover_text(path);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, Icon::Close, 18.0, false, "Close this file").clicked() {
                            remove = Some(f);
                        }
                    });
                });
                let detail = match &file.replay {
                    Ok(replay) => format!("{}  {}", replay.map.environment.as_deref().unwrap_or(""), file.name),
                    Err(_) => "Not a replay; open it in the Gbx Inspector".into(),
                };
                ui.label(egui::RichText::new(detail.trim()).small().weak());
                for r in 0..session.runs().len() {
                    if session.runs()[r].file != f {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        let mut visible = session.runs()[r].visible;
                        if ui.checkbox(&mut visible, "").on_hover_text("Show this run").changed() {
                            clicked = Some((r, Some(visible)));
                        }
                        color_swatch(ui, session.runs()[r].color);
                        let focused = session.focus() == Some(r);
                        if ui.selectable_label(focused, &session.runs()[r].label).on_hover_text("Focus this run").clicked() {
                            clicked = Some((r, None));
                        }
                    });
                }
            });
            ui.add_space(6.0);
        }
    });
    match clicked {
        Some((r, Some(visible))) => session.set_visible(r, visible),
        Some((r, None)) => session.set_focus(r),
        None => {}
    }
    if let Some(f) = remove {
        session.remove_file(f);
    }
    request
}

/// The asset export setting, at the foot of the side panel
#[cfg(not(target_arch = "wasm32"))]
fn assets_panel(ui: &mut egui::Ui, session: &mut Session) {
    ui.add_space(6.0);
    section(ui, "Game assets");
    match &session.assets {
        Some(store) => {
            ui.label(egui::RichText::new(store.root().map(|r| r.display().to_string()).unwrap_or_default()).small().weak());
        }
        None => {
            ui.label(egui::RichText::new("Not set. Choose a gbx-tools-3d asset export to draw maps with real meshes and textures.").small().weak());
        }
    }
    if ui.button("Choose asset folder...").clicked() {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            if let Err(e) = session.open_assets(&dir) {
                session.status = Some(e);
            }
        }
    }
    ui.add_space(4.0);
}

fn playback_bar(ui: &mut egui::Ui, session: &mut Session) {
    ui.horizontal(|ui| {
        if icon_button(ui, Icon::ToStart, 26.0, false, "Back to the start (Home)").clicked() {
            session.seek(0.0);
        }
        if icon_button(ui, Icon::StepBack, 26.0, false, "Back one tick (,)").clicked() {
            session.step_ticks(-1);
        }
        let (icon, tip) = if session.playback().playing { (Icon::Pause, "Pause (Space)") } else { (Icon::Play, "Play (Space)") };
        if icon_button(ui, icon, 36.0, true, tip).clicked() {
            session.toggle_play();
        }
        if icon_button(ui, Icon::StepForward, 26.0, false, "Forward one tick (.)").clicked() {
            session.step_ticks(1);
        }
        ui.add_space(8.0);

        let duration = session.duration_ms();
        ui.label(egui::RichText::new(format_race_time(session.tick_ms() as i64)).monospace().size(20.0).color(TEXT));
        ui.label(egui::RichText::new(format!("/ {}", format_race_time(duration as i64))).monospace().color(WEAK));
        ui.label(egui::RichText::new(format!("tick {}", session.tick_ms() / 10)).small().color(WEAK));
        ui.add_space(8.0);

        let current = session.playback().speed;
        egui::ComboBox::from_id_salt("speed").width(64.0).selected_text(format!("{current}x")).show_ui(ui, |ui| {
            for speed in SPEEDS {
                if ui.selectable_label(current == speed, format!("{speed}x")).clicked() {
                    session.set_speed(speed);
                }
            }
        });
        ui.add_space(8.0);
        timeline(ui, session, duration);
    });
}

/// The scrubber: progress in yellow, the focused run's checkpoints as marks; click or drag to seek
fn timeline(ui: &mut egui::Ui, session: &mut Session, duration: f64) {
    let width = ui.available_width().max(80.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::click_and_drag());
    let painter = ui.painter_at(rect.expand(8.0));
    let track = egui::Rect::from_center_size(rect.center(), egui::vec2(rect.width() - 12.0, 6.0));
    let x_of = |ms: f64| track.left() + (ms / duration.max(1.0)) as f32 * track.width();

    painter.rect_filled(track, 3.0, INK_SOFT);
    let done = egui::Rect::from_min_max(track.min, egui::pos2(x_of(session.playback().time_ms), track.max.y));
    painter.rect_filled(done, 3.0, FINISH.gamma_multiply(0.8));
    if let Some(focus) = session.focus() {
        for t in session.ghost(focus).checkpoints.iter().filter_map(|c| c.time_ms) {
            let x = x_of(t as f64);
            painter.line_segment([egui::pos2(x, track.top() - 6.0), egui::pos2(x, track.bottom() + 6.0)], egui::Stroke::new(2.0, TEXT));
        }
    }
    painter.circle(egui::pos2(x_of(session.playback().time_ms), track.center().y), 8.0, FINISH, egui::Stroke::new(2.0, INK));

    if let Some(pos) = response.interact_pointer_pos().filter(|_| response.clicked() || response.dragged()) {
        let fraction = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64;
        session.seek(fraction * duration);
    }
    if let Some(pos) = response.hover_pos() {
        let fraction = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64;
        response.on_hover_text_at_pointer(format_race_time((fraction * duration) as i64));
    }
}

/// What the command line asks for: replay or Gbx paths, plus --tab NAME, --time MS, --focus N, --assets DIR,
/// --library (open the replay library window), and --set module.setting=value (a module setting, as saved)
#[derive(Default)]
struct Args {
    paths: Vec<PathBuf>,
    settings: Settings,
    tab: Option<String>,
    time: Option<f64>,
    focus: Option<usize>,
    #[cfg(not(target_arch = "wasm32"))]
    assets: Option<PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    library: bool,
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_args() -> Args {
    let mut parsed = Args::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--tab" => parsed.tab = args.next(),
            "--time" => parsed.time = args.next().and_then(|t| t.parse::<f64>().ok()),
            "--focus" => parsed.focus = args.next().and_then(|f| f.parse::<usize>().ok()),
            "--assets" => parsed.assets = args.next().map(PathBuf::from),
            "--library" => parsed.library = true,
            "--set" => {
                if let Some((key, value)) = args.next().as_deref().and_then(|kv| kv.split_once('=')) {
                    parsed.settings.insert(key.to_owned(), value.to_owned());
                }
            }
            path => parsed.paths.push(PathBuf::from(path)),
        }
    }
    parsed
}

/// The last session first, then the command line, which wins: files given there replace the remembered ones
fn start_session(app: &mut TmtoolsApp, saved: Option<SavedSession>, args: Args) {
    // Module settings: the saved ones with the command line's on top
    if saved.is_some() || !args.settings.is_empty() {
        let mut settings = saved.as_ref().map(|s| s.settings.clone()).unwrap_or_default();
        settings.extend(args.settings.clone());
        for m in &mut app.modules {
            m.load_settings(&settings);
        }
    }
    if let Some(saved) = &saved {
        app.active = saved.active_tab.min(app.modules.len().saturating_sub(1));
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(url) = saved.settings.get("shell.library_url") {
            app.library.url = url.clone();
        }
        app.session.restore(saved, args.paths.is_empty());
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(dir) = &args.assets {
        app.open_assets(dir);
    }
    for path in &args.paths {
        app.session.load_path(path);
    }
    if let Some(name) = &args.tab {
        let wanted = name.to_lowercase();
        app.active = app.modules.iter().position(|m| m.name().to_lowercase().contains(&wanted)).unwrap_or(app.active);
    }
    if let Some(f) = args.focus {
        app.session.set_focus(f);
    }
    if let Some(t) = args.time {
        app.session.seek(t);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if args.library {
        app.library.open = true;
        app.library.refresh();
    }
}

/// The app with its modules, the remembered session, and what `args` asks for
fn create_app(cc: &eframe::CreationContext, args: Args) -> TmtoolsApp {
    fonts::add_unicode_fallback(&cc.egui_ctx);
    theme::apply(&cc.egui_ctx);
    let modules: Vec<Box<dyn Module>> = vec![
        Box::new(inputscope::InputScopeModule::default()),
        Box::new(telemetry::TelemetryModule::default()),
        Box::new(trajmap::TrajMapModule::default()),
        Box::new(runreport::RunReportModule::default()),
        Box::new(replayview::ReplayViewModule::default()),
        Box::new(gbxinspect::GbxInspectModule::default()),
        Box::new(mapedit::MapEditModule::default()),
        Box::new(runcompare::RunCompareModule::default()),
    ];
    let mut app = TmtoolsApp {
        modules,
        active: 0,
        session: Session::default(),
        #[cfg(not(target_arch = "wasm32"))]
        screenshot: screenshot::Screenshot::from_env(),
        #[cfg(not(target_arch = "wasm32"))]
        library: library::LibraryWindow::default(),
        #[cfg(target_arch = "wasm32")]
        opened: std::sync::mpsc::channel(),
        #[cfg(target_arch = "wasm32")]
        hosted_assets: find_hosted_assets(&cc.egui_ctx),
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        // The asset folder comes from the environment, else the one chosen last time; --assets overrides both
        let remembered = std::env::var_os("TMTOOLS_ASSETS_DIR").map(PathBuf::from).or_else(|| cc.storage.and_then(|s| s.get_string(ASSETS_KEY)).map(PathBuf::from));
        if let Some(dir) = remembered {
            app.open_assets(&dir);
        }
    }
    let saved = cc.storage.and_then(|s| s.get_string(SESSION_KEY)).and_then(|j| SavedSession::from_json(&j));
    // Screenshot runs start clean, so they show exactly what the command line asks for
    #[cfg(not(target_arch = "wasm32"))]
    let saved = saved.filter(|_| app.screenshot.is_none());
    start_session(&mut app, saved, args);
    app
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1400.0, 860.0]).with_title("TMTools").with_drag_and_drop(true),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native("tmtools", options, Box::new(|cc| Ok(Box::new(create_app(cc, parse_args())))))
}

/// Looks for an asset export under api/ next to the page; it arrives through the receiver when there is one
#[cfg(target_arch = "wasm32")]
fn find_hosted_assets(ctx: &egui::Context) -> std::sync::mpsc::Receiver<Result<tmassets::AssetStore, String>> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let ctx = ctx.clone();
    wasm_bindgen_futures::spawn_local(async move {
        if let Some(hosted) = tmassets::AssetStore::open_hosted().await.transpose() {
            let _ = sender.send(hosted);
            ctx.request_repaint();
        }
    });
    receiver
}

/// In the browser: draws into the page's canvas with id "tmtools"
#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast;
    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("tmtools"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("the page has a canvas with id tmtools");
        let started = eframe::WebRunner::new().start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(create_app(cc, Args::default()))))).await;
        if let Err(e) = started {
            web_sys::console::error_1(&e);
        }
    });
}
