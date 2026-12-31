//! Main application: Impulse-shell layout (top bar / sidebar / status strip),
//! engine lifecycle, event polling, and the four restyled tab bodies.
//! Design language: `UI_IMPULSE.md` + `src/theme.rs`.

use std::{
    collections::{BTreeMap, VecDeque},
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use eframe::egui;

use crate::{
    cli_spec::{self, ArgSpec, ArgValue, Kind},
    fonts,
    runner::{EngineEvent, EngineRun, Stream},
    settings::{Settings, WindowPosition, resolve_engine_path},
    sysstats::{self, SysSample},
    telemetry::{self, SpeedTracker},
    theme::{self, color},
    tray::{self, Tray, TrayAction},
};

const MAX_LOG_LINES: usize = 4000;

/// Debounce for the settings.json write: argument edits, engine-path edits and
/// window resizes mark the settings dirty and land on disk this long after the
/// last change. Lifecycle events (engine start/stop, preset load) and app
/// shutdown (`App::on_exit`) write immediately.
const SETTINGS_SAVE_DELAY: Duration = Duration::from_millis(500);

/// The only engine subcommand the GUI drives. The serve/chat selector was
/// removed: `serve` is the default (and only) command, fixed at compile time.
const COMMAND: &str = "serve";

/// Impulse shell metrics (UI_IMPULSE.md §1.5): header 52, status bar 30.
const TOP_BAR_HEIGHT: f32 = 52.0;
const STATUS_BAR_HEIGHT: f32 = 30.0;
const SIDEBAR_WIDTH: f32 = 220.0;

/// Dashboard card grid: cards fill the panel width in as many columns as fit.
/// They are laid out with explicit rects on purpose — a shrink-wrapping
/// `Frame` inside a `Grid` collapses the column widths instead (the old
/// dashboard rendered its figures one character per line).
const CARD_MIN_W: f32 = 280.0;
const CARD_H: f32 = 168.0;
const CARD_GAP: f32 = 10.0;
/// Rolling history length for the dashboard sparklines (system samples: 1 Hz).
const HISTORY_LEN: usize = 240;
/// Duration of the eased transition when a dashboard graph receives new data.
/// A short ease-out makes the 1 Hz sample updates glide into place instead of
/// snapping to the new shape.
const GRAPH_ANIM: Duration = Duration::from_millis(400);
/// Height of the Log tab's toolbar row. The Clear button's frame measures
/// ~30px in this theme; the row asks for a little more so the centred
/// controls keep breathing room around it.
const LOG_TOOLBAR_H: f32 = 34.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum LogKind {
    Out,
    Err,
    Sys,
}

struct LogLine {
    kind: LogKind,
    text: String,
}

/// Sidebar navigation: zero-padded mono number + tracked label (§4).
const NAV: [(&str, &str); 4] = [
    ("01", "RUN"),
    ("02", "LOG"),
    ("03", "DASHBOARD"),
    ("04", "SETTINGS"),
];

pub struct App {
    settings: Settings,
    values: BTreeMap<String, BTreeMap<String, ArgValue>>,
    run: Option<EngineRun>,
    logs: Vec<LogLine>,
    autoscroll: bool,
    tracker: SpeedTracker,
    sys_rx: crossbeam_channel::Receiver<SysSample>,
    sys_sample: Option<SysSample>,
    /// Rolling CPU / RAM / VRAM samples for the dashboard sparklines.
    sys_history: VecDeque<SysSample>,
    /// Temporal interpolation state per dashboard chart: Speed, GPU, VRAM,
    /// CPU, System RAM. Each eases its displayed curve from the previous
    /// shape to the newest sample instead of jumping on update.
    dash_motions: [SeriesMotion; 5],
    tab: usize,
    status: String,
    engine_version: Option<String>,
    /// The Impulse theme is installed once, on the first frame (§4 phase 1).
    theme_applied: bool,
    /// Resolved accent palette (Settings → Color / Accent): derived from
    /// `settings.accent` at startup and re-derived when a swatch is clicked.
    accent: theme::Accent,
    /// Set when settings changed but are not on disk yet; `logic` writes them
    /// after `SETTINGS_SAVE_DELAY` of idle (lifecycle events write immediately).
    settings_dirty: bool,
    /// When the last settings change happened (drives the save debounce).
    last_edit: Instant,
    /// System tray icon while close-to-tray is on; dropping it removes the icon.
    tray: Option<Tray>,
    /// Tray icon / menu events, forwarded from the global tray handlers.
    tray_rx: crossbeam_channel::Receiver<TrayAction>,
    /// Set when building the tray icon failed, so it is not retried every frame.
    tray_failed: bool,
    /// Set when Quit was chosen from the tray menu: the resulting close request
    /// must go through instead of being turned into another hide.
    quitting: bool,
}

impl App {
    pub fn new(settings: Settings, ctx: &egui::Context) -> Self {
        let mut values = settings.values.clone();
        values.entry(COMMAND.to_string()).or_default();
        let (tray_tx, tray_rx) = crossbeam_channel::unbounded();
        tray::register_handlers(tray_tx, ctx);
        // Resolve before `settings` is moved into the struct.
        let accent = theme::resolve(&settings.accent);
        Self {
            settings,
            values,
            run: None,
            logs: Vec::new(),
            autoscroll: true,
            tracker: SpeedTracker::new(),
            sys_rx: sysstats::spawn_sampler(),
            sys_sample: None,
            sys_history: VecDeque::with_capacity(HISTORY_LEN),
            dash_motions: std::array::from_fn(|_| SeriesMotion::new()),
            tab: 0,
            status: "idle".to_string(),
            engine_version: None,
            theme_applied: false,
            accent,
            settings_dirty: false,
            last_edit: Instant::now(),
            tray: None,
            tray_rx,
            tray_failed: false,
            quitting: false,
        }
    }

    fn push_log(&mut self, kind: LogKind, text: String) {
        self.logs.push(LogLine { kind, text });
        if self.logs.len() > MAX_LOG_LINES {
            let excess = self.logs.len() - MAX_LOG_LINES;
            self.logs.drain(..excess);
        }
    }

    // --- settings persistence -------------------------------------------------

    /// Mark the settings as changed; they land on disk after a short debounce
    /// (`SETTINGS_SAVE_DELAY`), so typing does not write on every keystroke.
    /// The repaint request guarantees the frame that runs the debounced write
    /// even when the window would otherwise go idle.
    fn mark_settings_dirty(&mut self, ctx: &egui::Context) {
        self.settings_dirty = true;
        self.last_edit = Instant::now();
        ctx.request_repaint_after(SETTINGS_SAVE_DELAY);
    }

    /// Sync the live argument map into `settings` and write settings.json.
    /// `App::values` is the working copy the UI edits — without this sync the
    /// file would keep the values from load time (the pre-0.3.0 persistence
    /// bug: edits were never actually saved).
    fn persist_settings(&mut self) {
        self.settings.values = self.values.clone();
        self.settings_dirty = false;
        if let Err(e) = self.settings.save() {
            self.push_log(LogKind::Err, format!("settings save failed: {e:#}"));
        }
    }

    /// Write pending settings once the debounce window has passed.
    fn flush_settings_if_due(&mut self) {
        if self.settings_dirty && self.last_edit.elapsed() >= SETTINGS_SAVE_DELAY {
            self.persist_settings();
        }
    }

    /// Track the window's inner size and outer position while it is in its
    /// normal state. Maximized / fullscreen / minimized frames are skipped so
    /// the last *normal* placement survives — the same rule egui-winit's own
    /// `WindowSettings` applies. Size is stored in egui points (physical pixels
    /// ÷ pixels_per_point, matching `with_inner_size` in `main.rs`); position
    /// is stored as outer-position physical pixels plus the capture scale
    /// factor, which is unambiguous across monitors with mixed DPI (the exact
    /// scheme egui-winit uses). Restore happens in `main.rs` via `window.rs`.
    fn capture_window_geometry(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let Some(win) = frame.winit_window() else {
            return;
        };
        if win.is_maximized() || win.fullscreen().is_some() {
            return;
        }
        let inner = win.inner_size();
        if inner.width < 64 || inner.height < 64 {
            return; // minimized (0×0 on Windows) or not laid out yet
        }
        let ppp = ctx.input(|i| i.pixels_per_point()).max(1e-3);
        let size = [
            (inner.width as f32 / ppp).round(),
            (inner.height as f32 / ppp).round(),
        ];
        let mut changed = false;
        if self.settings.window_size != Some(size) {
            self.settings.window_size = Some(size);
            changed = true;
        }
        if let Ok(pos) = win.outer_position() {
            let scale = win.scale_factor() as f32;
            if scale.is_finite() && scale > 0.0 {
                let position = WindowPosition {
                    x: pos.x,
                    y: pos.y,
                    scale_factor: scale,
                };
                if self.settings.window_position != Some(position) {
                    self.settings.window_position = Some(position);
                    changed = true;
                }
            }
        }
        if changed {
            self.mark_settings_dirty(ctx);
        }
    }

    // --- system tray --------------------------------------------------------

    /// Keep the tray icon in sync with the close-to-tray setting: build it
    /// when enabled (once, on the main thread) and drop it when disabled.
    fn sync_tray(&mut self) {
        if self.settings.close_to_tray {
            if self.tray.is_none() && !self.tray_failed {
                match tray::create() {
                    Ok(tray) => self.tray = Some(tray),
                    Err(e) => {
                        self.tray_failed = true;
                        self.status = format!("tray icon unavailable: {e:#}");
                        self.push_log(LogKind::Err, self.status.clone());
                    }
                }
            }
        } else if self.tray.is_some() {
            self.tray = None;
            self.tray_failed = false;
        }
    }

    /// Drain tray icon / menu actions. The tray handlers already requested a
    /// repaint, so even a hidden window gets a logic pass to run this.
    fn poll_tray(&mut self, ctx: &egui::Context) {
        while let Ok(action) = self.tray_rx.try_recv() {
            match action {
                TrayAction::Show => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    ctx.request_repaint();
                }
                TrayAction::Quit => {
                    // Let the resulting close request through the close-to-tray
                    // guard (the handler would otherwise hide the window again).
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    ctx.request_repaint();
                }
            }
        }
    }

    /// Turn a window close request into "hide to tray" while close-to-tray is
    /// on and the tray icon actually exists — without an icon, hiding would
    /// strand the window with no way to bring it back.
    fn handle_close_request(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if self.settings.close_to_tray && !self.quitting && self.tray.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }

    // --- engine lifecycle ---------------------------------------------------

    fn start_engine(&mut self) {
        if self.run.is_some() {
            return;
        }
        let exe = resolve_engine_path(&self.settings.engine_path);
        if !exe.is_file() {
            self.status = format!("engine not found: {}", exe.display());
            self.push_log(LogKind::Err, self.status.clone());
            return;
        }
        let vmap = self.values.entry(COMMAND.to_string()).or_default();
        let argv = cli_spec::build_argv(COMMAND, vmap);
        match EngineRun::spawn(&exe.to_string_lossy(), &argv) {
            Ok(r) => {
                self.push_log(LogKind::Sys, format!("$ {}", argv.join(" ")));
                self.tracker.reset();
                self.status = format!("running (pid {})", r.pid);
                self.run = Some(r);
                self.persist_settings();
            }
            Err(e) => {
                self.status = format!("spawn failed: {e}");
                self.push_log(LogKind::Err, format!("{e:#}"));
            }
        }
    }

    fn stop_engine(&mut self) {
        if let Some(r) = &self.run {
            r.stop();
            self.status = "stopping…".to_string();
        }
    }

    fn check_engine_version(&mut self) {
        let exe = resolve_engine_path(&self.settings.engine_path);
        match std::process::Command::new(&exe).arg("--version").output() {
            Ok(out) => {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                self.engine_version = Some(s);
            }
            Err(e) => {
                self.engine_version = Some(format!("error: {e}"));
            }
        }
    }

    /// Clean slate: reset every command's argument values to the engine
    /// defaults (an empty map means no flags are passed), then write
    /// settings.json immediately so the reset survives a restart.
    fn reset_arguments(&mut self) {
        for vmap in self.values.values_mut() {
            vmap.clear();
        }
        self.persist_settings();
        self.status = "arguments reset to defaults".to_string();
        self.push_log(LogKind::Sys, self.status.clone());
    }

    fn save_preset(&mut self) {
        let dir = Settings::presets_dir();
        let _ = std::fs::create_dir_all(&dir);
        let dlg = rfd::FileDialog::new()
            .set_directory(dir)
            .add_filter("Preset", &["txt", "preset"]);
        if let Some(path) = dlg.save_file() {
            let vmap = self.values.entry(COMMAND.to_string()).or_default();
            match cli_spec::write_preset(&path, vmap) {
                Ok(()) => {
                    self.status = format!("preset saved: {}", path.display());
                    self.push_log(LogKind::Sys, self.status.clone());
                }
                Err(e) => self.status = format!("preset save failed: {e}"),
            }
        }
    }

    fn load_preset(&mut self) {
        let dir = Settings::presets_dir();
        let _ = std::fs::create_dir_all(&dir);
        let dlg = rfd::FileDialog::new()
            .set_directory(dir)
            .add_filter("Preset", &["txt", "preset"]);
        if let Some(path) = dlg.pick_file() {
                match cli_spec::read_preset(&path) {
                Ok(preset) => {
                    let vmap = self.values.entry(COMMAND.to_string()).or_default();
                    for (k, v) in preset {
                        vmap.insert(k, v);
                    }
                    self.persist_settings();
                    self.status = format!("preset loaded: {}", path.display());
                    self.push_log(LogKind::Sys, self.status.clone());
                }
                Err(e) => self.status = format!("preset load failed: {e}"),
            }
        }
    }

    // --- event polling ------------------------------------------------------

    fn poll(&mut self, ctx: &egui::Context) {
        let mut repaint = false;

        if self.run.is_some() {
            let events = self.run.as_ref().expect("run checked").drain();
            for ev in events {
                match ev {
                    EngineEvent::Line { stream, text, .. } => {
                        let clean = telemetry::strip_ansi(&text);
                        self.tracker.feed_line(&clean);
                        let kind = if stream == Stream::Stdout {
                            LogKind::Out
                        } else {
                            LogKind::Err
                        };
                        self.push_log(kind, clean);
                        repaint = true;
                    }
                    EngineEvent::Exited { code } => {
                        let user_stopped = self
                            .run
                            .as_ref()
                            .map(|r| r.stopping.load(Ordering::Relaxed))
                            .unwrap_or(false);
                        self.status = if user_stopped {
                            "stopped".to_string()
                        } else {
                            match code {
                                Some(c) => format!("exited (code {c})"),
                                None => "exited".to_string(),
                            }
                        };
                        self.push_log(LogKind::Sys, self.status.clone());
                        self.run = None;
                        self.persist_settings();
                        repaint = true;
                    }
                }
            }
            if self.run.is_some() {
                repaint = true;
            }
        }

        while let Ok(s) = self.sys_rx.try_recv() {
            self.sys_history.push_back(s.clone());
            if self.sys_history.len() > HISTORY_LEN {
                let excess = self.sys_history.len() - HISTORY_LEN;
                self.sys_history.drain(..excess);
            }
            self.sys_sample = Some(s);
            repaint = true;
        }

        if repaint {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }
}

impl eframe::App for App {
    /// Non-painting work: install the theme once, then drain engine events,
    /// sampler and metrics channels.
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !self.theme_applied {
            theme::apply(ctx);
            // `apply` sets the default (lime) link color; the saved accent
            // must win, so it is applied right after (and on every swatch pick).
            theme::set_accent(ctx, &self.accent);
            self.theme_applied = true;
        }
        self.capture_window_geometry(ctx, frame);
        self.sync_tray();
        self.poll_tray(ctx);
        self.poll(ctx);
        self.handle_close_request(ctx);
        self.flush_settings_if_due();
    }

    /// Final settings write on shutdown, so an edit made moments before closing
    /// is never lost to the debounce. This is the no-`glow` signature: eframe's
    /// default features (the `wgpu` renderer) do not enable `glow`; if that
    /// ever changes, the trait's `on_exit` takes a glow-context argument and
    /// this method must follow.
    fn on_exit(&mut self) {
        self.persist_settings();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Impulse shell (UI_IMPULSE.md §4): top bar → status strip → sidebar →
        // content. Panel order matters — first added is outermost, CentralPanel
        // last. Hairlines come from each panel's inner-edge separator line.
        egui::Panel::top("top_bar")
            .exact_size(TOP_BAR_HEIGHT)
            .resizable(false)
            .show_separator_line(true)
            .frame(
                egui::Frame::NONE
                    .fill(color::PANEL_FILL)
                    .corner_radius(egui::CornerRadius::ZERO)
                    .inner_margin(egui::Margin::same(7)),
            )
            .show(ui, |ui| self.render_top_bar(ui));

        egui::Panel::bottom("status_bar")
            .exact_size(STATUS_BAR_HEIGHT)
            .resizable(false)
            .show_separator_line(true)
            .frame(
                egui::Frame::NONE
                    .fill(color::PANEL_FILL)
                    .corner_radius(egui::CornerRadius::ZERO)
                    // Horizontal inset so the IDLE dot and the version readout
                    // don't sit flush against the window frame (0.5.4); the
                    // top bar uses the same 7px so both bars share the edge.
                    .inner_margin(egui::Margin::symmetric(7, 0)),
            )
            .show(ui, |ui| self.render_status_bar(ui));

        egui::Panel::left("sidebar")
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .show_separator_line(true)
            .frame(
                egui::Frame::NONE
                    .fill(color::PANEL_FILL)
                    .corner_radius(egui::CornerRadius::ZERO)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ui, |ui| self.render_sidebar(ui));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(color::STAGE_BASE)
                    .corner_radius(egui::CornerRadius::ZERO)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ui, |ui| match self.tab {
                0 => self.render_run_tab(ui),
                1 => self.render_log_tab(ui),
                2 => self.render_dashboard(ui),
                _ => self.render_settings_tab(ui),
            });
    }
}

