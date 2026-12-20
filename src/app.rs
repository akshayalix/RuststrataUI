//! Main application: Impulse-shell layout (top bar / sidebar / status strip),
//! engine lifecycle, event polling, and the four restyled tab bodies.
//! Design language: `UI_IMPULSE.md` + `src/theme.rs`.

use std::{
    collections::BTreeMap,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use eframe::egui;

use crate::{
    cli_spec::{self, ArgSpec, ArgValue, Kind},
    runner::{EngineEvent, EngineRun, Stream},
    settings::{Settings, resolve_engine_path},
    sysstats::{self, SysSample},
    telemetry::{self, SpeedTracker},
    theme::{self, color},
};

const MAX_LOG_LINES: usize = 4000;

/// Impulse shell metrics (UI_IMPULSE.md §1.5): header 52, status bar 30.
const TOP_BAR_HEIGHT: f32 = 52.0;
const STATUS_BAR_HEIGHT: f32 = 30.0;
const SIDEBAR_WIDTH: f32 = 220.0;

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
    ("02", "TERMINAL"),
    ("03", "DASHBOARD"),
    ("04", "SETTINGS"),
];

pub struct App {
    settings: Settings,
    command: String,
    values: BTreeMap<String, BTreeMap<String, ArgValue>>,
    run: Option<EngineRun>,
    logs: Vec<LogLine>,
    autoscroll: bool,
    stdin_text: String,
    tracker: SpeedTracker,
    sys_rx: crossbeam_channel::Receiver<SysSample>,
    sys_sample: Option<SysSample>,
    metrics_rx: Option<crossbeam_channel::Receiver<Option<(Option<String>, Option<String>)>>>,
    serve_metrics: Option<String>,
    serve_vram: Option<String>,
    metrics_due: Option<Instant>,
    tab: usize,
    status: String,
    engine_version: Option<String>,
    /// The Impulse theme is installed once, on the first frame (§4 phase 1).
    theme_applied: bool,
}

impl App {
    pub fn new() -> Self {
        let settings = Settings::load();
        let mut values = settings.values.clone();
        for c in cli_spec::COMMANDS {
            values.entry(c.to_string()).or_default();
        }
        let command = if cli_spec::COMMANDS.contains(&settings.last_command.as_str()) {
            settings.last_command.clone()
        } else {
            "chat".to_string()
        };
        Self {
            settings,
            command,
            values,
            run: None,
            logs: Vec::new(),
            autoscroll: true,
            stdin_text: String::new(),
            tracker: SpeedTracker::new(),
            sys_rx: sysstats::spawn_sampler(),
            sys_sample: None,
            metrics_rx: None,
            serve_metrics: None,
            serve_vram: None,
            metrics_due: None,
            tab: 0,
            status: "idle".to_string(),
            engine_version: None,
            theme_applied: false,
        }
    }

