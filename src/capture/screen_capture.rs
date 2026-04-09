use image::RgbaImage;
use std::sync::Arc;

pub struct ScreenCapture;

impl ScreenCapture {
    fn get_monitor_coords(monitor: &xcap::Monitor) -> Result<(i32, i32, u32, u32), String> {
        let x = monitor.x().map_err(|e| format!("获取显示器坐标失败: {e}"))?;
        let y = monitor.y().map_err(|e| format!("获取显示器坐标失败: {e}"))?;
        let w = monitor.width().map_err(|e| format!("获取显示器尺寸失败: {e}"))?;
        let h = monitor.height().map_err(|e| format!("获取显示器尺寸失败: {e}"))?;
        Ok((x, y, w, h))
    }

    pub fn capture_primary() -> Result<Arc<RgbaImage>, String> {
        let monitor = xcap::Monitor::from_point(0, 0)
            .map_err(|e| format!("获取主显示器失败: {e}"))?;
        Self::capture_monitor(&monitor)
    }

    pub fn capture_all() -> Result<Vec<(Arc<RgbaImage>, (i32, i32), (u32, u32))>, String> {
        let monitors = xcap::Monitor::all()
            .map_err(|e| format!("枚举显示器失败: {e}"))?;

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
            .map_err(|e| format!("获取坐标({x},{y})处显示器失败: {e}"))?;

        let full_image = Self::capture_monitor(&monitor)?;
        let (mon_x, mon_y, _, _) = Self::get_monitor_coords(&monitor)?;

        let local_x = (x - mon_x).max(0) as u32;
        let local_y = (y - mon_y).max(0) as u32;

        let crop_w = width.min(full_image.width().saturating_sub(local_x));
        let crop_h = height.min(full_image.height().saturating_sub(local_y));

        if crop_w == 0 || crop_h == 0 {
            return Err("裁剪区域大小为零".to_string());
        }

        let cropped = image::DynamicImage::ImageRgba8((*full_image).clone())
            .crop_imm(local_x, local_y, crop_w, crop_h)
            .to_rgba8();
        Ok(Arc::new(cropped))
    }

    fn capture_monitor(monitor: &xcap::Monitor) -> Result<Arc<RgbaImage>, String> {
        let image = monitor
            .capture_image()
            .map_err(|e| format!("截取显示器失败: {e}"))?;
        Ok(Arc::new(image))
    }
}
