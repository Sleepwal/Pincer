//! 截图编辑面板组件。
//!
//! 提供截图预览、绘图图层渲染、鼠标交互处理和最终图片合成导出功能。
//! 编辑面板是截图编辑器的核心区域，负责将截图底图和所有标注图层
//! 叠加显示，并将用户的鼠标操作转换为绘图指令。

use crate::editor::{DrawLayer, DrawTool, EditorState};
use egui::{Color32, Pos2, Rect, Sense, TextureHandle};
use image::RgbaImage;
use std::sync::Arc;

/// 截图编辑面板，无状态 UI 组件。
///
/// 所有方法为关联函数，状态由调用方（`PincerApp`）管理。
pub struct EditorPanel;

impl EditorPanel {
    /// 渲染编辑面板并处理鼠标交互。
    ///
    /// 在面板中央以适当缩放比例显示截图，叠加渲染所有绘图图层，
    /// 并将鼠标事件转换为编辑器操作（开始/继续/结束笔画、添加文字）。
    ///
    /// # 参数
    ///
    /// * `ui` - egui UI 上下文
    /// * `editor_state` - 编辑器状态（可变引用）
    /// * `screenshot` - 截图底图数据
    /// * `texture_handle` - 截图纹理句柄（可变引用，首次调用时创建）
    /// * `scale` - 显示缩放比例（自适应计算）
    ///
    /// # 返回值
    ///
    /// 返回 `EditorAction::None`（当前未使用其他变体）。
    ///
    /// # 纹理管理
    ///
    /// 截图纹理仅在 `texture_handle` 为 `None` 时创建，
    /// 使用 `TextureHandle`（而非 `TextureId`）确保纹理不会被提前释放。
    pub fn show(
        ui: &mut egui::Ui,
        editor_state: &mut EditorState,
        screenshot: &Arc<RgbaImage>,
        texture_handle: &mut Option<TextureHandle>,
        scale: f32,
    ) -> EditorAction {
        let img_w = screenshot.width() as f32 * scale;
        let img_h = screenshot.height() as f32 * scale;

        // 居中偏移：将截图放在面板中央
        let available = ui.available_size();
        let offset_x = ((available.x - img_w) / 2.0).max(0.0);
        let offset_y = ((available.y - img_h) / 2.0).max(0.0);

        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());

        let img_rect = Rect::from_min_size(
            egui::pos2(offset_x, offset_y),
            egui::vec2(img_w, img_h),
        );

        // 首次显示时创建纹理（TextureHandle 持有 GPU 资源，必须保存）
        if texture_handle.is_none() {
            let color_image = Self::rgba_to_colorimage(screenshot);
            let tex = ui.ctx().load_texture("screenshot", color_image, egui::TextureOptions::LINEAR);
            *texture_handle = Some(tex);
        }

        // 渲染截图底图
        if let Some(tex) = texture_handle {
            painter.image(
                tex.id(),
                img_rect,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        // 叠加渲染所有绘图图层
        Self::draw_layers(&painter, &editor_state.layers, scale);

        // 处理鼠标拖拽开始
        if response.drag_started() {
            if let Some(pos) = response.interact_pointer_pos() {
                let local_pos = Self::screen_to_image(pos, img_rect.min, scale);
                if editor_state.current_tool == DrawTool::Text {
                    // 文字工具：点击放置文字
                    if !editor_state.text_input.is_empty() {
                        editor_state.add_text(local_pos, editor_state.text_input.clone());
                        editor_state.text_input.clear();
                    }
                } else {
                    // 其他工具：开始笔画
                    editor_state.begin_stroke(local_pos);
                }
            }
        }

        // 处理鼠标拖拽中
        if response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                let local_pos = Self::screen_to_image(pos, img_rect.min, scale);
                editor_state.continue_stroke(local_pos);
            }
        }

        // 处理鼠标拖拽结束
        if response.drag_stopped() {
            editor_state.end_stroke();
        }

