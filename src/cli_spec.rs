//! Declarative specification of the `rust.exe` argument surface for the
//! subcommand the GUI drives (`serve` — the serve/chat selector was removed
//! and `serve` is the only command), transcribed from `rust.exe <cmd> --help`
//! of rustingstrata 1.9.8.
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
    /// How many argv tokens the option takes after `--long` (2 for
    /// `--control-vector-layer-range <FIRST> <LAST>`, 1 for everything else).
    pub arity: usize,
}

pub const SECTIONS: &[&str] = &[
    "Model",
    "Control vectors",
    "Hardware",
    "Context & cache",
    "Sampling",
    "Speculative",
    "Thinking",
    "Serving",
];

// --- compact constructors -------------------------------------------------

fn flag(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Flag, section, help, repeatable: false, arity: 1 }
}
fn text(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Text, section, help, repeatable: false, arity: 1 }
}
fn number(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Number, section, help, repeatable: false, arity: 1 }
}
fn enum_(long: &'static str, section: &'static str, help: &'static str, options: &[&str]) -> ArgSpec {
    ArgSpec {
        long,
        kind: Kind::Enum(options.iter().map(|s| s.to_string()).collect()),
        section,
        help,
        repeatable: false,
        arity: 1,
    }
}
fn file(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::File { gguf: true }, section, help, repeatable: false, arity: 1 }
}
fn any_file(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::File { gguf: false }, section, help, repeatable: false, arity: 1 }
}
fn dir(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Dir, section, help, repeatable: false, arity: 1 }
}
fn pair(long: &'static str, section: &'static str, help: &'static str) -> ArgSpec {
    ArgSpec { long, kind: Kind::Text, section, help, repeatable: false, arity: 2 }
}
fn repeatable(mut s: ArgSpec) -> ArgSpec {
    s.repeatable = true;
    s
}

const KV_OPTIONS: &[&str] = &["f16", "f32", "q8", "q5", "q4", "q2", "turbo4", "turbo3", "turbo2"];

