use crate::editor::{DrawLayer, DrawTool, EditorState};
use egui::{Color32, Pos2, Rect, Sense, TextureHandle};
use image::RgbaImage;
use std::sync::Arc;

pub struct EditorPanel;

impl EditorPanel {
    pub fn show(
        ui: &mut egui::Ui,
        editor_state: &mut EditorState,
        screenshot: &Arc<RgbaImage>,
        texture_handle: &mut Option<TextureHandle>,
        scale: f32,
    ) -> EditorAction {
        let img_w = screenshot.width() as f32 * scale;
        let img_h = screenshot.height() as f32 * scale;

        let available = ui.available_size();
        let offset_x = ((available.x - img_w) / 2.0).max(0.0);
        let offset_y = ((available.y - img_h) / 2.0).max(0.0);

        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());

        let img_rect = Rect::from_min_size(
            egui::pos2(offset_x, offset_y),
            egui::vec2(img_w, img_h),
        );

        if texture_handle.is_none() {
            let color_image = Self::rgba_to_colorimage(screenshot);
            let tex = ui.ctx().load_texture("screenshot", color_image, egui::TextureOptions::LINEAR);
            *texture_handle = Some(tex);
        }

        if let Some(tex) = texture_handle {
            painter.image(
                tex.id(),
                img_rect,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        Self::draw_layers(&painter, &editor_state.layers, scale);

        if response.drag_started() {
            if let Some(pos) = response.interact_pointer_pos() {
                let local_pos = Self::screen_to_image(pos, img_rect.min, scale);
                if editor_state.current_tool == DrawTool::Text {
                    if !editor_state.text_input.is_empty() {
                        editor_state.add_text(local_pos, editor_state.text_input.clone());
                        editor_state.text_input.clear();
                    }
                } else {
                    editor_state.begin_stroke(local_pos);
                }
            }
        }

        if response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                let local_pos = Self::screen_to_image(pos, img_rect.min, scale);
                editor_state.continue_stroke(local_pos);
            }
        }

        if response.drag_stopped() {
            editor_state.end_stroke();
        }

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

    fn screen_to_image(screen_pos: Pos2, offset: Pos2, scale: f32) -> Pos2 {
        Pos2::new(
            (screen_pos.x - offset.x) / scale,
            (screen_pos.y - offset.y) / scale,
        )
    }

    fn rgba_to_colorimage(img: &RgbaImage) -> egui::ColorImage {
        let (w, h) = img.dimensions();
        let pixels = img.as_raw();
        let mut rgba = Vec::with_capacity(pixels.len() / 4);
        for chunk in pixels.chunks(4) {
            rgba.push(egui::Color32::from_rgba_unmultiplied(
                chunk[0],
                chunk[1],
                chunk[2],
                chunk[3].max(255),
            ));
        }
        egui::ColorImage {
            size: [w as usize, h as usize],
            pixels: rgba,
        }
    }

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
                                80,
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

    fn draw_arrow_head(painter: &egui::Painter, start: Pos2, end: Pos2, color: Color32, width: f32) {
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1.0 {
            return;
        }
        let head_len = width * 4.0;
        let angle: f32 = 0.5;

        let ux = dx / len;
        let uy = dy / len;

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

    pub fn render_to_image(screenshot: &RgbaImage, layers: &[DrawLayer]) -> RgbaImage {
        let mut dynamic = image::DynamicImage::ImageRgba8(screenshot.clone());

        for layer in layers {
            match layer.tool {
                DrawTool::Pen => {
                    if layer.points.len() < 2 {
                        continue;
                    }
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

        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut cx = x0;
        let mut cy = y0;

        loop {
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

#[derive(Clone, Debug, PartialEq)]
pub enum EditorAction {
    None,
    Save,
    CopyToClipboard,
    Cancel,
    NewScreenshot,
}
