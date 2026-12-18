//! Telemetry: strip ANSI from engine output, scrape speed/memory hints from
//! its log lines (rustingstrata 1.8.5 formats), and poll the `serve` HTTP
//! endpoints for structured metrics.

use std::{collections::VecDeque, time::Instant};

use regex::Regex;

/// Remove ANSI escape sequences and carriage returns from a line.
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.peek() {
                // CSI sequence: ESC [ ... final byte in @..~
                Some('[') => {
                    chars.next();
                    for c2 in chars.by_ref() {
                        if ('@'..='~').contains(&c2) {
                            break;
                        }
                    }
                }
                // charset designator: ESC ( X
                Some('(') | Some(')') => {
                    chars.next();
                    let _ = chars.next();
                }
                _ => {}
            },
            '\r' => {} // progress redraws: keep the last segment only
            c if (c as u32) < 0x20 && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct SpeedSample {
    /// Sample timestamp; reserved for future time-window views.
    #[allow(dead_code)]
    pub at: Instant,
    pub decode: Option<f32>,
    pub prefill: Option<f32>,
}

pub struct SpeedTracker {
    samples: VecDeque<SpeedSample>,
    pub vram_free_mib: Option<u64>,
    pub ram_reserved_mib: Option<u64>,
    pub unparsed_suspicious: usize,
}

impl Default for SpeedTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl SpeedTracker {
    pub fn new() -> Self {
        Self {
            samples: VecDeque::with_capacity(600),
            vram_free_mib: None,
            ram_reserved_mib: None,
            unparsed_suspicious: 0,
        }
    }

    /// Feed one (already ANSI-stripped) log line.
    pub fn feed_line(&mut self, text: &str) {
        let decode = re_decode().captures(text).and_then(|c| c[1].parse::<f32>().ok());
        let prefill =
            re_prefill().captures(text).and_then(|c| c[1].parse::<f32>().ok());
        let combined = re_combined().captures(text).and_then(|c| c[1].parse::<f32>().ok());

        if let Some(vram) = re_vram_free().captures(text) {
            if let Ok(mib) = vram[1].parse() {
                self.vram_free_mib = Some(mib);
            }
        }
        if let Some(ram) = re_ram_reserved().captures(text) {
            if let Ok(mib) = ram[1].parse() {
                self.ram_reserved_mib = Some(mib);
            }
        }

        let decode = decode.or(combined);
        if decode.is_some() || prefill.is_some() {
            if self.samples.len() == self.samples.capacity() {
                self.samples.pop_front();
            }
            self.samples.push_back(SpeedSample {
                at: Instant::now(),
                decode,
                prefill,
            });
        } else if text.contains("tok/s") {
            // A tok/s line we could not parse: the log format may have changed.
            self.unparsed_suspicious += 1;
        }
    }

    pub fn latest(&self) -> Option<&SpeedSample> {
        self.samples.back()
    }

    pub fn history(&self, n: usize) -> impl Iterator<Item = &SpeedSample> {
        let skip = self.samples.len().saturating_sub(n);
        self.samples.iter().skip(skip)
    }

    pub fn reset(&mut self) {
        self.samples.clear();
        self.vram_free_mib = None;
        self.ram_reserved_mib = None;
        self.unparsed_suspicious = 0;
    }
}

// --- log formats observed in rustingstrata 1.8.5 ---------------------------
//   " prefill {p:.0} tok/s "        " decode {d:.1} tok/s"
//   "{x} tok/s | tg " / "{x} tok/s | gen "
//   "{n} MB of VRAM free"           "{n} MB of RAM reserved"

fn re_decode() -> &'static Regex {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)decode\s+([0-9]+(?:\.[0-9]+)?)\s*tok/s").expect("valid regex")
    })
}
fn re_prefill() -> &'static Regex {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)prefill\s+([0-9]+(?:\.[0-9]+)?)\s*tok/s").expect("valid regex")
    })
}
fn re_combined() -> &'static Regex {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"([0-9]+(?:\.[0-9]+)?)\s*tok/s\s*\|\s*(?:tg|gen)\b").expect("valid regex")
    })
}
fn re_vram_free() -> &'static Regex {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"([0-9]+)\s*MB of VRAM free").expect("valid regex")
    })
}
fn re_ram_reserved() -> &'static Regex {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"([0-9]+)\s*MB of RAM reserved").expect("valid regex")
    })
}

// --- serve HTTP endpoints ---------------------------------------------------

/// Poll `GET /metrics` and `GET /v1/vram` on a running `serve` instance.
/// The response schemas are not documented, so bodies are returned raw.
pub fn fetch_serve_metrics(addr: &str) -> (Option<String>, Option<String>) {
    let get = |path: &str| {
        ureq::get(&format!("http://{addr}{path}"))
            .call()
            .ok()
            .and_then(|mut r| r.body_mut().read_to_string().ok())
    };
    (get("/metrics"), get("/v1/vram"))
}