/// Options shared by `chat` and `serve` (identical in the CLI's help output).
fn common_specs() -> Vec<ArgSpec> {
    let v = vec![
        // --- Model ---
        file("model", "Model", "GGUF model file"),
        file("ple", "Model", "Qwen3.8 Flash-Next: GGUF holding the n-gram table (PLE), or a split-model shard in another folder"),
        enum_("ple-rows", "Model", "Where the n-gram table rows are read from", &["auto", "ram", "disk"]),
        file("mmproj", "Model", "Multimodal projector GGUF; 'none' loads no projector"),
        file("mtp-model", "Model", "Standalone MTP draft head GGUF"),
        file("draft-model", "Model", "External speculative draft model GGUF"),
        repeatable(text("lora", "Model", "LoRA adapter as path:scale; separate multiples with ';'")),
        any_file("chat-template", "Model", "Jinja chat template file to build the prompt with"),
        text("prompt-cache", "Model", "Persistent disk cache file or directory for KV and recurrent prefix states (a directory path must end with '/')"),
        any_file("preset", "Model", "Read flags from FILE (name = value lines); flags given in the GUI win"),
        // --- Control vectors ---
        repeatable(file("control-vector", "Control vectors", "GGUF control vector(s) applied on the residual stream (scale 1.0); separate multiples with ';'")),
        repeatable(text("control-vector-scaled", "Control vectors", "Scaled GGUF control vector(s) as FILE:SCALE; repeatable or comma-separated")),
        pair("control-vector-layer-range", "Control vectors", "Inclusive layer range FIRST LAST for --control-vector* (default: 1 .. last layer)"),
        enum_("cvec-mode", "Control vectors", "How --control-vector* modifies the residual stream", &["add", "project"]),
        text("cvec-dir", "Control vectors", "Direction source per layer for --control-vector*: per-layer or single:<layer>"),
        flag("cvec-off", "Control vectors", "Load --control-vector* in the OFF state at startup"),
        // --- Hardware ---
        flag("gpu", "Hardware", "Run on the GPU (experts that do not fit in VRAM run on the CPU)"),
        flag("fast-cpu", "Hardware", "Accelerate CPU generation using Q8_K activations (can change logits)"),
        flag("arena", "Hardware", "Load model weights into anonymous RAM when they fit with 6 GiB to spare. Pin for CUDA transfers when possible. On a discrete Vulkan card, experts fit in VRAM then move to RAM the GPU copies from directly; NemoChonk on Vulkan/HIP and main-engine MoE on HIP keep as many experts as fit in RAM"),
        flag("pin", "Hardware", "Pin CPU expert workers to physical cores and reserve the first core for the GPU driver (Linux)"),
        flag("prefill-cpu", "Hardware", "Compute some experts missing from VRAM on the CPU during prefill"),
        flag("no-fused", "Hardware", "Use the two-pass CPU expert path for decode and prefill"),
        enum_("backend", "Hardware", "GPU backend (default: Metal on macOS, otherwise CUDA then Vulkan)", &["cuda", "vulkan", "hip", "metal"]),
        text("device", "Hardware", "GPU index, or several comma-separated (e.g. 0,1) to split layers in proportion to free VRAM (default: 0)"),
        text("split", "Hardware", "Per-device layer share of a split (e.g. 30,70); default: in proportion to free VRAM"),
        number("threads", "Hardware", "CPU threads for expert work (default: calibrated, else physical cores with GPU/fast-cpu, else all logical cores)"),
        flag("llama-numerics", "Hardware", "Match llama.cpp's CPU numerics on the GPU for parity runs (attention gets much slower)"),
        flag("verbose", "Hardware", "Enable verbose developer output"),
        flag("fixed-experts", "Hardware", "Place experts in layer order and never move them, ignoring and keeping the routing profile"),
        number("tail-skip", "Hardware", "Skip outside-VRAM experts ranked at R or lower among a token's picks; 0 is off, not with --parallel"),
        text("rpc", "Hardware", "Run first layers on RustingStrata workers at HOST:PORT"),
        text("cpu-frac", "Hardware", "Fixed CPU share of missing prefill experts, between 0 and 1 (default: adaptive)"),
        number("host-share", "Hardware", "Let CUDA compute one expert from pinned host RAM past this many misses (default 0 = off; needs --arena)"),
        flag("watchdog", "Hardware", "Arm the RAM watchdog and working-set governor (opt-in SSD-wear protection; hard-exits before pagefile spill can wear the SSD; default off)"),
        number("resident-layers", "Hardware", "Dense layer streaming (GPU): keep the first N layers resident in VRAM and stream the rest from host RAM"),
        enum_("weight-stream", "Hardware", "Dense weight streaming mode, used with --resident-layers N", &["sync", "async"]),
        // --- Context & cache ---
        number("ctx", "Context & cache", "GPU context length (KV cache size) in tokens (default: 4096)"),
        text("chunk", "Context & cache", "Prefill chunk in tokens; 0 = token by token; 'dynamic' = prompt's own buffer (default: calibrated, else 4096)"),
        text("kv", "Context & cache", "KV cache format: f32 (CPU default), f16 (GPU default), or GPU quantized q8, q5, q4, q2, turbo*, or a K-V pair like f16-q8"),
        enum_("k", "Context & cache", "K cache type (overrides the K half of --kv)", KV_OPTIONS),
        enum_("v", "Context & cache", "V cache type (overrides the V half of --kv)", KV_OPTIONS),
        text("kv-host", "Context & cache", "KV cache in host RAM: 'all' for every attention layer, or N for layers from block N on"),
        flag("kv-stream", "Context & cache", "Page and stream the KV cache between host RAM and VRAM (a context far larger than VRAM runs without OOM; also on with a nonzero --kv-resident-mib)"),
        number("kv-resident-mib", "Context & cache", "VRAM MiB the paged KV pool keeps resident for prefill (0 = auto-size; used with --kv-stream)"),
        number("kv-resident-mib-decode", "Context & cache", "VRAM MiB the paged KV pool keeps resident for decode (0 = auto-size; used with --kv-stream)"),
        flag("kv-stream-mtp", "Context & cache", "Page the MTP draft head's KV into the paged pool too (used with --kv-stream; also turns it on)"),
        text("vram-margin", "Context & cache", "VRAM left free per device in MB (default: 512 for expert slots); '512,256' per device or '0:512,1:256' per index"),
        number("ram-margin", "Context & cache", "Host RAM left free for the OS, in MB (default: 512)"),
        number("max-ram", "Context & cache", "Absolute host RAM cap in MB; overrides --ram-margin, 0 uses the margin"),
        number("cache-ram", "Context & cache", "Host MB for conversation states a request replaced (GPU; default: 4096, 0 keeps none)"),
        number("ctx-checkpoints", "Context & cache", "Context checkpoints per slot (GPU, models with recurrent layers); a request that keeps only an earlier part of a conversation resumes from there (default: 8, 0 keeps none)"),
        number("checkpoint-min-step", "Context & cache", "Minimum spacing between context checkpoints, in tokens (default: 4096)"),
        number("short", "Context & cache", "Prompts shorter than this skip the batched prefill (default: calibrated, else 32)"),
        any_file("lookup-cache-static", "Context & cache", "Static n-gram lookup cache file"),
        any_file("lookup-cache-dynamic", "Context & cache", "Dynamic n-gram lookup cache file"),
        // --- Sampling ---
        number("temp", "Sampling", "Sampling temperature; 0 is greedy (default: the GGUF's general.sampling.temp, else 0)"),
        number("think-temp", "Sampling", "Temperature while the model is inside thinking (unset: --temp)"),
        number("answer-temp", "Sampling", "Temperature after thinking (unset: --temp)"),
        number("top-k", "Sampling", "Sample only from the K most likely tokens (0 = all; default from GGUF, else 0)"),
        number("top-p", "Sampling", "Top-p (default from GGUF, else 1)"),
        number("min-p", "Sampling", "Drop tokens below this times the best one's probability (0 = off; default from GGUF)"),
        number("presence-penalty", "Sampling", "Default presence penalty; needs temp > 0"),
        number("frequency-penalty", "Sampling", "Default frequency penalty; needs temp > 0"),
        number("repeat-penalty", "Sampling", "Repeat penalty (1 = off); needs temp > 0"),
        number("penalty-last-n", "Sampling", "Reply tail the penalties look at (0 = off, -1 = whole reply; default from GGUF, else 64)"),
        number("dry-multiplier", "Sampling", "DRY multiplier (0 = off; 0.8 usual); needs temp > 0"),
        number("dry-base", "Sampling", "DRY base (default 1.75)"),
        number("dry-allowed-length", "Sampling", "Repeats up to this many tokens long are free (default 2)"),
        text("seed", "Sampling", "Random seed for sampling (default: from the clock)"),
        // --- Speculative ---
        text("mtp", "Speculative", "MTP drafts per step; empty = engine default (calibrated, else 0). NOTE: a bare --mtp cannot be expressed yet"),
        text("spec-type", "Speculative", "Spec drafter types, comma-separated: none, suffix, ngram-simple, ngram-map-k, ngram-map-k4v, ngram-mod, ngram-cache (combines with --mtp in a hybrid cascade)"),
        number("spec-draft-n-max", "Speculative", "Max speculative draft tokens verified per step (1..=16; default 16)"),
        number("spec-ngram-size-n", "Speculative", "N-gram lookup key length in tokens (default 12)"),
        number("spec-ngram-size-m", "Speculative", "N-gram draft window length in tokens (default 48)"),
        number("spec-ngram-min-hits", "Speculative", "Minimum hit count before drafting (default 1)"),
        // --- Thinking ---
        enum_("think", "Thinking", "Think before answering (default true); use false to disable", &["true", "false"]),
        enum_("preserve-thinking", "Thinking", "Keep think blocks of earlier replies in the prompt (default true; false follows the template default)", &["true", "false"]),
        flag("jinja", "Thinking", "Build the prompt with the model's own Jinja chat template"),
        number("thinking-budget", "Thinking", "Cap tokens inside thinking, then insert the closing tag (0 = unlimited)"),
    ];
    v
}