// --- shell renderers ----------------------------------------------------------

impl App {
    fn render_top_bar(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            // brand mark + wordmark + version
            square_dot(ui, 10.0, self.accent.base);
            ui.label(theme::heading("RuststrataUI"));
            ui.label(
                theme::meta(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .color(color::TEXT_4),
            );
            ui.add_space(16.0);

            // primary Start / outline Stop, right-aligned
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let running = self.run.is_some();
                if ui
                    .add_enabled(
                        running,
                        egui::Button::new(
                            egui::RichText::new("■ STOP").color(color::TEXT_2),
                        )
                        .frame(true)
                        .stroke(egui::Stroke::new(1.0, color::STROKE_2))
                        .corner_radius(egui::CornerRadius::ZERO)
                        .min_size(egui::vec2(92.0, 34.0)),
                    )
                    .clicked()
                {
                    self.stop_engine();
                }
                if ui
                    .add_enabled(
                        !running,
                        egui::Button::new(
                            egui::RichText::new("▶ START").color(self.accent.fg),
                        )
                        .fill(self.accent.base)
                        .stroke(egui::Stroke::NONE)
                        .corner_radius(egui::CornerRadius::ZERO)
                        .min_size(egui::vec2(110.0, 34.0)),
                    )
                    .clicked()
                {
                    self.start_engine();
                }
            });
        });
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                ui.label(theme::eyebrow("Navigation"));
            });
            ui.add_space(6.0);
            for (i, &(num, label)) in NAV.iter().enumerate() {
                self.nav_row(ui, i, num, label);
            }
        });
    }

    /// One full-bleed sidebar row: hover/selected wash, 3px accent marker on
    /// the active row, zero-padded mono number + bold label, hairline below.
    fn nav_row(&mut self, ui: &mut egui::Ui, index: usize, num: &str, label: &str) {
        let selected = self.tab == index;
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 38.0),
            egui::Sense::click(),
        );
        let painter = ui.painter();

        let fill = if selected {
            color::SELECTED
        } else if response.hovered() {
            color::HOVER
        } else {
            egui::Color32::TRANSPARENT
        };
        if fill != egui::Color32::TRANSPARENT {
            painter.rect_filled(rect, egui::CornerRadius::ZERO, fill);
        }
        if selected {
            painter.rect_filled(
                egui::Rect::from_min_size(rect.left_top(), egui::vec2(3.0, rect.height())),
                egui::CornerRadius::ZERO,
                self.accent.base,
            );
        }
        painter.text(
            egui::pos2(rect.left() + 18.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            num,
            theme::mono(11.0),
            color::TEXT_4,
        );
        painter.text(
            egui::pos2(rect.left() + 46.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            theme::ui_bold(12.5),
            if selected { color::TEXT_1 } else { color::TEXT_2 },
        );
        painter.hline(
            rect.x_range(),
            rect.bottom(),
            egui::Stroke::new(1.0, color::STROKE_1),
        );

        if response.clicked() {
            self.tab = index;
        }
    }

    fn render_status_bar(&mut self, ui: &mut egui::Ui) {
        // state: 7px square dot + word (§1.4/§1.5); never color alone.
        let stopping = self.status.starts_with("stopping");
        let errored = !self.run.is_some()
            && (self.status.contains("failed")
                || self.status.contains("not found")
                || self.status.contains("error"));
        let stopped =
            !self.run.is_some() && (self.status == "stopped" || self.status.starts_with("exited"));
        let (dot, word) = if self.run.is_some() {
            if stopping {
                (color::WARNING, "STOPPING")
            } else {
                (self.accent.base, "RUNNING")
            }
        } else if errored {
            (color::DANGER, "ERROR")
        } else if stopped {
            (color::TEXT_3, "STOPPED")
        } else {
            (color::TEXT_4, "IDLE")
        };

        // metrics: pid / tok/s / VRAM / engine version while running, else the
        // latest status line.
        let mut items: Vec<String> = Vec::new();
        if let Some(r) = &self.run {
            items.push(format!("pid {}", r.pid));
            if let Some(v) = self.tracker.latest().and_then(|s| s.decode) {
                items.push(format!("{v:.1} tok/s"));
            }
            if let Some(gpu) = self.sys_sample.as_ref().and_then(|s| s.gpus.first()) {
                if let (Some(u), Some(t)) = (gpu.used_mib, gpu.total_mib) {
                    items.push(format!("vram {u}/{t} MiB"));
                }
            }
            if let Some(v) = &self.engine_version {
                if !v.starts_with("error") {
                    items.push(v.clone());
                }
            }
        } else if self.status != "idle" {
            items.push(self.status.clone());
        }

        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            square_dot(ui, 7.0, dot);
            ui.label(theme::meta(word).color(dot));
            if !items.is_empty() {
                ui.label(theme::meta(items.join(" · ")));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    theme::meta(format!(
                        "ruststrataui v{}",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .color(color::TEXT_4),
                );
                // RESET: clean slate for all command arguments. Drawn as
                // allocated text (like `nav_row`) instead of a `Button`,
                // because a Button's text color is fixed at creation and
                // cannot react to hover; here the label turns accent-colored
                // while hovered. The branding label stays rightmost.
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(58.0, 20.0),
                    egui::Sense::click(),
                );
                let label_color = if resp.hovered() {
                    self.accent.base
                } else {
                    color::TEXT_2
                };
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "RESET",
                    egui::FontId::new(
                        11.0,
                        egui::FontFamily::Name(fonts::JBM_MEDIUM.into()),
                    ),
                    label_color,
                );
                let resp = resp.on_hover_text("Reset all command arguments to defaults");
                if resp.clicked() {
                    self.reset_arguments();
                }
            });
        });
    }
}

