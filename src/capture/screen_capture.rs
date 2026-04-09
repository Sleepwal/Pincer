//! 屏幕截图核心实现。
//!
//! 使用 `xcap` 库通过 Windows DXGI Desktop Duplication API 捕获屏幕内容。
//! 所有截图结果以 `Arc<RgbaImage>` 返回，支持跨模块零拷贝共享。

use image::RgbaImage;
use std::sync::Arc;

/// 屏幕截图工具，提供静态方法捕获显示器内容。
///
/// 本结构体无状态，所有方法均为关联函数，通过 `xcap` 库
/// 调用 Windows DXGI API 完成屏幕捕获。
pub struct ScreenCapture;

impl ScreenCapture {
    /// 获取指定显示器的坐标和尺寸信息。
    ///
    /// # 参数
    ///
    /// * `monitor` - xcap 显示器引用
    ///
    /// # 返回值
    ///
    /// 成功返回 `(x, y, width, height)` 元组：
    /// - `x`, `y` - 显示器左上角在虚拟屏幕中的坐标（物理像素）
    /// - `width`, `height` - 显示器分辨率（物理像素）
    ///
    /// # 错误
    ///
    /// 当 xcap 无法获取显示器属性时返回 `Err(String)`。
    fn get_monitor_coords(monitor: &xcap::Monitor) -> Result<(i32, i32, u32, u32), String> {
        let x = monitor.x().map_err(|e| format!("获取显示器坐标失败: {e}"))?;
        let y = monitor.y().map_err(|e| format!("获取显示器坐标失败: {e}"))?;
        let w = monitor.width().map_err(|e| format!("获取显示器尺寸失败: {e}"))?;
        let h = monitor.height().map_err(|e| format!("获取显示器尺寸失败: {e}"))?;
        Ok((x, y, w, h))
    }

    /// 捕获主显示器完整屏幕。
    ///
    /// 通过坐标 (0, 0) 定位主显示器并截取其完整画面。
    ///
    /// # 返回值
    ///
    /// 成功返回主显示器全分辨率 RGBA 图像，包装在 `Arc` 中以便共享。
    ///
    /// # 错误
    ///
    /// - 无法定位主显示器
    /// - DXGI 截图 API 调用失败
    pub fn capture_primary() -> Result<Arc<RgbaImage>, String> {
        let monitor = xcap::Monitor::from_point(0, 0)
            .map_err(|e| format!("获取主显示器失败: {e}"))?;
        Self::capture_monitor(&monitor)
    }

    /// 捕获所有显示器的屏幕内容。
    ///
    /// 枚举系统中所有连接的显示器，逐一截取画面。
    ///
    /// # 返回值
    ///
    /// 返回向量，每个元素为 `(图像数据, (x,y)偏移, (宽,高)尺寸)`。
    /// 偏移量用于在多显示器虚拟屏幕中定位各显示器。
    ///
    /// # 错误
    ///
    /// - 显示器枚举失败
    /// - 任一显示器截图失败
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

    /// 截取指定屏幕区域。
    ///
    /// 根据给定的屏幕坐标定位显示器，截取该显示器全屏后裁剪出目标区域。
    ///
    /// # 参数
    ///
    /// * `x` - 区域左上角 X 坐标（屏幕物理像素）
    /// * `y` - 区域左上角 Y 坐标（屏幕物理像素）
    /// * `width` - 区域宽度（像素）
    /// * `height` - 区域高度（像素）
    ///
    /// # 返回值
    ///
    /// 成功返回裁剪后的 RGBA 图像。
    ///
    /// # 错误
    ///
    /// - 坐标处无显示器
    /// - 裁剪区域超出显示器边界导致大小为零
    ///
    /// # 备注
    ///
    /// 坐标会自动裁剪到显示器边界内，不会越界。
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

        // 将屏幕绝对坐标转换为显示器本地坐标
        let local_x = (x - mon_x).max(0) as u32;
        let local_y = (y - mon_y).max(0) as u32;

        // 裁剪宽高不能超出截图边界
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

    /// 捕获单个显示器的完整画面。
    ///
    /// # 参数
    ///
    /// * `monitor` - xcap 显示器引用
    ///
    /// # 返回值
    ///
    /// 成功返回该显示器的全分辨率 RGBA 图像。
    fn capture_monitor(monitor: &xcap::Monitor) -> Result<Arc<RgbaImage>, String> {
        let image = monitor
            .capture_image()
            .map_err(|e| format!("截取显示器失败: {e}"))?;
        Ok(Arc::new(image))
    }
}
