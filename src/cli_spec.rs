//! Declarative specification of the `rust.exe` argument surface for the
//! subcommand the GUI drives (`serve` — the serve/chat selector was removed
//! and `serve` is the only command), transcribed from `rust.exe <cmd> --help`
//! of rustingstrata 1.8.5.
//!
//! The spec drives both the GUI form (one widget per option) and the exact
//! argv built at launch time, so the two can never drift apart.

use std::collections::BTreeMap;

use anyhow::{Context, Result};

/// A single option's current state.
#[derive(Clone, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ArgValue {
    /// Flag not passed / field left empty (engine default applies).
    #[default]
    Off,
    /// Bare boolean flag passed (`--gpu`).
    On,
    /// Option passed with a value (`--ctx 8192`). Also covers tri-state
    /// flags like `--think false` and optional-value flags like `--mtp 4`.
    Val(String),
}

/// Which widget the option renders as.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// Checkbox; emits `--name` when checked.
    Flag,
    /// Free text field.
    Text,
    /// Numeric field (hint only; the value is passed through as text).
    Number,
    /// Dropdown with a fixed option list; empty selection = not passed.
    Enum(Vec<String>),
    /// Text field + Browse button; `gguf` sets the file filter.
    File { gguf: bool },
    /// Text field + Browse-folder button.
    Dir,
}

pub struct ArgSpec {
    pub long: &'static str,
    pub kind: Kind,
    pub section: &'static str,
    pub help: &'static str,
    /// Repeatable flags (e.g. `--lora`): the field accepts `;`-separated values.
    pub repeatable: bool,
}

pub const SECTIONS: &[&str] = &[
    "Model",
    "Hardware",
    "Context & cache",
    "Sampling",
    "Speculative",
    "Thinking",
    "Serving",
];

// --- compact constructors -------------------------------------------------

fn flag(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Flag, section, help, repeatable: false }
}
fn text(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Text, section, help, repeatable: false }
}
fn number(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Number, section, help, repeatable: false }
}
fn enum_(long: &'static str, section: &'static str, help: &'static str, options: &[&str]) -> ArgSpec {
    ArgSpec {
        long,
        kind: Kind::Enum(options.iter().map(|s| s.to_string()).collect()),
        section,
        help,
        repeatable: false,
    }
}
fn file(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::File { gguf: true }, section, help, repeatable: false }
}
fn any_file(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::File { gguf: false }, section, help, repeatable: false }
}
fn dir(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Dir, section, help, repeatable: false }
}
fn repeatable(mut s: ArgSpec) -> ArgSpec {
    s.repeatable = true;
    s
}

const KV_OPTIONS: &[&str] = &["f16", "q8", "q4", "q2", "turbo4", "turbo3", "turbo2"];