// --- tab renderers -------------------------------------------------------------

impl App {
    fn render_run_tab(&mut self, ui: &mut egui::Ui) {
        let specs = cli_spec::specs_for(COMMAND);
        self.values.entry(COMMAND.to_string()).or_default();
        let preview = {
            let v = &self.values[COMMAND];
            cli_spec::build_argv(COMMAND, v)
        };

        // `auto_shrink([false, false])` keeps the area at the panel's full size.
        // The default shrinks it to the content width, which parks the scrollbar
        // right next to the argument grid instead of at the panel's right edge.
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for section in cli_spec::SECTIONS {
                    let section_specs: Vec<&ArgSpec> = specs
                        .iter()
                        .filter(|s| s.section == *section)
                        .collect();
                    if section_specs.is_empty() {
                        continue;
                    }
                    // Open/closed state: egui's memory carries it within the
                    // session; `settings.run_sections_open` carries it across
                    // restarts. First launch (no saved entry): Model and
                    // Hardware open, the rest closed.
                    let saved = self.settings.run_sections_open.get(*section).copied();
                    let default_open =
                        saved.unwrap_or(*section == "Model" || *section == "Hardware");
                    let id = ui.make_persistent_id(("run_section", *section));
                    let state = egui::collapsing_header::CollapsingState::load_with_default_open(
                        ui.ctx(),
                        id,
                        default_open,
                    );
                    // Make the heading text a click target too, so the whole
                    // title acts as a toggle button and not just the arrow.
                    let mut title: Option<egui::Response> = None;
                    let mut header = state.show_header(ui, |ui| {
                        title = Some(
                            ui.label(theme::group(*section))
                                .interact(egui::Sense::click()),
                        );
                    });
                    if title.as_ref().is_some_and(|t| t.clicked()) {
                        header.toggle();
                    }
                    if let Some(t) = title {
                        let _ = t.on_hover_cursor(egui::CursorIcon::PointingHand);
                    }
                    let open = header.is_open();
                    header.body(|ui| {
                        egui::Grid::new(*section)
                            .num_columns(2)
                            .spacing([20.0, 12.0])
                            .show(ui, |ui| {
                                for spec in section_specs {
                                    self.render_arg(ui, spec);
                                    ui.end_row();
                                }
                            });
                    });
                    if saved != Some(open) {
                        self.settings
                            .run_sections_open
                            .insert((*section).to_string(), open);
                        self.mark_settings_dirty(ui.ctx());
                    }
                }
                ui.add_space(12.0);
                ui.label(theme::group("Command preview"));
                ui.add_space(4.0);
                recessed_frame(ui, |ui| {
                    ui.label(theme::code(preview.join(" ")));
                });
            });
    }

    fn render_arg(&mut self, ui: &mut egui::Ui, spec: &ArgSpec) {
        let long = spec.long;
        ui.label(theme::code(format!("--{long}"))).on_hover_text(spec.help);

        let current = self
            .values
            .entry(COMMAND.to_string())
            .or_default()
            .entry(long.to_string())
            .or_default()
            .clone();
        let mut next = current.clone();

        match &spec.kind {
            Kind::Flag => {
                let mut on = matches!(next, ArgValue::On);
                if theme_checkbox(ui, &mut on, "", self.accent) {
                    next = if on { ArgValue::On } else { ArgValue::Off };
                }
            }
            Kind::Text | Kind::Number => {
                let mut s = match &next {
                    ArgValue::Val(s) => s.clone(),
                    _ => String::new(),
                };
                let hint = match spec.kind {
                    Kind::Number => "number",
                    _ if spec.arity > 1 => "FIRST LAST",
                    _ => "",
                };
                if ui
                    .add(egui::TextEdit::singleline(&mut s).hint_text(hint))
                    .changed()
                {
                    next = if s.trim().is_empty() {
                        ArgValue::Off
                    } else {
                        ArgValue::Val(s)
                    };
                }
            }
            Kind::Enum(options) => {
                let mut sel = match &next {
                    ArgValue::Val(s) => s.clone(),
                    _ => String::new(),
                };
                let display = if sel.is_empty() {
                    "(default)".to_string()
                } else {
                    sel.clone()
                };
                egui::ComboBox::from_label(long)
                    .selected_text(display)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut sel, String::new(), "(default)");
                        for opt in options {
                            ui.selectable_value(&mut sel, opt.clone(), opt.as_str());
                        }
                    });
                next = if sel.is_empty() {
                    ArgValue::Off
                } else {
                    ArgValue::Val(sel)
                };
            }
            Kind::File { .. } | Kind::Dir => {
                let is_dir = matches!(spec.kind, Kind::Dir);
                let gguf = matches!(spec.kind, Kind::File { gguf: true });
                let mut s = match &next {
                    ArgValue::Val(s) => s.clone(),
                    _ => String::new(),
                };
                let hint = if is_dir { "folder" } else { "path" };
                if ui
                    .add(egui::TextEdit::singleline(&mut s).hint_text(hint))
                    .changed()
                {
                    next = if s.trim().is_empty() {
                        ArgValue::Off
                    } else {
                        ArgValue::Val(s.clone())
                    };
                }
                if ui.button("Browse…").clicked() {
                    let mut dlg = rfd::FileDialog::new();
                    if !is_dir {
                        if gguf {
                            dlg = dlg.add_filter("GGUF models", &["gguf"]);
                        } else {
                            dlg = dlg.add_filter("All files", &["*"]);
                        }
                    }
                    // Start the dialog next to the current value, if sensible.
                    if let Some(parent) = std::path::Path::new(s.trim()).parent() {
                        if parent.is_dir() {
                            dlg = dlg.set_directory(parent);
                        }
                    }
                    let picked = if is_dir {
                        dlg.pick_folder()
                    } else {
                        dlg.pick_file()
                    };
                    if let Some(p) = picked {
                        s = p.to_string_lossy().to_string();
                        next = ArgValue::Val(s.clone());
                    }
                }
            }
        }

        if next != current {
            *self
                .values
                .entry(COMMAND.to_string())
                .or_default()
                .entry(long.to_string())
                .or_default() = next;
            self.mark_settings_dirty(ui.ctx());
        }
    }

    fn render_log_tab(&mut self, ui: &mut egui::Ui) {
        // Toolbar: a fixed-height row with an explicit centred layout.
        // `ui.horizontal` top-aligns the allocated checkbox square and label
        // against the taller Clear button (~5px off in user screenshots);
        // `Ui::with_layout` instead expands to the full available height and
        // starves the log frame (0.5.1). `allocate_ui_with_layout` centres
        // every item on one line inside the space we request, while the
        // parent only reserves what the content actually uses.
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), LOG_TOOLBAR_H),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                theme_checkbox(ui, &mut self.autoscroll, "autoscroll", self.accent);
                ui.add_space(8.0); // wider gap before Clear (user request)
                if ui.button("Clear").clicked() {
                    self.logs.clear();
                }
                ui.label(theme::meta(format!("{} lines", self.logs.len())));
            },
        );
        ui.add_space(6.0);

        // log area: recessed mono frame
        let follow = self.autoscroll;
        recessed_frame(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .stick_to_bottom(follow)
                .show(ui, |ui| {
                    for line in &self.logs {
                        let tint = match line.kind {
                            LogKind::Out => color::TEXT_2,
                            LogKind::Err => color::DANGER,
                            LogKind::Sys => color::INFO,
                        };
                        ui.label(theme::code(line.text.as_str()).color(tint));
                    }
                });
        });
    }

    /// Dashboard: a responsive grid of hairline cards (Impulse §2 "stat card"),
    /// each with an eyebrow title, a mono figure and a bottom sparkline, over
    /// the engine-reported hints and the raw `serve` bodies.
    fn render_dashboard(&mut self, ui: &mut egui::Ui) {
        // --- series ----------------------------------------------------------
        let decode_hist: Vec<f32> = self
            .tracker
            .history(HISTORY_LEN)
            .filter_map(|s| s.decode)
            .collect();
        let prefill_hist: Vec<f32> = self
            .tracker
            .history(HISTORY_LEN)
            .filter_map(|s| s.prefill)
            .collect();
        let cpu_hist: Vec<f32> = self.sys_history.iter().map(|s| s.cpu_pct).collect();
        let gpu_hist: Vec<f32> = self
            .sys_history
            .iter()
            .filter_map(|s| s.gpus.first())
            .filter_map(|g| g.usage_pct)
            .collect();
        let vram_hist: Vec<f32> = self
            .sys_history
            .iter()
            .filter_map(|s| s.gpus.first())
            .filter_map(|g| g.used_mib)
            .map(|mib| mib as f32 / 1024.0)
            .collect();
        let ram_hist: Vec<f32> = self
            .sys_history
            .iter()
            .map(|s| s.ram_used_mib as f32 / 1024.0)
            .collect();

        let latest = self.tracker.latest().cloned();
        let gpu = self.sys_sample.as_ref().and_then(|s| s.gpus.first());

        // Ease every chart from what is currently on screen to the newest
        // sample. The motion works in normalised 0..1 height, so a scale
        // change (e.g. a new observed maximum) also glides instead of jumping.
        let vram_scale = gpu.and_then(|g| g.total_mib).map(|t| t as f32 / 1024.0);
        let ram_scale = self
            .sys_sample
            .as_ref()
            .map(|s| s.ram_total_mib as f32 / 1024.0);
        let ctx = ui.ctx().clone();
        let decode_show = self.dash_motions[0].update(&ctx, &decode_hist, None);
        let gpu_show = self.dash_motions[1].update(&ctx, &gpu_hist, None);
        let vram_show = self.dash_motions[2].update(&ctx, &vram_hist, vram_scale);
        let cpu_show = self.dash_motions[3].update(&ctx, &cpu_hist, None);
        let ram_show = self.dash_motions[4].update(&ctx, &ram_hist, ram_scale);

        // --- model / run facts ----------------------------------------------
        let model = self
            .values
            .get(COMMAND)
            .and_then(|m| m.get("model"))
            .and_then(|v| match v {
                ArgValue::Val(s) => Some(s.as_str()),
                _ => None,
            })
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let model_name = model
            .map(|p| {
                std::path::Path::new(p)
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.to_string())
            })
            .unwrap_or_else(|| "(no model set)".to_string());
        let ctx_val = self
            .values
            .get(COMMAND)
            .and_then(|m| m.get("ctx"))
            .and_then(|v| match v {
                ArgValue::Val(s) => Some(s.as_str()),
                _ => None,
            })
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("engine default");
        let engine = self
            .engine_version
            .as_deref()
            .filter(|v| !v.starts_with("error"))
            .unwrap_or("unknown");
        let uptime = self.run.as_ref().map(|r| {
            let up = r.started.elapsed();
            format!("up {}:{:02}", up.as_secs() / 60, up.as_secs() % 60)
        });
        let (d_lo, d_hi) = min_max(&decode_hist);

        let cards = vec![
            DashCard {
                title: "Model",
                figure: None,
                heading: Some(model_name),
                sub: Some(match &uptime {
                    Some(u) => format!("{COMMAND} · engine {engine} · {u}"),
                    None => format!("{COMMAND} · engine {engine}"),
                }),
                rows: vec![
                    ("context".to_string(), ctx_val.to_string()),
                    ("decode avg".to_string(), tok_s1(mean(&decode_hist))),
                    ("prefill avg".to_string(), tok_s0(mean(&prefill_hist))),
                ],
                series: Vec::new(),
            },
            DashCard {
                title: "Speed",
                figure: Some((
                    latest
                        .as_ref()
                        .and_then(|s| s.decode)
                        .map(|v| format!("{v:.1}"))
                        .unwrap_or_else(|| "—".to_string()),
                    "t/s".to_string(),
                )),
                heading: None,
                sub: Some(match (d_lo, d_hi) {
                    (Some(lo), Some(hi)) => format!("decode · min {lo:.1} · max {hi:.1}"),
                    _ => "decode · run average".to_string(),
                }),
                rows: Vec::new(),
                series: decode_show,
            },
            DashCard {
                title: "GPU",
                figure: Some((
                    gpu.and_then(|g| g.usage_pct)
                        .map(|v| format!("{v:.0}"))
                        .unwrap_or_else(|| "—".to_string()),
                    "%".to_string(),
                )),
                heading: None,
                sub: Some(
                    gpu.map(|g| g.name.clone())
                        .unwrap_or_else(|| "no GPU reported".to_string()),
                ),
                rows: Vec::new(),
                series: gpu_show,
            },
            DashCard {
                title: "VRAM",
                figure: Some((
                    gpu.and_then(|g| g.used_mib)
                        .map(|mib| format!("{:.1}", mib as f32 / 1024.0))
                        .unwrap_or_else(|| "—".to_string()),
                    match gpu.and_then(|g| g.total_mib) {
                        Some(t) => format!("/ {:.1} GiB", t as f32 / 1024.0),
                        None => String::new(),
                    },
                )),
                heading: None,
                sub: Some(match self.tracker.vram_free_mib {
                    Some(mib) => format!("engine: {mib} MB free"),
                    None => match gpu {
                        Some(g) => match (g.used_mib, g.total_mib) {
                            (Some(u), Some(t)) => format!("{u} / {t} MiB"),
                            _ => "sysinfo".to_string(),
                        },
                        None => "no GPU reported".to_string(),
                    },
                }),
                rows: Vec::new(),
                // Normalised against the total capacity (`vram_scale`), so
                // the fill height is the true VRAM fraction (e.g. 235 MiB of
                // 11.8 GiB reads as ~2%, not a full block pinned at the top).
                series: vram_show,
            },
            DashCard {
                title: "CPU",
                figure: Some((
                    self.sys_sample
                        .as_ref()
                        .map(|s| format!("{:.0}", s.cpu_pct))
                        .unwrap_or_else(|| "—".to_string()),
                    "%".to_string(),
                )),
                heading: None,
                sub: Some("system load".to_string()),
                rows: Vec::new(),
                series: cpu_show,
            },
            DashCard {
                title: "System RAM",
                figure: Some((
                    self.sys_sample
                        .as_ref()
                        .map(|s| format!("{:.1}", s.ram_used_mib as f32 / 1024.0))
                        .unwrap_or_else(|| "—".to_string()),
                    match self.sys_sample.as_ref() {
                        Some(s) => format!("/ {:.1} GiB", s.ram_total_mib as f32 / 1024.0),
                        None => String::new(),
                    },
                )),
                heading: None,
                sub: Some(match self.sys_sample.as_ref() {
                    Some(s) => format!("{} / {} MiB", s.ram_used_mib, s.ram_total_mib),
                    None => "—".to_string(),
                }),
                rows: Vec::new(),
                // Same rule as the VRAM card: normalised against total RAM
                // (`ram_scale`), so fill height = fraction of RAM in use.
                series: ram_show,
            },
        ];

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // --- responsive card grid ------------------------------------
                let avail = ui.available_width();
                let cols = (((avail + CARD_GAP) / (CARD_MIN_W + CARD_GAP)).floor() as usize)
                    .clamp(1, 4);
                let cell_w = (avail - CARD_GAP * (cols as f32 - 1.0)) / cols as f32;
                // Each row reserves `CARD_H + CARD_GAP`; the cards are placed at
                // explicit x offsets so the gap never depends on `item_spacing`.
                for row in cards.chunks(cols) {
                    let (row_rect, _) = ui.allocate_exact_size(
                        egui::vec2(avail, CARD_H + CARD_GAP),
                        egui::Sense::hover(),
                    );
                    for (i, card) in row.iter().enumerate() {
                        let x = row_rect.left() + i as f32 * (cell_w + CARD_GAP);
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(x, row_rect.top()),
                            egui::vec2(cell_w, CARD_H),
                        );
                        dash_card(ui, rect, card, self.accent);
                    }
                }

                // --- engine-reported hints scraped from its logs --------------
                let mut hints: Vec<String> = Vec::new();
                if let Some(mib) = self.tracker.vram_free_mib {
                    hints.push(format!("{mib} MB VRAM free"));
                }
                if let Some(mib) = self.tracker.ram_reserved_mib {
                    hints.push(format!("{mib} MB RAM reserved"));
                }
                if let Some(s) = &latest {
                    if let Some(v) = s.decode {
                        hints.push(format!("decode {v:.1} tok/s"));
                    }
                    if let Some(v) = s.prefill {
                        hints.push(format!("prefill {v:.0} tok/s"));
                    }
                }
                if !hints.is_empty() {
                    ui.add_space(10.0);
                    ui.label(theme::hint(format!(
                        "engine reported: {}",
                        hints.join(" · ")
                    )));
                }
                if self.tracker.unparsed_suspicious > 0 {
                    ui.label(
                        theme::hint(format!(
                            "note: {} tok/s lines did not match the known parsers — the \
                             engine's log format may have changed; the raw log below is unaffected",
                            self.tracker.unparsed_suspicious
                        ))
                        .color(color::WARNING),
                    );
                }

            });
    }

    fn render_settings_tab(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Engine section (framed)
                framed_section(ui, "Engine (rust.exe)", |ui| {
                    ui.horizontal(|ui| {
                        ui.label(theme::label("Path"));
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut self.settings.engine_path)
                                    .hint_text("empty = rust.exe (or the released name) next to this app"),
                            )
                            .changed()
                        {
                            self.mark_settings_dirty(ui.ctx());
                        }
                        if outline_button(ui, "Browse…").clicked() {
                            let mut dlg = rfd::FileDialog::new().add_filter("rust.exe", &["exe"]);
                            let cur = std::path::Path::new(self.settings.engine_path.trim());
                            if let Some(parent) = cur.parent() {
                                if parent.is_dir() {
                                    dlg = dlg.set_directory(parent);
                                }
                            }
                            if let Some(p) = dlg.pick_file() {
                                self.settings.engine_path = p.to_string_lossy().to_string();
                                self.mark_settings_dirty(ui.ctx());
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if outline_button(ui, "Check version").clicked() {
                            self.check_engine_version();
                        }
                        if let Some(v) = &self.engine_version {
                            ui.label(theme::meta(format!("engine version: {v}")));
                        }
                    });
                });

                ui.add_space(12.0);

                // System tray section (framed)
                framed_section(ui, "System tray", |ui| {
                    let mut close_to_tray = self.settings.close_to_tray;
                    let changed = ui
                        .horizontal(|ui| {
                            theme_checkbox(
                                ui,
                                &mut close_to_tray,
                                "Close to system tray",
                                self.accent,
                            )
                        })
                        .inner;
                    if changed {
                        self.settings.close_to_tray = close_to_tray;
                        // Let the next logic pass (re)try building the icon.
                        self.tray_failed = false;
                        self.mark_settings_dirty(ui.ctx());
                    }
                    ui.add_space(6.0);
                    ui.label(
                        theme::hint(
                            "When enabled, closing the window hides RuststrataUI to the \
                             system tray instead of quitting. Click the tray icon (or choose \
                             Show RuststrataUI) to reopen it; choose Quit from the tray menu \
                             to exit.",
                        ),
                    );
                });

                ui.add_space(12.0);

                // Appearance section (framed): accent hue picker
                framed_section(ui, "Color / Accent", |ui| {
                    ui.label(theme::hint("Highlights selections and active controls."));
                    ui.add_space(6.0);
                    let current = self.accent.base;
                    let mut picked: Option<(&'static str, egui::Color32)> = None;
                    ui.horizontal(|ui| {
                        for (name, base) in theme::ACCENT_OPTIONS {
                            if accent_swatch(ui, name, base, current) {
                                picked = Some((name, base));
                            }
                        }
                    });
                    if let Some((name, base)) = picked {
                        self.settings.accent = name.to_string();
                        self.accent = theme::from_base(base);
                        theme::set_accent(ui.ctx(), &self.accent);
                        self.mark_settings_dirty(ui.ctx());
                    }
                });

                ui.add_space(12.0);

                // Presets section (framed)
                framed_section(ui, "Presets", |ui| {
                    ui.horizontal(|ui| {
                        if outline_button(ui, "Save preset…").clicked() {
                            self.save_preset();
                        }
                        if outline_button(ui, "Load preset…").clicked() {
                            self.load_preset();
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(
                        theme::hint(
                            "Presets use the engine's own `name = value` format and can be passed \
                             to rust.exe with --preset.",
                        ),
                    );
                });

                ui.add_space(12.0);
                ui.label(
                    theme::hint(format!(
                        "Settings file: {}",
                        Settings::dir().join("settings.json").display()
                    )),
                );
                ui.add_space(4.0);
                ui.label(
                    theme::hint(
                        "The window size and position, and your last arguments, are saved here \
                         automatically.",
                    ),
                );
            });
    }
}

// --- rendering helpers ----------------------------------------------------------

/// A filled square (the HUD's dot/marker primitive — zero radius, no glyph).
fn square_dot(ui: &mut egui::Ui, size: f32, fill: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::ZERO, fill);
}

