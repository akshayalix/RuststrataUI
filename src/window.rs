//! Restore the saved window position safely across multi-monitor layouts.
//!
//! The position is saved as the outer (frame/titlebar) top-left in physical
//! pixels. On Windows and Linux those coordinates are unambiguous across
//! monitors with different DPI scale factors, and negative coordinates are
//! normal for monitors left of or above the primary. At startup the saved spot
//! is checked against the monitors currently connected:
//!
//! - If its top-left corner still lies on a connected monitor, the exact saved
//!   position is restored (including negative virtual-desktop coordinates).
//! - If that monitor was disconnected or the layout changed so the saved spot
//!   is off-screen, the window is clamped onto the monitor it overlaps most
//!   (or the primary monitor if it overlaps none), so it can never open
//!   stranded on a detached display.
//!
//! The placement runs from the eframe app creator via the hidden winit window,
//! before eframe shows the first frame. That avoids both an on-screen jump and
//! the point-conversion pitfall of `ViewportBuilder::with_position` on mixed-DPI
//! setups (winit converts points using the creation monitor's scale factor,
//! which may not be the monitor the window was saved on).

#[cfg(target_os = "macos")]
use winit::dpi::LogicalPosition;
#[cfg(not(target_os = "macos"))]
use winit::dpi::PhysicalPosition;
use winit::{
    monitor::MonitorHandle,
    window::Window,
};

use crate::settings::WindowPosition;

#[derive(Clone, Copy)]
struct MonitorRect {
    x: i64,
    y: i64,
    w: i64,
    h: i64,
    scale_factor: f32,
}

impl MonitorRect {
    fn from_handle(monitor: &MonitorHandle) -> Self {
        let pos = monitor.position();
        let size = monitor.size();
        Self {
            x: pos.x as i64,
            y: pos.y as i64,
            w: size.width as i64,
            h: size.height as i64,
            scale_factor: monitor.scale_factor() as f32,
        }
    }

    fn contains(&self, x: i64, y: i64) -> bool {
        x >= self.x
            && x < self.x.saturating_add(self.w)
            && y >= self.y
            && y < self.y.saturating_add(self.h)
    }

    fn overlap_area(&self, x: i64, y: i64, w: i64, h: i64) -> i64 {
        let left = self.x.max(x);
        let top = self.y.max(y);
        let right = self.x.saturating_add(self.w).min(x.saturating_add(w));
        let bottom = self.y.saturating_add(self.h).min(y.saturating_add(h));
        if right > left && bottom > top {
            right.saturating_sub(left).saturating_mul(bottom.saturating_sub(top))
        } else {
            0
        }
    }
}

/// Apply the saved position to the freshly created (still hidden) window.
pub fn restore_saved_position(
    window: &Window,
    saved: Option<WindowPosition>,
    saved_inner_points: Option<[f32; 2]>,
    zoom_factor: f32,
) {
    let Some(saved) = saved else {
        return;
    };
    let saved_scale = if saved.scale_factor.is_finite() && saved.scale_factor > 0.0 {
        saved.scale_factor
    } else {
        1.0
    };

    let monitors: Vec<MonitorRect> = window
        .available_monitors()
        .map(|m| MonitorRect::from_handle(&m))
        .collect();
    if monitors.is_empty() {
        // Headless / no monitor information: trust the saved coordinates.
        apply_position(window, saved.x, saved.y, saved_scale);
        return;
    }

    let x = saved.x as i64;
    let y = saved.y as i64;

    // Normal case: the saved top-left is still on a connected monitor. Restore
    // the exact position, even when the window extends past that monitor's
    // edge (the user may have placed it that way).
    if monitors.iter().any(|m| m.contains(x, y)) {
        apply_position(window, saved.x, saved.y, saved_scale);
        return;
    }

    // The saved monitor is gone or the layout moved it off-screen. Pick the
    // monitor with the largest overlap; fall back to the primary monitor if the
    // old position overlaps none.
    let primary = window
        .primary_monitor()
        .map(|m| MonitorRect::from_handle(&m))
        .or_else(|| monitors.first().copied());
    let Some(mut target) = primary else {
        apply_position(window, saved.x, saved.y, saved_scale);
        return;
    };

    let zoom = if zoom_factor.is_finite() && zoom_factor > 0.0 {
        zoom_factor
    } else {
        1.0
    };
    let mut best_area = 0i64;
    for monitor in &monitors {
        let (w, h) = estimated_outer_size(window, monitor.scale_factor, saved_inner_points, zoom);
        let area = monitor.overlap_area(x, y, w, h);
        if area > best_area {
            best_area = area;
            target = *monitor;
        }
    }

    let (w, h) = estimated_outer_size(window, target.scale_factor, saved_inner_points, zoom);
    let max_x = target.x + (target.w - w).max(0);
    let max_y = target.y + (target.h - h).max(0);
    let clamped_x = x.clamp(target.x, max_x);
    let clamped_y = y.clamp(target.y, max_y);
    apply_position_i64(window, clamped_x, clamped_y, saved_scale);
}

/// Approximate the window's outer (frame included) size on a monitor with
/// `target_scale`, in physical pixels, for overlap and clamping math. The
/// actual frame is measured from the hidden window and scaled for the target
/// DPI; the inner size prefers the saved size in egui points.
fn estimated_outer_size(
    window: &Window,
    target_scale: f32,
    saved_inner_points: Option<[f32; 2]>,
    zoom_factor: f32,
) -> (i64, i64) {
    let outer = window.outer_size();
    let inner = window.inner_size();
    let current_scale = window.scale_factor() as f32;
    let current_scale = if current_scale.is_finite() && current_scale > 0.0 {
        current_scale
    } else {
        1.0
    };
    let target_scale = if target_scale.is_finite() && target_scale > 0.0 {
        target_scale
    } else {
        current_scale
    };
    let ratio = (target_scale / current_scale) as f64;
    let frame_w = outer.width.saturating_sub(inner.width) as f64 * ratio;
    let frame_h = outer.height.saturating_sub(inner.height) as f64 * ratio;
    let target_ppp = (target_scale * zoom_factor) as f64;
    let (inner_w, inner_h) = match saved_inner_points {
        Some([w, h]) if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 => {
            (w as f64 * target_ppp, h as f64 * target_ppp)
        }
        _ => (
            inner.width as f64 * ratio,
            inner.height as f64 * ratio,
        ),
    };
    (
        (inner_w + frame_w).round().max(1.0) as i64,
        (inner_h + frame_h).round().max(1.0) as i64,
    )
}

fn apply_position(window: &Window, x: i32, y: i32, saved_scale: f32) {
    apply_position_i64(window, x as i64, y as i64, saved_scale);
}

fn apply_position_i64(window: &Window, x: i64, y: i64, saved_scale: f32) {
    let x = x.clamp(i32::MIN as i64, i32::MAX as i64) as i32;
    let y = y.clamp(i32::MIN as i64, i32::MAX as i64) as i32;
    #[cfg(target_os = "macos")]
    {
        let scale = saved_scale as f64;
        window.set_outer_position(LogicalPosition::new(x as f64 / scale, y as f64 / scale));
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = saved_scale;
        window.set_outer_position(PhysicalPosition::new(x, y));
    }
}
