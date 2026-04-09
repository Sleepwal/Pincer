use image::RgbaImage;
use std::sync::Arc;

pub struct ScreenCapture;

impl ScreenCapture {
    fn get_monitor_coords(monitor: &xcap::Monitor) -> Result<(i32, i32, u32, u32), String> {
        let x = monitor.x().map_err(|e| format!("Failed to get monitor x: {e}"))?;
        let y = monitor.y().map_err(|e| format!("Failed to get monitor y: {e}"))?;
        let w = monitor.width().map_err(|e| format!("Failed to get monitor width: {e}"))?;
        let h = monitor.height().map_err(|e| format!("Failed to get monitor height: {e}"))?;
        Ok((x, y, w, h))
    }

    pub fn capture_primary() -> Result<Arc<RgbaImage>, String> {
        let monitor = xcap::Monitor::from_point(0, 0)
            .map_err(|e| format!("Failed to get primary monitor: {e}"))?;
        Self::capture_monitor(&monitor)
    }

    pub fn capture_all() -> Result<Vec<(Arc<RgbaImage>, (i32, i32), (u32, u32))>, String> {
        let monitors = xcap::Monitor::all()
            .map_err(|e| format!("Failed to enumerate monitors: {e}"))?;

        let mut results = Vec::new();
        for monitor in monitors {
            let (x, y, w, h) = Self::get_monitor_coords(&monitor)?;

            let img = Self::capture_monitor(&monitor)?;
            results.push((img, (x, y), (w, h)));
        }
        Ok(results)
    }

    pub fn capture_region(
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> Result<Arc<RgbaImage>, String> {
        let monitor = xcap::Monitor::from_point(x, y)
            .map_err(|e| format!("Failed to get monitor at ({x},{y}): {e}"))?;

        let full_image = Self::capture_monitor(&monitor)?;
        let (mon_x, mon_y, _, _) = Self::get_monitor_coords(&monitor)?;

        let local_x = (x - mon_x).max(0) as u32;
        let local_y = (y - mon_y).max(0) as u32;

        let crop_w = width.min(full_image.width().saturating_sub(local_x));
        let crop_h = height.min(full_image.height().saturating_sub(local_y));

        if crop_w == 0 || crop_h == 0 {
            return Err("Region has zero size after clamping".to_string());
        }

        let cropped = image::DynamicImage::ImageRgba8((*full_image).clone())
            .crop_imm(local_x, local_y, crop_w, crop_h)
            .to_rgba8();
        Ok(Arc::new(cropped))
    }

    fn capture_monitor(monitor: &xcap::Monitor) -> Result<Arc<RgbaImage>, String> {
        let image = monitor
            .capture_image()
            .map_err(|e| format!("Failed to capture monitor: {e}"))?;
        Ok(Arc::new(image))
    }
}