    fn push_log(&mut self, kind: LogKind, text: String) {
        self.logs.push(LogLine { kind, text });
        if self.logs.len() > MAX_LOG_LINES {
            let excess = self.logs.len() - MAX_LOG_LINES;
            self.logs.drain(..excess);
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
        let vmap = self.values.entry(self.command.clone()).or_default();
        let argv = cli_spec::build_argv(&self.command, vmap);
        match EngineRun::spawn(&exe.to_string_lossy(), &argv) {
            Ok(r) => {
                self.push_log(LogKind::Sys, format!("$ {}", argv.join(" ")));
                self.tracker.reset();
                self.status = format!("running (pid {})", r.pid);
                self.metrics_due = Some(Instant::now());
                self.run = Some(r);
                let _ = self.settings.save();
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

    fn save_preset(&mut self) {
        let dir = Settings::presets_dir();
        let _ = std::fs::create_dir_all(&dir);
        let dlg = rfd::FileDialog::new()
            .set_directory(dir)
            .add_filter("Preset", &["txt", "preset"]);
        if let Some(path) = dlg.save_file() {
            let vmap = self.values.entry(self.command.clone()).or_default();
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
                    let vmap = self.values.entry(self.command.clone()).or_default();
                    for (k, v) in preset {
                        vmap.insert(k, v);
                    }
                    let _ = self.settings.save();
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
                        self.serve_metrics = None;
                        self.serve_vram = None;
                        self.metrics_due = None;
                        let _ = self.settings.save();
                        repaint = true;
                    }
                }
            }
            if self.run.is_some() {
                repaint = true;
            }

            // Poll the serve endpoints once per second while it runs.
            if self.run.is_some() && self.command == "serve" {
                let due = self.metrics_due.unwrap_or_else(Instant::now);
                if due.elapsed() >= Duration::from_secs(1) {
                    self.metrics_due = Some(Instant::now());
                    let vmap = self.values.entry(self.command.clone()).or_default();
                    let addr = cli_spec::serve_addr(vmap);
                    let (tx, rx) = crossbeam_channel::bounded(1);
                    self.metrics_rx = Some(rx);
                    std::thread::spawn(move || {
                        let (m, v) = telemetry::fetch_serve_metrics(&addr);
                        let _ = tx.send(Some((m, v)));
                    });
                }
            }
        }

        if let Some((m, v)) = self
            .metrics_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
            .flatten()
        {
            self.serve_metrics = m;
            self.serve_vram = v;
            self.metrics_rx = None;
            repaint = true;
        }

        while let Ok(s) = self.sys_rx.try_recv() {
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
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.theme_applied {
            theme::apply(ctx);
            self.theme_applied = true;
        }
        self.poll(ctx);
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
                    .inner_margin(egui::Margin::same(7.0)),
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
                    .inner_margin(egui::Margin::same(0.0)),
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
                    .inner_margin(egui::Margin::same(0.0)),
            )
            .show(ui, |ui| self.render_sidebar(ui));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(color::STAGE_BASE)
                    .corner_radius(egui::CornerRadius::ZERO)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ui, |ui| match self.tab {
                0 => self.render_run_tab(ui),
                1 => self.render_terminal_tab(ui),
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
            square_dot(ui, 10.0, color::ACCENT);
            ui.label(theme::heading("RuststrataUI"));
            ui.label(
                theme::meta(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .color(color::TEXT_4),
            );
            ui.add_space(16.0);

            // command selector
            egui::ComboBox::from_label("command")
                .selected_text(self.command.clone())
                .show_ui(ui, |ui| {
                    for c in cli_spec::COMMANDS {
                        if ui
                            .selectable_value(&mut self.command, c.to_string(), *c)
                            .clicked()
                        {
                            self.settings.last_command = self.command.clone();
                            let _ = self.settings.save();
                        }
                    }
                });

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
                            egui::RichText::new("▶ START").color(color::ACCENT_FG),
                        )
                        .fill(color::ACCENT)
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

        // brand pulse along the bar's bottom edge (§2)
        paint_pulse(ui);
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
                color::ACCENT,
            );
        }
        painter.text(
            egui::pos2(rect.left() + 18.0, rect.center().y),
            egui::Align2::CENTER_LEFT,
            num,
            theme::mono(11.0),
            color::TEXT_4,
        );
        painter.text(
            egui::pos2(rect.left() + 46.0, rect.center().y),
            egui::Align2::CENTER_LEFT,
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
                (color::ACCENT, "RUNNING")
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
            });
        });
    }
}

// --- tab renderers -------------------------------------------------------------

