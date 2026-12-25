//! Background sampler for CPU / system RAM / GPU VRAM.
//!
//! CPU / RAM come from the `sysinfo` crate. GPU memory and utilization prefer
//! `nvidia-smi` (NVML) when that tool is present: on some Windows systems the
//! sysinfo / DXGI `QueryVideoMemoryInfo` read stays pinned at its first sample
//! (field observation, 2026-12-24: the VRAM card read 0.2 GiB idle / running /
//! generating while Task Manager and nvidia-smi tracked the engine's real
//! allocations), whereas NVML follows them live. When nvidia-smi is absent or
//! fails (non-NVIDIA machines), the sampler falls back to sysinfo `Gpus`;
//! samples simply carry `None` when a device reports nothing.

use std::process::Command;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, unbounded};
use sysinfo::{Gpus, System};

#[derive(Clone, Debug)]
pub struct GpuSample {
    pub name: String,
    pub used_mib: Option<u64>,
    pub total_mib: Option<u64>,
    /// GPU core utilization; reserved for a future dashboard card.
    #[allow(dead_code)]
    pub usage_pct: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct SysSample {
    /// Sample timestamp; reserved for future history views.
    #[allow(dead_code)]
    pub at: Instant,
    pub cpu_pct: f32,
    pub ram_used_mib: u64,
    pub ram_total_mib: u64,
    pub gpus: Vec<GpuSample>,
}

/// `nvidia-smi` query: name, utilization percent, used / total MiB, no units.
const SMI_QUERY: &str = "--query-gpu=name,utilization.gpu,memory.used,memory.total";
const SMI_FORMAT: &str = "--format=csv,noheader,nounits";

/// One `nvidia-smi` row per GPU. Returns `None` when the tool is missing,
/// fails, or yields no parsable rows (non-NVIDIA machine, driver issue).
fn nvidia_smi_samples() -> Option<Vec<GpuSample>> {
    let mut cmd = Command::new("nvidia-smi");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // A GUI app must not flash a console window for its child processes.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.arg(SMI_QUERY).arg(SMI_FORMAT).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    let mut samples = Vec::new();
    for line in text.lines() {
        // "NVIDIA GeForce RTX 3060, 37, 247, 12288"
        let f: Vec<&str> = line.split(',').map(str::trim).collect();
        if f.len() < 4 {
            continue;
        }
        samples.push(GpuSample {
            name: f[0].to_string(),
            // Slots follow SMI_QUERY's column order (util, used, total).
            // 0.5.7: an earlier pass rotated these — utilization into
            // used_mib, memory.used into total_mib, memory.total into
            // usage_pct — which showed the card's total MiB as the GPU
            // percent and the engine's live allocation as the VRAM total.
            usage_pct: f[1].parse().ok(),
            used_mib: f[2].parse().ok(),
            total_mib: f[3].parse().ok(),
        });
    }
    (!samples.is_empty()).then_some(samples)
}

/// Spawn the sampler thread; returns a receiver delivering one sample per second.
pub fn spawn_sampler() -> Receiver<SysSample> {
    let (tx, rx) = unbounded();
    std::thread::spawn(move || {
        let Ok(mut sys) = System::new_all() else {
            return;
        };
        // GPU enumeration can fail on some systems; keep sampling CPU/RAM anyway.
        let mut gpus = Gpus::new().ok();
        // Last NVML read, refreshed on the same ~5 s cadence as the sysinfo GPU
        // refresh; `None` means "fall back to the sysinfo path".
        let mut nvml: Option<Vec<GpuSample>> = None;
        let mut tick: u32 = 0;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            // GPU reads are more expensive; refresh them every ~5 s.
            if tick % 5 == 0 {
                match nvidia_smi_samples() {
                    Some(v) => nvml = Some(v),
                    None => {
                        nvml = None;
                        if let Some(g) = gpus.as_mut() {
                            g.refresh(true);
                        }
                    }
                }
            }
            tick = tick.wrapping_add(1);

            let gpu_samples = match nvml {
                Some(ref v) => v.clone(),
                None => {
                    let mut gpu_samples = Vec::new();
                    if let Some(g) = gpus.as_mut() {
                        for gpu in g.iter() {
                            gpu_samples.push(GpuSample {
                                name: gpu.model().unwrap_or("GPU").to_string(),
                                // sysinfo reports GPU memory in **bytes** (its own
                                // example prints `used / 1_000` as KB), so bytes -> MiB
                                // needs two shifts; treating the raw value as KiB
                                // inflated every VRAM figure by 1024x (0.5.5 fix).
                                used_mib: gpu.used_memory().map(|b| b / 1024 / 1024),
                                total_mib: gpu.total_memory().map(|b| b / 1024 / 1024),
                                usage_pct: gpu.usage(),
                            });
                        }
                    }
                    gpu_samples
                }
            };

            let sample = SysSample {
                at: Instant::now(),
                cpu_pct: sys.global_cpu_usage() as f32,
                ram_used_mib: sys.used_memory() / 1024 / 1024,
                ram_total_mib: sys.total_memory() / 1024 / 1024,
                gpus: gpu_samples,
            };
            if tx.send(sample).is_err() {
                break;
            }
        }
    });
    rx
}