/// Options shared by `chat` and `serve` (identical in the CLI's help output).
fn common_specs() -> Vec<ArgSpec> {
    let v = vec![
        // --- Model ---
        file("model", "Model", "GGUF model file"),
        file("ple", "Model", "GGUF holding the n-gram table (PLE), or a split-model shard in another folder"),
        file("mmproj", "Model", "Multimodal projector GGUF; 'none' loads no projector"),
        file("mtp-model", "Model", "Standalone MTP draft head GGUF"),
        file("draft-model", "Model", "External speculative draft model GGUF"),
        repeatable(text("lora", "Model", "LoRA adapter as path:scale; separate multiples with ';'")),
        any_file("chat-template", "Model", "Jinja chat template file to build the prompt with"),
        text("prompt-cache", "Model", "Persistent prompt-cache file or directory (a directory path must end with '/')"),
        any_file("preset", "Model", "Read flags from FILE (name = value lines); flags given in the GUI win"),
        // --- Hardware ---
        flag("gpu", "Hardware", "Run on the GPU (experts that do not fit in VRAM run on the CPU)"),
        flag("fast-cpu", "Hardware", "Accelerate CPU generation using Q8_K activations (can change logits)"),
        flag("arena", "Hardware", "Load model weights into anonymous RAM when they fit with 6 GiB to spare"),
        flag("pin", "Hardware", "Pin CPU expert workers to physical cores (Linux)"),
        flag("prefill-cpu", "Hardware", "Compute some experts missing from VRAM on the CPU during prefill"),
        flag("no-fused", "Hardware", "Use the two-pass CPU expert path for decode and prefill"),
        enum_("backend", "Hardware", "GPU backend (default: cuda if it loads, else vulkan)", &["cuda", "vulkan", "hip"]),
        text("device", "Hardware", "GPU index, or several comma-separated (e.g. 0,1) to split layers"),
        text("split", "Hardware", "Per-device layer share of a split (e.g. 30,70)"),
        number("threads", "Hardware", "CPU threads for expert work (default: calibrated)"),
        text("rpc", "Hardware", "Run first layers on RPC workers at HOST:PORT"),
        text("cpu-frac", "Hardware", "Fixed CPU share of missing prefill experts, between 0 and 1"),
        number("host-share", "Hardware", "Let CUDA compute one expert from pinned host RAM past this many misses (needs --arena)"),
        // --- Context & cache ---
        number("ctx", "Context & cache", "GPU context length (KV cache size) in tokens"),
        text("chunk", "Context & cache", "Prefill chunk in tokens; 0 = token by token; 'dynamic' = prompt's own buffer"),
        enum_("kv", "Context & cache", "KV cache format", KV_OPTIONS),
        enum_("k", "Context & cache", "K cache type (overrides the K half of --kv)", KV_OPTIONS),
        enum_("v", "Context & cache", "V cache type (overrides the V half of --kv)", KV_OPTIONS),
        text("vram-margin", "Context & cache", "VRAM left free per device in MB (default: 512 for expert slots)"),
        number("ram-margin", "Context & cache", "Host RAM left free for the OS, in MB"),
        number("max-ram", "Context & cache", "Absolute host RAM cap in MB; 0 uses the margin"),
        number("cache-ram", "Context & cache", "Host MB for conversation states a request replaced (GPU)"),
        number("short", "Context & cache", "Prompts shorter than this skip the batched prefill"),
        any_file("lookup-cache-static", "Context & cache", "Static n-gram lookup cache file"),
        any_file("lookup-cache-dynamic", "Context & cache", "Dynamic n-gram lookup cache file"),
        // --- Sampling ---
        number("temp", "Sampling", "Sampling temperature; 0 is greedy"),
        number("think-temp", "Sampling", "Temperature while the model is inside thinking"),
        number("answer-temp", "Sampling", "Temperature after thinking"),
        number("top-k", "Sampling", "Sample only from the K most likely tokens (0 = all)"),
        number("top-p", "Sampling", "Top-p"),
        number("min-p", "Sampling", "Min-p (0 = off)"),
        number("presence-penalty", "Sampling", "Presence penalty (needs temp > 0)"),
        number("frequency-penalty", "Sampling", "Frequency penalty (needs temp > 0)"),
        number("repeat-penalty", "Sampling", "Repeat penalty (1 = off)"),
        number("penalty-last-n", "Sampling", "Reply tail the penalties look at (0 = off, -1 = whole reply)"),
        number("dry-multiplier", "Sampling", "DRY multiplier (0 = off; 0.8 usual)"),
        number("dry-base", "Sampling", "DRY base"),
        number("dry-allowed-length", "Sampling", "Repeats up to this many tokens long are free"),
        text("seed", "Sampling", "Random seed (default: from the clock)"),
        // --- Speculative ---
        text("mtp", "Speculative", "MTP drafts per step; empty = engine default (calibrated). NOTE: a bare --mtp cannot be expressed yet"),
        text("spec-type", "Speculative", "Spec drafter types, comma-separated: none, suffix, ngram-simple, ngram-map-k, ngram-map-k4v, ngram-mod, ngram-cache"),
        number("spec-draft-n-max", "Speculative", "Max speculative draft tokens verified per step (1..=16)"),
        number("spec-ngram-size-n", "Speculative", "N-gram lookup key length in tokens"),
        number("spec-ngram-size-m", "Speculative", "N-gram draft window length in tokens"),
        number("spec-ngram-min-hits", "Speculative", "Minimum hit count before drafting"),
        // --- Thinking ---
        enum_("think", "Thinking", "Let the model think before answering", &["true", "false"]),
        enum_("preserve-thinking", "Thinking", "Keep think blocks of earlier replies in the prompt", &["true", "false"]),
        flag("jinja", "Thinking", "Build the prompt with the model's own Jinja chat template"),
        number("thinking-budget", "Thinking", "Cap tokens inside thinking (0 = unlimited)"),
    ];
    v
}