fn serve_specs() -> Vec<ArgSpec> {
    let mut v = common_specs();
    v.push(flag("force-sampling", "Sampling", "serve: ignore the sampling fields of requests (temperature, top_k, top_p, min_p, penalties, DRY)"));
    v.push(text(
        "reasoning-effort",
        "Thinking",
        "serve: default reasoning effort of requests that name none: none, off, minimal, low, medium, high, xhigh, max, or a number 0..0.99 (Inkling 2)",
    ));
    v.extend([
        // --- Serving ---
        dir("models-dir", "Serving", "Folder of .gguf models the chat page offers"),
        any_file("router", "Serving", "Serve the models of FILE, one loaded at a time; each [name] section is a local GGUF or Hugging Face owner/repo/file.gguf or owner/repo:QUANT"),
        text("default-model", "Serving", "With --router: section NAME (or model file) the server loads at startup"),
        text("addr", "Serving", "Listen address (default: 127.0.0.1:8080)"),
        flag("open", "Serving", "Open the chat page in the browser at startup (if the address is taken, open it and exit)"),
        text("api-key", "Serving", "Require Authorization: Bearer <key> on every request (default: $STRATA_API_KEY keeps the key out of the process list)"),
        any_file("kv-codec", "Serving", "Experimental Qwen4 shared KV cache codec (.kvb). CUDA or Vulkan, including local layer splits. One slot, text only. Requires --model; not with --router"),
        any_file("api-keys", "Serving", "File of customer keys, one 'name key' pair a line; these keys reach only the chat APIs and model list"),
        any_file("mcp", "Serving", "MCP servers JSON file the chat page may call (default: $STRATA_MCP, else mcp.json beside the default models folder)"),
        any_file("usage-log", "Serving", "Append one JSON line per chat request to this file"),
        number("max-waiting", "Serving", "Max open connections (more get 503 with Retry-After; default: no limit)"),
        number("max-per-key", "Serving", "Max concurrent requests one customer key may have (more get 429 with Retry-After)"),
        text("allowed-hosts", "Serving", "Extra Host header names accepted, comma-separated (default: $STRATA_ALLOWED_HOSTS)"),
        text("cors-origin", "Serving", "CORS origins allowed from web pages, comma-separated, or '*' (default: none, no CORS headers)"),
        flag("no-webui", "Serving", "No chat page at / (only the API is served)"),
        number("max-tokens", "Serving", "Most reply tokens a request may ask for and the default when it asks for none"),
        number("max-body", "Serving", "Largest HTTP request body in MiB (default: 8; saved chats and sandbox files keep at least their own limits)"),
        number("parallel", "Serving", "Requests answered at once (GPU), each with its own --ctx KV slot; MTP drafting is off (default: 1)"),
        number("auto-unload", "Serving", "Free the model after this many seconds without a chat request; the next request loads it again"),
        text("alias", "Serving", "Model name in /v1/models and in replies (default: the file name)"),
        dir("slot-save-path", "Serving", "Folder for POST /slots/{id}?action=save|restore (llama-server's endpoints)"),
        flag("pretty", "Serving", "Inline progress panel and live metrics instead of timestamped speed logs"),
        text("status-interval", "Serving", "Inline status refresh interval (100ms..=5s; default 500ms)"),
        flag("graph", "Serving", "Braille graph of recent prefill and decode speed (requires --pretty)"),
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
                } else if spec.arity > 1 {
                    argv.push(format!("--{}", spec.long));
                    for part in s.split_whitespace() {
                        argv.push(part.to_string());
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