/// One accent swatch (Settings → Color / Accent): a filled circle of a
/// candidate hue, with a detached ring around the currently selected one.
/// (The picker deliberately uses circles here — the zero-radius rule applies
/// to frames and controls, not to color swatches.) Returns `true` when the
/// swatch was clicked; the name shows as a hover tooltip.
fn accent_swatch(
    ui: &mut egui::Ui,
    name: &str,
    base: egui::Color32,
    selected: egui::Color32,
) -> bool {
    let size = 16.0;
    // Cell = circle + 4px margin each side, so the ring (r + 2, 1.5px wide)
    // never leaves the allocated area.
    let (response, painter) =
        ui.allocate_painter(egui::vec2(size + 8.0, size + 8.0), egui::Sense::click());
    let center = response.rect.center();
    if selected == base {
        painter.circle_stroke(center, size / 2.0 + 2.0, egui::Stroke::new(1.5, base));
    }
    painter.circle_filled(center, size / 2.0, base);
    response.on_hover_text(name).clicked()
}

/// Recessed (sunken) hairline frame for terminals, code and the command
/// preview.
fn recessed_frame(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(color::SUNKEN)
        .stroke(egui::Stroke::new(1.0, color::STROKE_1))
        .corner_radius(egui::CornerRadius::ZERO)
        .inner_margin(egui::Margin::same(10))
        .show(ui, add_contents);
}