fn serve_specs() -> Vec<ArgSpec> {
    let mut v = common_specs();
    v.push(flag("force-sampling", "Sampling", "serve: ignore the sampling fields of requests"));
    v.push(enum_("reasoning-effort", "Thinking", "serve: default reasoning effort of requests that name none",
        &["none", "off", "minimal", "low", "medium", "high", "xhigh", "max"]));
    v.extend([
        // --- Serving ---
        dir("models-dir", "Serving", "Folder of .gguf models the chat page offers"),
        any_file("router", "Serving", "Serve the models of FILE, one loaded at a time"),
        text("default-model", "Serving", "With --router: section NAME loaded at startup"),
        text("addr", "Serving", "Listen address (default: 127.0.0.1:8080)"),
        flag("open", "Serving", "Open the chat page in the browser at startup"),
        text("api-key", "Serving", "Require Authorization: Bearer <key> on every request"),
        any_file("api-keys", "Serving", "File of customer keys, one 'name key' pair a line"),
        any_file("mcp", "Serving", "MCP servers JSON file the chat page may call"),
        any_file("usage-log", "Serving", "Append one JSON line per chat request to this file"),
        number("max-waiting", "Serving", "Max open connections (more get 503)"),
        number("max-per-key", "Serving", "Max concurrent requests one customer key may have"),
        text("allowed-hosts", "Serving", "Extra Host header names accepted, comma-separated"),
        text("cors-origin", "Serving", "CORS origins, comma-separated, or '*'"),
        flag("no-webui", "Serving", "No chat page at / (only the API is served)"),
        number("max-tokens", "Serving", "Most reply tokens a request may ask for"),
        number("max-body", "Serving", "Largest HTTP request body in MiB"),
        number("parallel", "Serving", "Requests answered at once (GPU)"),
        number("auto-unload", "Serving", "Free the model after this many seconds without a request"),
        text("alias", "Serving", "Model name in /v1/models and in the replies"),
        dir("slot-save-path", "Serving", "Folder for slot save/restore endpoints"),
        flag("pretty", "Serving", "Inline progress panel instead of speed logs (needs a real terminal)"),
        text("status-interval", "Serving", "Status refresh interval (100ms..=5s)"),
        flag("graph", "Serving", "Braille graphs of prefill/decode speed (requires --pretty)"),
    ]);
    v
}

/// All options for a subcommand, in display order.
pub fn specs_for(command: &str) -> Vec<ArgSpec> {
    match command {
        "serve" => serve_specs(),
        // "chat" and anything else falls back to the common surface.
        _ => common_specs(),
    }
}

/// Build the exact argv for a launch: `[<command>, --flag..., --opt value...]`.
pub fn build_argv(command: &str, values: &BTreeMap<String, ArgValue>) -> Vec<String> {
    let mut argv = vec![command.to_string()];
    for spec in specs_for(command) {
        match values.get(spec.long) {
            None | Some(ArgValue::Off) => {}
            Some(ArgValue::On) => argv.push(format!("--{}", spec.long)),
            Some(ArgValue::Val(s)) => {
                let s = s.trim();
                if s.is_empty() {
                    continue;
                }
                if spec.repeatable {
                    for part in s.split(';') {
                        let part = part.trim();
                        if !part.is_empty() {
                            argv.push(format!("--{}", spec.long));
                            argv.push(part.to_string());
                        }
                    }
                } else {
                    argv.push(format!("--{}", spec.long));
                    argv.push(s.to_string());
                }
            }
        }
    }
    argv
}

/// Read the serve listen address (for /metrics polling); default 127.0.0.1:8080.
pub fn serve_addr(values: &BTreeMap<String, ArgValue>) -> String {
    match values.get("addr") {
        Some(ArgValue::Val(s)) if !s.trim().is_empty() => s.trim().to_string(),
        _ => "127.0.0.1:8080".to_string(),
    }
}

// --- preset files (the engine's own `--preset` format) ---------------------

/// Write the current form as a `name = value` preset file the engine can also read.
pub fn write_preset(path: &std::path::Path, values: &BTreeMap<String, ArgValue>) -> Result<()> {
    let mut out = String::from("# RuststrataUI preset (rustingstrata --preset format)\n");
    for (name, value) in values {
        match value {
            ArgValue::Off => {}
            ArgValue::On => out.push_str(&format!("{name} = true\n")),
            ArgValue::Val(s) if !s.trim().is_empty() => {
                out.push_str(&format!("{name} = {}\n", s.trim()))
            }
            ArgValue::Val(_) => {}
        }
    }
    std::fs::write(path, out).with_context(|| format!("writing preset {}", path.display()))
}

/// Load a preset file into the form (replaces existing values for listed flags).
pub fn read_preset(path: &std::path::Path) -> Result<BTreeMap<String, ArgValue>> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("reading preset {}", path.display()))?;
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else { continue };
        let name = name.trim().trim_start_matches('-').to_string();
        let value = value.trim().to_string();
        out.insert(
            name,
            if value.eq_ignore_ascii_case("true") {
                ArgValue::On
            } else {
                ArgValue::Val(value)
            },
        );
    }
    Ok(out)
}
