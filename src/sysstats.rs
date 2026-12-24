//! Background sampler for CPU / system RAM / GPU VRAM via the `sysinfo` crate.
//!
//! GPU memory availability depends on the platform's hardware-monitor support;
//! samples simply carry `None` when a GPU reports nothing.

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

/// Spawn the sampler thread; returns a receiver delivering one sample per second.
pub fn spawn_sampler() -> Receiver<SysSample> {
    let (tx, rx) = unbounded();
    std::thread::spawn(move || {
        let Ok(mut sys) = System::new_all() else {
            return;
        };
        // GPU enumeration can fail on some systems; keep sampling CPU/RAM anyway.
        let mut gpus = Gpus::new().ok();
        let mut tick: u32 = 0;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            // GPU enumeration is more expensive; refresh it every ~5 s.
            if tick % 5 == 0 {
                if let Some(g) = gpus.as_mut() {
                    g.refresh(true);
                }
            }
            tick = tick.wrapping_add(1);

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