/// Framed settings section: panel-fill box with a hairline border and a
/// tracked group title.
fn framed_section(
    ui: &mut egui::Ui,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::NONE
        .fill(color::PANEL_FILL)
        .stroke(egui::Stroke::new(1.0, color::STROKE_1))
        .corner_radius(egui::CornerRadius::ZERO)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.label(theme::group(title));
            ui.add_space(8.0);
            add_contents(ui);
        });
}

/// Outline (secondary) button: transparent fill, hairline-2 border.
fn outline_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(text).color(color::TEXT_2))
            .frame(true)
            .stroke(egui::Stroke::new(1.0, color::STROKE_2))
            .corner_radius(egui::CornerRadius::ZERO),
    )
}

// --- dashboard helpers ---------------------------------------------------------

/// One dashboard card: eyebrow title, optional big figure, optional bold
/// heading and hint sub-line, key/value rows, and a bottom sparkline series.
struct DashCard {
    title: &'static str,
    /// Big value + unit, e.g. `("32.9", "t/s")`.
    figure: Option<(String, String)>,
    /// Bold heading line (the model file name on the Model card).
    heading: Option<String>,
    /// Muted sub-line (units, min/max, engine hints).
    sub: Option<String>,
    /// Key / value rows: label left, value right.
    rows: Vec<(String, String)>,
    /// Sparkline display heights, already normalised to `0..=1` (relative to
    /// the card's scale) and temporally interpolated by [`SeriesMotion`].
    /// Empty means "no chart".
    series: Vec<f32>,
}

