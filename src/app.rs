//! Main application: window layout, tabs (Run / Terminal / Dashboard /
//! Settings), engine lifecycle, and event polling.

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
};

/// The rustingstrata version this GUI's telemetry parsers target.
pub const TARGET_CLI_VERSION: &str = "1.8.5";

const MAX_LOG_LINES: usize = 4000;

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
    /// Non-painting work: drain engine events, sampler and metrics channels.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // --- top bar ---------------------------------------------------------
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(format!(
                    "RuststrataUI v{}",
                    env!("CARGO_PKG_VERSION")
                ));
                ui.separator();
                ui.label("Command:");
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
                ui.separator();
                let running = self.run.is_some();
                if ui
                    .add_enabled(!running, egui::Button::new("▶ Start"))
                    .clicked()
                {
                    self.start_engine();
                }
                if ui
                    .add_enabled(running, egui::Button::new("■ Stop"))
                    .clicked()
                {
                    self.stop_engine();
                }
                ui.separator();
                ui.label(&self.status);
            });
        });

        // --- central panel ----------------------------------------------------
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                let tabs = ["Run", "Terminal", "Dashboard", "Settings"];
                let mut new_tab = None;
                for (i, name) in tabs.iter().enumerate() {
                    if ui.selectable_label(self.tab == i, *name).clicked() {
                        new_tab = Some(i);
                    }
                }
                if let Some(i) = new_tab {
                    self.tab = i;
                }
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        if let Some(r) = &self.run {
                            ui.label(
                                egui::RichText::new(format!("● running, pid {}", r.pid))
                                    .color(egui::Color32::LIGHT_GREEN),
                            );
                        }
                    },
                );
            });
            ui.separator();
            match self.tab {
                0 => self.render_run_tab(ui),
                1 => self.render_terminal_tab(ui),
                2 => self.render_dashboard(ui),
                _ => self.render_settings_tab(ui),
            }
        });
    }
}

// --- tab renderers -----------------------------------------------------------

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
                egui::CollapsingHeader::new(*section)
                    .default_open(open)
                    .show(ui, |ui| {
                        egui::Grid::new(*section)
                            .num_columns(2)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                for spec in section_specs {
                                    self.render_arg(ui, spec);
                                    ui.end_row();
                                }
                            });
                    });
            }
            ui.add_space(8.0);
            ui.separator();
            ui.strong("Command preview");
            ui.label(
                egui::RichText::new(preview.join(" "))
                    .monospace()
                    .weak(),
            );
        });
    }

    fn render_arg(&mut self, ui: &mut egui::Ui, spec: &ArgSpec) {
        let long = spec.long;
        ui.label(egui::RichText::new(format!("--{long}")).monospace())
            .on_hover_text(spec.help);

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
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.autoscroll, "autoscroll");
            if ui.button("Clear").clicked() {
                self.logs.clear();
            }
            ui.label(format!("{} lines", self.logs.len()));
        });
        ui.separator();

        let follow = self.autoscroll;
        egui::ScrollArea::vertical()
            .stick_to_bottom(follow)
            .show(ui, |ui| {
                for line in &self.logs {
                    let color = match line.kind {
                        LogKind::Out => egui::Color32::GRAY,
                        LogKind::Err => egui::Color32::from_rgb(230, 150, 80),
                        LogKind::Sys => egui::Color32::from_rgb(120, 170, 230),
                    };
                    ui.label(egui::RichText::new(&line.text).monospace().color(color));
                }
            });

        // Interactive stdin for `chat`.
        if self.command == "chat" && self.run.is_some() {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("chat ▸");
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

        ui.horizontal(|ui| {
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
            ui.label(
                egui::RichText::new(format!("engine reported: {}", hints.join(" · ")))
                    .weak()
                    .small(),
            );
        }
        if self.tracker.unparsed_suspicious > 0 {
            ui.label(
                egui::RichText::new(format!(
                    "note: {} tok/s lines did not match the 1.8.5 parsers — the log \
                     format may have changed; the raw log below is unaffected",
                    self.tracker.unparsed_suspicious
                ))
                .weak()
                .small()
                .color(egui::Color32::YELLOW),
            );
        }

        // Sparkline of recent decode speeds.
        ui.add_space(6.0);
        ui.strong("Decode tok/s (recent)");
        let history: Vec<f32> = self.tracker.history(240).filter_map(|s| s.decode).collect();
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 140.0),
            egui::Sense::hover(),
        );
        let painter = ui.painter();
        painter.hline(
            rect.x_range(),
            rect.bottom(),
            egui::Stroke::new(1.0, egui::Color32::DARK_GRAY),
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
            painter.line(
                pts,
                egui::Stroke::new(2.0, egui::Color32::from_rgb(130, 220, 130)),
            );
            ui.label(
                egui::RichText::new(format!("peak {:.1} tok/s", max)).weak().small(),
            );
        } else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "no speed data yet — start a run",
                egui::FontId::default(),
                egui::Color32::GRAY,
            );
        }

        // Structured serve metrics (raw until the schema is confirmed).
        if self.command == "serve" {
            ui.add_space(6.0);
            for (title, body) in [
                ("/metrics", self.serve_metrics.as_ref()),
                ("/v1/vram", self.serve_vram.as_ref()),
            ] {
                ui.strong(format!("serve {title} (raw)"));
                let text = body
                    .cloned()
                    .unwrap_or_else(|| "(no data yet — start serve)".to_string());
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_max_height(150.0);
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.label(egui::RichText::new(text).monospace().small());
                    });
                });
            }
        }
    }

    fn render_settings_tab(&mut self, ui: &mut egui::Ui) {
        ui.strong("Engine (rust.exe)");
        ui.horizontal(|ui| {
            ui.label("Path:");
            if ui
                .add(
                    egui::TextEdit::singleline(&mut self.settings.engine_path)
                        .hint_text("empty = rust.exe next to this app"),
                )
                .changed()
            {
                let _ = self.settings.save();
            }
            if ui.button("Browse…").clicked() {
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
        ui.horizontal(|ui| {
            if ui.button("Check version").clicked() {
                self.check_engine_version();
            }
            if let Some(v) = &self.engine_version {
                let ok = v.contains(TARGET_CLI_VERSION);
                let color = if ok {
                    egui::Color32::LIGHT_GREEN
                } else {
                    egui::Color32::YELLOW
                };
                ui.label(
                    egui::RichText::new(format!("{v}  (target: {TARGET_CLI_VERSION})"))
                        .color(color),
                );
            }
        });

        ui.separator();
        ui.strong("Presets");
        ui.horizontal(|ui| {
            if ui.button("Save preset…").clicked() {
                self.save_preset();
            }
            if ui.button("Load preset…").clicked() {
                self.load_preset();
            }
        });
        ui.label(
            egui::RichText::new(
                "Presets use the engine's own `name = value` format and can be passed \
                 to rust.exe with --preset.",
            )
            .weak()
            .small(),
        );

        ui.separator();
        ui.label(
            egui::RichText::new(format!(
                "Settings file: {}",
                Settings::dir().join("settings.json").display()
            ))
            .weak()
            .small(),
        );
    }
}

fn stat_card(ui: &mut egui::Ui, title: &str, value: String) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(title).weak().small());
            ui.strong(value);
        });
    });
    ui.separator();
}