impl App {
    fn render_run_tab(&mut self, ui: &mut egui::Ui) {
        let command = self.command.clone();
        let specs = cli_spec::specs_for(&command);
        self.values.entry(command.clone()).or_default();
        let preview = {
            let v = &self.values[&command];
            cli_spec::build_argv(&command, v)
        };

        egui::ScrollArea::vertical().show(ui, |ui| {
            for section in cli_spec::SECTIONS {
                let section_specs: Vec<&ArgSpec> = specs
                    .iter()
                    .filter(|s| s.section == *section)
                    .collect();
                if section_specs.is_empty() {
                    continue;
                }
                let open = *section == "Model" || *section == "Hardware";
                egui::CollapsingHeader::new(theme::group(*section))
                    .default_open(open)
                    .show(ui, |ui| {
                        egui::Grid::new(*section)
                            .num_columns(2)
                            .spacing([12.0, 8.0])
                            .show(ui, |ui| {
                                for spec in section_specs {
                                    self.render_arg(ui, spec);
                                    ui.end_row();
                                }
                            });
                    });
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
            .entry(self.command.clone())
            .or_default()
            .entry(long.to_string())
            .or_default()
            .clone();
        let mut next = current;

        match &spec.kind {
            Kind::Flag => {
                let mut on = matches!(next, ArgValue::On);
                if ui.checkbox(&mut on, "").changed() {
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

        *self
            .values
            .entry(self.command.clone())
            .or_default()
            .entry(long.to_string())
            .or_default() = next;
    }

    fn render_terminal_tab(&mut self, ui: &mut egui::Ui) {
        // toolbar
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.autoscroll, "autoscroll");
            if ui.button("Clear").clicked() {
                self.logs.clear();
            }
            ui.label(theme::meta(format!("{} lines", self.logs.len())));
        });
        ui.add_space(6.0);

        // log area: recessed mono frame
        let follow = self.autoscroll;
        recessed_frame(ui, |ui| {
            egui::ScrollArea::vertical()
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

        // Interactive stdin for `chat`.
        if self.command == "chat" && self.run.is_some() {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(theme::code("/").color(color::ACCENT));
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.stdin_text)
                        .hint_text("type a message, Enter or Send to submit"),
                );
                let send = ui.button("Send").clicked();
                let enter =
                    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if send || enter {
                    let text = std::mem::take(&mut self.stdin_text);
                    if !text.trim().is_empty() {
                        self.push_log(LogKind::Sys, format!("» {text}"));
                        let err = self
                            .run
                            .as_mut()
                            .and_then(|run| run.write_stdin(&text).err());
                        if let Some(e) = err {
                            self.push_log(LogKind::Err, format!("stdin: {e}"));
                        }
                    }
                }
            });
        }
    }

    fn render_dashboard(&self, ui: &mut egui::Ui) {
        let latest = self.tracker.latest().cloned();
        let sys = self.sys_sample.clone();
        let ctx_val = self
            .values
            .get(&self.command)
            .and_then(|m| m.get("ctx"))
            .map(|v| match v {
                ArgValue::Val(s) => s.clone(),
                _ => String::new(),
            })
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "engine default".to_string());

        egui::ScrollArea::vertical().show(ui, |ui| {
            // stat cards (hairline frames, eyebrow label + mono figure)
            egui::Grid::new("stats")
                .num_columns(3)
                .spacing([10.0, 10.0])
                .show(ui, |ui| {
                    stat_card(
                        ui,
                        "Decode",
                        latest
                            .as_ref()
                            .and_then(|s| s.decode)
                            .map(|v| format!("{v:.1} tok/s"))
                            .unwrap_or_else(|| "—".to_string()),
                    );
                    stat_card(
                        ui,
                        "Prefill",
                        latest
                            .as_ref()
                            .and_then(|s| s.prefill)
                            .map(|v| format!("{v:.0} tok/s"))
                            .unwrap_or_else(|| "—".to_string()),
                    );
                    stat_card(
                        ui,
                        "CPU",
                        sys.as_ref()
                            .map(|s| format!("{:.0} %", s.cpu_pct))
                            .unwrap_or_else(|| "—".to_string()),
                    );
                    ui.end_row();
                    stat_card(
                        ui,
                        "System RAM",
                        sys.as_ref()
                            .map(|s| format!("{} / {} MiB", s.ram_used_mib, s.ram_total_mib))
                            .unwrap_or_else(|| "—".to_string()),
                    );
                    if let Some(gpu) = sys.as_ref().and_then(|s| s.gpus.first()) {
                        let v = match (gpu.used_mib, gpu.total_mib) {
                            (Some(u), Some(t)) => format!("{u} / {t} MiB"),
                            _ => "n/a".to_string(),
                        };
                        stat_card(ui, &format!("VRAM · {}", gpu.name), v);
                    }
                    stat_card(ui, "Context", ctx_val);
                    ui.end_row();
                });

            // Engine-reported hints scraped from its logs.
            let mut hints = Vec::new();
            if let Some(m) = self.tracker.vram_free_mib {
                hints.push(format!("{m} MB VRAM free"));
            }
            if let Some(m) = self.tracker.ram_reserved_mib {
                hints.push(format!("{m} MB RAM reserved"));
            }
            if !hints.is_empty() {
                ui.add_space(10.0);
                ui.label(theme::hint(format!("engine reported: {}", hints.join(" · "))));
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

            // Sparkline of recent decode speeds, in accent.
            ui.add_space(12.0);
            ui.label(theme::group("Decode tok/s (recent)"));
            ui.add_space(4.0);
            let history: Vec<f32> = self.tracker.history(240).filter_map(|s| s.decode).collect();
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), 140.0),
                egui::Sense::hover(),
            );
            let painter = ui.painter();
            painter.hline(
                rect.x_range(),
                rect.bottom(),
                egui::Stroke::new(1.0, color::STROKE_1),
            );
            if history.len() >= 2 {
                let max = history.iter().cloned().fold(0.0f32, f32::max).max(1.0);
                let n = history.len();
                let pts: Vec<egui::Pos2> = history
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let x = rect.left() + (i as f32 / (n - 1) as f32) * rect.width();
                        let y = rect.bottom() - 4.0 - (v / max) * (rect.height() - 8.0);
                        egui::pos2(x, y)
                    })
                    .collect();
                painter.line(pts, egui::Stroke::new(2.0, color::ACCENT));
                ui.label(theme::hint(format!("peak {:.1} tok/s", max)));
            } else {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "no speed data yet — start a run",
                    theme::mono(12.0),
                    color::TEXT_4,
                );
            }

            // Structured serve metrics (raw until the schema is confirmed).
            if self.command == "serve" {
                for (title, body) in [
                    ("/metrics", self.serve_metrics.as_ref()),
                    ("/v1/vram", self.serve_vram.as_ref()),
                ] {
                    ui.add_space(12.0);
                    ui.label(theme::group(format!("serve {title} (raw)")));
                    ui.add_space(4.0);
                    let text = body
                        .cloned()
                        .unwrap_or_else(|| "(no data yet — start serve)".to_string());
                    recessed_frame(ui, |ui| {
                        ui.set_max_height(150.0);
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.label(theme::code(text));
                        });
                    });
                }
            }
        });
    }

    fn render_settings_tab(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // Engine section (framed)
            framed_section(ui, "Engine (rust.exe)", |ui| {
                ui.horizontal(|ui| {
                    ui.label(theme::label("Path"));
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut self.settings.engine_path)
                                .hint_text("empty = rust.exe next to this app"),
                        )
                        .changed()
                    {
                        let _ = self.settings.save();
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
                            let _ = self.settings.save();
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

/// Brand pulse: a faint accent baseline with a small ECG beat, painted along
/// the top bar's bottom edge (§2).
fn paint_pulse(ui: &egui::Ui) {
    let painter = ui.painter();
    let origin = ui.cursor();
    let width = ui.available_width();
    // Mirror the sparkline's proven `rect.x_range()` / `rect.bottom()` pattern.
    let rect = egui::Rect::from_min_size(origin, egui::vec2(width, 0.0));
    painter.hline(
        rect.x_range(),
        rect.bottom(),
        egui::Stroke::new(1.0, color::ACCENT_EDGE),
    );
    let scale = 2.0;
    let bx = origin.x + width * 0.25;
    let pts = vec![
        egui::pos2(bx, origin.y),
        egui::pos2(bx + 2.6 * scale, origin.y - 4.0 * scale),
        egui::pos2(bx + 5.4 * scale, origin.y + 4.4 * scale),
        egui::pos2(bx + 7.4 * scale, origin.y),
    ];
    painter.line(pts, egui::Stroke::new(1.5, color::ACCENT));
}

/// Recessed (sunken) hairline frame for terminals, code and the command
/// preview.
fn recessed_frame(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(color::SUNKEN)
        .stroke(egui::Stroke::new(1.0, color::STROKE_1))
        .corner_radius(egui::CornerRadius::ZERO)
        .inner_margin(egui::Margin::same(10.0))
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
        .inner_margin(egui::Margin::same(12.0))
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

/// One dashboard stat card: hairline frame, eyebrow label + mono figure value.
fn stat_card(ui: &mut egui::Ui, title: &str, value: String) {
    egui::Frame::NONE
        .fill(color::PANEL_FILL)
        .stroke(egui::Stroke::new(1.0, color::STROKE_1))
        .corner_radius(egui::CornerRadius::ZERO)
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(theme::eyebrow(title));
                ui.label(
                    egui::RichText::new(value)
                        .font(theme::mono_bold(20.0))
                        .color(color::TEXT_1),
                );
            });
        });
}