/// Temporal interpolation for one dashboard chart.
///
/// The sampler delivers discrete samples (CPU / RAM at 1 Hz, GPU every ~5 s)
/// and speed arrives with engine log lines; painting them directly makes the
/// curve snap to a new shape on every update. This keeps the previous and next
/// normalised curves and eases the displayed curve from one to the other over
/// [`GRAPH_ANIM`], evaluating both across normalised x so a growing or sliding
/// history morphs smoothly instead of jumping.
struct SeriesMotion {
    /// Raw values from the last update — detects when new data arrived.
    target: Vec<f32>,
    /// Normalised curve at the start and end of the current transition.
    from: Vec<f32>,
    to: Vec<f32>,
    /// When the current transition started; `None` once it has settled.
    started: Option<Instant>,
}

impl SeriesMotion {
    fn new() -> Self {
        Self {
            target: Vec::new(),
            from: Vec::new(),
            to: Vec::new(),
            started: None,
        }
    }

    /// Feed the latest raw series (and optional fixed y-scale) and return the
    /// normalised `0..=1` heights to draw this frame.
    fn update(
        &mut self,
        ctx: &egui::Context,
        values: &[f32],
        scale: Option<f32>,
    ) -> Vec<f32> {
        if values != self.target.as_slice() {
            let now = Instant::now();
            // Capture what is currently on screen as the new starting shape,
            // so an update arriving mid-animation continues from there.
            self.from = self.current(now);
            self.to = normalize_series(values, scale);
            self.target.clear();
            self.target.extend_from_slice(values);
            self.started = Some(now);
        }
        let now = Instant::now();
        let shown = self.current(now);
        if let Some(started) = self.started {
            if now.saturating_duration_since(started) < GRAPH_ANIM {
                ctx.request_repaint();
            } else {
                self.started = None;
            }
        }
        shown
    }