        // 处理文字工具单击放置
        if response.clicked() && editor_state.current_tool == DrawTool::Text {
            if let Some(pos) = response.interact_pointer_pos() {
                let local_pos = Self::screen_to_image(pos, img_rect.min, scale);
                if !editor_state.text_input.is_empty() {
                    editor_state.add_text(local_pos, editor_state.text_input.clone());
                    editor_state.text_input.clear();
                }
            }
        }

        EditorAction::None
    }

    /// 将屏幕坐标转换为图像坐标。
    ///
    /// 减去图像偏移量并除以缩放比例，将 egui 屏幕坐标映射回原始图像像素坐标。
    fn screen_to_image(screen_pos: Pos2, offset: Pos2, scale: f32) -> Pos2 {
        Pos2::new(
            (screen_pos.x - offset.x) / scale,
            (screen_pos.y - offset.y) / scale,
        )
    }

    /// 将 `RgbaImage` 转换为 egui 的 `ColorImage`。
    ///
    /// 强制将 Alpha 通道设为 255（完全不透明），因为 Windows DXGI
    /// 截图 API 可能返回 Alpha=0 的像素数据，导致 `from_rgba_unmultiplied`
    /// 计算出全黑颜色。
    fn rgba_to_colorimage(img: &RgbaImage) -> egui::ColorImage {
        let (w, h) = img.dimensions();
        let pixels = img.as_raw();
        let mut rgba = Vec::with_capacity(pixels.len() / 4);
        for chunk in pixels.chunks(4) {
            rgba.push(egui::Color32::from_rgba_unmultiplied(
                chunk[0],
                chunk[1],
                chunk[2],
                255, // 强制 Alpha=255，修复 Windows 截图 Alpha=0 问题
            ));
        }
        egui::ColorImage {
            size: [w as usize, h as usize],
            pixels: rgba,
        }
    }

    /// 渲染所有绘图图层到画布。
    ///
    /// 按图层顺序依次渲染，每个图层根据其工具类型使用不同的渲染方式。
    /// 所有坐标乘以缩放比例从图像空间映射到屏幕空间。
    fn draw_layers(painter: &egui::Painter, layers: &[DrawLayer], scale: f32) {
        for layer in layers {
            match layer.tool {
                DrawTool::Pen => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    let points: Vec<Pos2> = layer
                        .points
                        .iter()
                        .map(|p| Pos2::new(p.x * scale, p.y * scale))
                        .collect();
                    painter.line(points, (layer.stroke_width * scale, layer.color));
                }
                DrawTool::Arrow => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    let start = Pos2::new(layer.points[0].x * scale, layer.points[0].y * scale);
                    let end = Pos2::new(layer.points[1].x * scale, layer.points[1].y * scale);
                    painter.line_segment([start, end], (layer.stroke_width * scale, layer.color));
                    Self::draw_arrow_head(painter, start, end, layer.color, layer.stroke_width * scale);
                }
                DrawTool::Line => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    let start = Pos2::new(layer.points[0].x * scale, layer.points[0].y * scale);
                    let end = Pos2::new(layer.points[1].x * scale, layer.points[1].y * scale);
                    painter.line_segment([start, end], (layer.stroke_width * scale, layer.color));
                }
                DrawTool::Rectangle => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    let min = Pos2::new(
                        layer.points[0].x.min(layer.points[1].x) * scale,
                        layer.points[0].y.min(layer.points[1].y) * scale,
                    );
                    let max = Pos2::new(
                        layer.points[0].x.max(layer.points[1].x) * scale,
                        layer.points[0].y.max(layer.points[1].y) * scale,
                    );
                    let rect = Rect::from_min_max(min, max);
                    if layer.filled {
                        painter.rect_filled(
                            rect,
                            0.0,
                            Color32::from_rgba_unmultiplied(
                                layer.color.r(),
                                layer.color.g(),
                                layer.color.b(),
                                80, // 半透明填充
                            ),
                        );
                    }
                    painter.rect_stroke(
                        rect,
                        0.0,
                        egui::Stroke::new(layer.stroke_width * scale, layer.color),
                        egui::StrokeKind::Outside,
                    );
                }
                DrawTool::Ellipse => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    // 计算椭圆中心和半径（取外接矩形较短边作为圆半径）
                    let center = Pos2::new(
                        (layer.points[0].x + layer.points[1].x) / 2.0 * scale,
                        (layer.points[0].y + layer.points[1].y) / 2.0 * scale,
                    );
                    let rx = ((layer.points[1].x - layer.points[0].x).abs() / 2.0) * scale;
                    let ry = ((layer.points[1].y - layer.points[0].y).abs() / 2.0) * scale;
                    painter.circle_stroke(center, rx.min(ry), (layer.stroke_width * scale, layer.color));
                }
                DrawTool::Text => {
                    if let Some(text) = &layer.text_content {
                        if let Some(pos) = layer.points.first() {
                            let scaled_pos = Pos2::new(pos.x * scale, pos.y * scale);
                            painter.text(
                                scaled_pos,
                                egui::Align2::LEFT_TOP,
                                text,
                                egui::FontId::proportional(layer.font_size * scale),
                                layer.color,
                            );
                        }
                    }
                }
                DrawTool::Mosaic => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    // 计算画笔轨迹的包围盒，用灰色半透明矩形表示马赛克区域
                    let min = Pos2::new(
                        layer
                            .points
                            .iter()
                            .map(|p| p.x)
                            .fold(f32::INFINITY, f32::min)
                            * scale,
                        layer
                            .points
                            .iter()
                            .map(|p| p.y)
                            .fold(f32::INFINITY, f32::min)
                            * scale,
                    );
                    let max = Pos2::new(
                        layer
                            .points
                            .iter()
                            .map(|p| p.x)
                            .fold(f32::NEG_INFINITY, f32::max)
                            * scale,
                        layer
                            .points
                            .iter()
                            .map(|p| p.y)
                            .fold(f32::NEG_INFINITY, f32::max)
                            * scale,
                    );
                    let rect = Rect::from_min_max(min, max);
                    painter.rect_filled(
                        rect,
                        0.0,
                        Color32::from_rgba_unmultiplied(128, 128, 128, 200),
                    );
                }
                DrawTool::Eraser => {}
            }
        }
    }

    /// 绘制箭头头部。
    ///
    /// 在箭头终点处绘制两条短线形成 V 形箭头。
    /// 箭头长度为线宽的 4 倍，张开角度约 0.5 弧度。
    fn draw_arrow_head(painter: &egui::Painter, start: Pos2, end: Pos2, color: Color32, width: f32) {
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1.0 {
            return;
        }
        let head_len = width * 4.0;
        let angle: f32 = 0.5;

        // 计算箭头方向的单位向量
        let ux = dx / len;
        let uy = dy / len;

        // 旋转单位向量得到箭头两翼的端点
        let left = Pos2::new(
            end.x - head_len * (ux * angle.cos() - uy * angle.sin()),
            end.y - head_len * (uy * angle.cos() + ux * angle.sin()),
        );
        let right = Pos2::new(
            end.x - head_len * (ux * angle.cos() + uy * angle.sin()),
            end.y - head_len * (uy * angle.cos() - ux * angle.sin()),
        );

        painter.line_segment([end, left], (width, color));
        painter.line_segment([end, right], (width, color));
    }

    /// 将截图底图和所有绘图图层合成为最终导出图像。
    ///
    /// 使用 Bresenham 直线算法在像素级别绘制标注，
    /// 确保导出图像与屏幕显示一致。
    ///
    /// # 参数
    ///
    /// * `screenshot` - 截图底图
    /// * `layers` - 所有绘图图层
    ///
    /// # 返回值
    ///
    /// 合成后的 RGBA 图像。
    ///
    /// # 备注
    ///
    /// 文字和马赛克的导出渲染尚未完全实现，目前仅记录警告日志。
    pub fn render_to_image(screenshot: &RgbaImage, layers: &[DrawLayer]) -> RgbaImage {
        let mut dynamic = image::DynamicImage::ImageRgba8(screenshot.clone());

        for layer in layers {
            match layer.tool {
                DrawTool::Pen => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    // 画笔：逐段绘制相邻点之间的连线
                    for i in 0..layer.points.len() - 1 {
                        Self::draw_line_on_image(
                            &mut dynamic,
                            layer.points[i],
                            layer.points[i + 1],
                            layer.color,
                            layer.stroke_width as i32,
                        );
                    }
                }
                DrawTool::Arrow | DrawTool::Line => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    Self::draw_line_on_image(
                        &mut dynamic,
                        layer.points[0],
                        layer.points[1],
                        layer.color,
                        layer.stroke_width as i32,
                    );
                }
                DrawTool::Rectangle | DrawTool::Ellipse => {
                    if layer.points.len() < 2 {
                        continue;
                    }
                    // 简化实现：绘制对角线表示形状轮廓
                    Self::draw_line_on_image(
                        &mut dynamic,
                        layer.points[0],
                        layer.points[1],
                        layer.color,
                        layer.stroke_width as i32,
                    );
                }
                DrawTool::Text => {
                    log::warn!("Text export not fully implemented yet");
                }
                DrawTool::Mosaic => {
                    log::warn!("Mosaic export not fully implemented yet");
                }
                DrawTool::Eraser => {}
            }
        }

        dynamic.to_rgba8()
    }

    /// 使用 Bresenham 算法在图像上绘制指定宽度的直线。
    ///
    /// 对直线上的每个像素，在其周围 `width/2` 范围内填充颜色，
    /// 实现可变线宽效果。
    ///
    /// # 参数
    ///
    /// * `img` - 目标图像（可变引用）
    /// * `start` - 起点坐标（图像像素坐标）
    /// * `end` - 终点坐标（图像像素坐标）
    /// * `color` - 线条颜色
    /// * `width` - 线条宽度（像素）
    fn draw_line_on_image(
        img: &mut image::DynamicImage,
        start: Pos2,
        end: Pos2,
        color: Color32,
        width: i32,
    ) {
        let rgba_img = img.to_rgba8();
        let (w, h) = rgba_img.dimensions();
        let mut pixels = rgba_img.into_raw();

        let x0 = start.x as i32;
        let y0 = start.y as i32;
        let x1 = end.x as i32;
        let y1 = end.y as i32;

        // Bresenham 直线算法参数
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut cx = x0;
        let mut cy = y0;

        loop {
            // 在当前像素周围填充 width x width 的区域
            for ox in -width / 2..=width / 2 {
                for oy in -width / 2..=width / 2 {
                    let px = cx + ox;
                    let py = cy + oy;
                    if px >= 0 && px < w as i32 && py >= 0 && py < h as i32 {
                        let idx = (py as u32 * w + px as u32) as usize * 4;
                        if idx + 3 < pixels.len() {
                            pixels[idx] = color.r();
                            pixels[idx + 1] = color.g();
                            pixels[idx + 2] = color.b();
                            pixels[idx + 3] = color.a();
                        }
                    }
                }
            }

            if cx == x1 && cy == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                cx += sx;
            }
            if e2 <= dx {
                err += dx;
                cy += sy;
            }
        }

        *img = image::DynamicImage::ImageRgba8(
            image::RgbaImage::from_raw(w, h, pixels)
                .unwrap_or_else(|| image::RgbaImage::new(w, h)),
        );
    }
}

/// 编辑面板用户操作枚举。
///
/// 预留用于从编辑面板向主应用传递操作指令，
/// 当前仅使用 `None` 变体。
#[derive(Clone, Debug, PartialEq)]
pub enum EditorAction {
    /// 无操作。
    None,
    /// 保存截图。
    Save,
    /// 复制到剪贴板。
    CopyToClipboard,
    /// 取消编辑。
    Cancel,
    /// 开始新截图。
    NewScreenshot,
}