    /// Current interpolated curve at `now` (ease-out cubic).
    fn current(&self, now: Instant) -> Vec<f32> {
        if self.to.is_empty() {
            return Vec::new();
        }
        let Some(started) = self.started else {
            return self.to.clone();
        };
        let t = now.saturating_duration_since(started).as_secs_f32()
            / GRAPH_ANIM.as_secs_f32();
        if t >= 1.0 {
            return self.to.clone();
        }
        let ease = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
        blend_curves(&self.from, &self.to, ease)
    }
}

/// Normalise raw series values to `0..=1` against `scale` (or the observed
/// maximum when no fixed scale is given). Non-finite samples fall back to 0.
fn normalize_series(values: &[f32], scale: Option<f32>) -> Vec<f32> {
    let max = scale
        .filter(|s| *s > 0.0)
        .unwrap_or_else(|| values.iter().fold(0.0f32, |m, v| m.max(*v)).max(1.0));
    values
        .iter()
        .map(|v| {
            let frac = v / max;
            if frac.is_finite() {
                frac.clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
        .collect()
}

/// Blend two normalised curves across x: sample `from` at the same normalised
/// x positions as `to`, then move every point toward `to` by `t` (0..=1).
fn blend_curves(from: &[f32], to: &[f32], t: f32) -> Vec<f32> {
    if from.len() < 2 || to.len() < 2 {
        return to.to_vec();
    }
    let last_from = from.len() - 1;
    let last_to = to.len() - 1;
    to.iter()
        .enumerate()
        .map(|(i, &end)| {
            let u = i as f32 / last_to as f32;
            let pos = u * last_from as f32;
            let seg = (pos.floor() as usize).min(last_from - 1);
            let frac = pos - seg as f32;
            let start = from[seg] + (from[seg + 1] - from[seg]) * frac;
            start + (end - start) * t
        })
        .collect()
}

/// Paint one dashboard card into `rect`.
///
/// The content lives in a child `Ui` bounded by `rect`, so a long label wraps
/// (or truncates) inside the card instead of collapsing the grid column.
fn dash_card(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    card: &DashCard,
    accent: theme::Accent,
) {
    ui.painter().rect(
        rect,
        egui::CornerRadius::ZERO,
        color::PANEL_FILL,
        egui::Stroke::new(1.0, color::STROKE_1),
        egui::StrokeKind::Inside,
    );
    let m = 12.0;
    let inner = egui::Rect::from_min_size(
        rect.min + egui::vec2(m, m),
        egui::vec2(
            (rect.width() - 2.0 * m).max(0.0),
            (rect.height() - 2.0 * m).max(0.0),
        ),
    );
    // `new_child` inherits the parent's layout, and the parent here is a
    // horizontal grid row — force a top-down stack inside the card.
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
    );
    // `new_child` inherits the parent's clip rect, not `max_rect` — clip to the
    // card so nothing can ever paint across the hairline border.
    child.shrink_clip_rect(rect);

    child.label(theme::eyebrow(card.title));
    if let Some((value, unit)) = &card.figure {
        child.horizontal(|ui| {
            ui.label(
                egui::RichText::new(value.as_str())
                    .font(theme::mono_bold(24.0))
                    .color(color::TEXT_1),
            );
            if !unit.is_empty() {
                ui.label(
                    egui::RichText::new(unit.as_str())
                        .font(theme::mono(12.0))
                        .color(color::TEXT_3),
                );
            }
        });
    }
    if let Some(heading) = &card.heading {
        child.add(
            egui::Label::new(
                egui::RichText::new(heading.as_str())
                    .font(theme::ui_bold(14.0))
                    .color(color::TEXT_1),
            )
            .truncate(),
        );
    }
    if let Some(sub) = &card.sub {
        child.add(egui::Label::new(theme::hint(sub.as_str())).truncate());
    }
    for (key, value) in &card.rows {
        child.horizontal(|ui| {
            ui.label(theme::meta(key.as_str()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(theme::code(value.as_str()));
            });
        });
    }

    // The sparkline anchors to the bottom of the card and takes the space left.
    if !card.series.is_empty() {
        let chart_h = (inner.bottom() - child.cursor().min.y).max(28.0);
        let (chart_rect, _) =
            child.allocate_exact_size(egui::vec2(inner.width(), chart_h), egui::Sense::hover());
        sparkline(child.painter(), chart_rect, &card.series, accent);
    }
}

/// A sparkline: baseline hairline, translucent accent area under the curve, the
/// curve itself and a dot on the newest sample. Pure `Painter` work, so it
/// costs nothing in the layout.
///
/// Samples are joined with a monotone cubic Hermite spline (Fritsch–Carlson),
/// not straight segments: the curve is smooth between samples, while the
/// monotone tangents prevent overshoot around peaks, flat shelves and turns.
/// The stroke and the area fill both follow the same interpolated curve.
fn sparkline(
    painter: &egui::Painter,
    rect: egui::Rect,
    fracs: &[f32],
    accent: theme::Accent,
) {
    painter.hline(
        rect.x_range(),
        rect.bottom(),
        egui::Stroke::new(1.0, color::STROKE_1),
    );
    if fracs.len() < 2 {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "no data yet",
            theme::mono(11.0),
            color::TEXT_4,
        );
        return;
    }
    let n = fracs.len();
    let tangents = monotone_tangents(fracs);
    let x_at = |i: usize| rect.left() + (i as f32 / (n - 1) as f32) * rect.width();
    let y_at = |frac: f32| rect.bottom() - 2.0 - frac.clamp(0.0, 1.0) * (rect.height() - 6.0);
    // Hermite interpolation on sample segment `seg` at t in 0..=1.
    let sample = |seg: usize, t: f32| -> f32 {
        let (p0, p1) = (fracs[seg], fracs[seg + 1]);
        let (m0, m1) = (tangents[seg], tangents[seg + 1]);
        let t2 = t * t;
        let t3 = t2 * t;
        (2.0 * t3 - 3.0 * t2 + 1.0) * p0
            + (t3 - 2.0 * t2 + t) * m0
            + (-2.0 * t3 + 3.0 * t2) * p1
            + (t3 - t2) * m1
    };

    // Area fill: one 2px column at a time, following the same spline — cheap,
    // and no tessellation needed.
    let col_w = 2.0f32;
    let width = rect.width().max(1e-4);
    let mut x = rect.left();
    while x < rect.right() {
        let u = ((x - rect.left()) / width) * (n - 1) as f32;
        let seg = (u.floor() as usize).min(n - 2);
        let t = (u - seg as f32).clamp(0.0, 1.0);
        let y = y_at(sample(seg, t));
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(x, y),
                egui::vec2(col_w.min(rect.right() - x), (rect.bottom() - y).max(0.0)),
            ),
            egui::CornerRadius::ZERO,
            accent.chart_area,
        );
        x += col_w;
    }

    // Stroke: resample each spline segment every ~3px of x so a short series
    // (few samples, wide gaps) still draws as a genuinely smooth curve.
    let seg_px = rect.width() / (n - 1) as f32;
    let steps = ((seg_px / 3.0).ceil() as usize).clamp(1, 64);
    let mut pts = Vec::with_capacity(n + steps);
    pts.push(egui::pos2(x_at(0), y_at(fracs[0])));
    for seg in 0..n - 1 {
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let x = x_at(seg) + (x_at(seg + 1) - x_at(seg)) * t;
            pts.push(egui::pos2(x, y_at(sample(seg, t))));
        }
    }

    // `Painter::line` takes the points **by value**, so read the last point
    // before the move; the dot is painted after the line so it sits on top.
    let last = pts.last().copied();
    painter.line(pts, egui::Stroke::new(1.5, accent.base));
    if let Some(last) = last {
        painter.circle_filled(last, 2.0, accent.base);
    }
}

/// Fritsch–Carlson monotone tangents (change per sample) for a uniformly
/// spaced series, used by the dashboard sparkline's cubic Hermite spline.
fn monotone_tangents(values: &[f32]) -> Vec<f32> {
    let n = values.len();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![0.0];
    }
    let mut delta = Vec::with_capacity(n - 1);
    for i in 0..n - 1 {
        delta.push(values[i + 1] - values[i]);
    }
    let mut m = vec![0.0f32; n];
    m[0] = delta[0];
    m[n - 1] = delta[n - 2];
    for i in 1..n - 1 {
        let (d0, d1) = (delta[i - 1], delta[i]);
        // Harmonic mean keeps monotone runs monotone and flattens at turns,
        // so a peak or flat shelf never gets an overshooting bulge.
        m[i] = if d0 * d1 > 0.0 {
            2.0 * d0 * d1 / (d0 + d1)
        } else {
            0.0
        };
    }
    // Fritsch–Carlson clamp: keep each segment's tangents inside the
    // monotonicity circle (alpha^2 + beta^2 <= 9).
    for i in 0..n - 1 {
        let d = delta[i];
        if d.abs() < 1e-6 {
            m[i] = 0.0;
            m[i + 1] = 0.0;
            continue;
        }
        let a = m[i] / d;
        let b = m[i + 1] / d;
        let len = a * a + b * b;
        if len > 9.0 {
            let tau = 3.0 / len.sqrt();
            m[i] = tau * a * d;
            m[i + 1] = tau * b * d;
        }
    }
    m
}

/// Mean of a series; `None` when empty.
fn mean(values: &[f32]) -> Option<f32> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f32>() / values.len() as f32)
    }
}

/// (min, max) of a series; `(None, None)` when empty.
fn min_max(values: &[f32]) -> (Option<f32>, Option<f32>) {
    values.iter().fold((None, None), |(lo, hi), v| {
        (
            Some(lo.map_or(*v, |l| l.min(*v))),
            Some(hi.map_or(*v, |h| h.max(*v))),
        )
    })
}

/// "32.9 t/s" / "—" for a speed sample.
fn tok_s1(v: Option<f32>) -> String {
    v.map(|x| format!("{x:.1} t/s"))
        .unwrap_or_else(|| "—".to_string())
}
fn tok_s0(v: Option<f32>) -> String {
    v.map(|x| format!("{x:.0} t/s"))
        .unwrap_or_else(|| "—".to_string())
}

/// Impulse checkbox (§1.2 controls): a 16px zero-radius hairline square,
/// **filled with the accent when on and empty when off**, with the check mark
/// in black on the accent fill. The label (when present) is part of the hit
/// area. Returns `true` when the state changed this frame.
///
/// The square and label are added **directly to the caller's ui** — no nested
/// child row — so the caller's layout governs their placement: inside a
/// horizontal toolbar row the square shares the row's centreline with the
/// other controls. (A nested `ui.horizontal` used to pin the block to the top
/// of the row instead of the row centre.)
fn theme_checkbox(
    ui: &mut egui::Ui,
    on: &mut bool,
    text: &str,
    accent: theme::Accent,
) -> bool {
    let side = 16.0;
    let mut state = *on;
    let mut changed = false;
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    if state {
        painter.rect_filled(rect, egui::CornerRadius::ZERO, accent.base);
    } else if hovered {
        painter.rect_filled(rect, egui::CornerRadius::ZERO, color::HOVER);
    }
    painter.rect_stroke(
        rect,
        egui::CornerRadius::ZERO,
        egui::Stroke::new(
            1.0,
            if hovered { color::STROKE_3 } else { color::STROKE_2 },
        ),
        egui::StrokeKind::Inside,
    );
    if state {
        // Check mark in black on the accent fill — the theme never signals
        // state by color alone.
        let inset = 3.5;
        let mid = rect.center().y;
        painter.line(
            vec![
                egui::pos2(rect.left() + inset, mid + 0.5),
                egui::pos2(rect.left() + inset + 3.0, mid + 3.5),
                egui::pos2(rect.right() - inset, mid - 3.5),
            ],
            egui::Stroke::new(2.0, accent.fg),
        );
    }
    if response.clicked() {
        state = !state;
        changed = true;
    }
    if !text.is_empty() {
        let label = ui.add(
            egui::Label::new(
                theme::meta(text).color(if state { color::TEXT_1 } else { color::TEXT_2 }),
            )
            .sense(egui::Sense::click()),
        );
        if label.clicked() {
            state = !state;
            changed = true;
        }
    }
    *on = state;
    changed
}
