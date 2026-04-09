use crate::capture::ScreenCapture;
use crate::editor::{DrawTool, EditorState};
use crate::save::{ExportFormat, ImageExporter};
use crate::selection::{RectSelector, SelectionRect};
use crate::tray::{TrayAction, TrayManager};
use crate::ui::{EditorPanel, Toolbar};
use egui::{Color32, FontData, FontDefinitions, FontFamily};
use image::RgbaImage;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum AppState {
    Idle,
    Selecting,
    Editing,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PendingAction {
    None,
    StartCapture,
    CaptureFullScreen,
}

pub struct PincerApp {
    state: AppState,
    pending_action: PendingAction,
    selector: RectSelector,
    editor_state: EditorState,
    screenshot: Option<Arc<RgbaImage>>,
    full_screenshot: Option<Arc<RgbaImage>>,
    screenshot_texture: Option<egui::TextureHandle>,
    overlay_texture: Option<egui::TextureHandle>,
    scale: f32,
    status_message: String,
    export_format: ExportFormat,
    jpeg_quality: u8,
    ctx: Option<egui::Context>,
    tray_manager: Option<TrayManager>,
}

impl PincerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::setup_custom_fonts(&cc.egui_ctx);

        let tray_manager = match TrayManager::new(&cc.egui_ctx) {
            Ok(tm) => {
                log::info!("Tray icon created successfully");
                Some(tm)
            }
            Err(e) => {
                log::warn!("Failed to create tray icon: {e}");
                None
            }
        };

        PincerApp {
            state: AppState::Idle,
            pending_action: PendingAction::None,
            selector: RectSelector::new(),
            editor_state: EditorState::new(),
            screenshot: None,
            full_screenshot: None,
            screenshot_texture: None,
            overlay_texture: None,
            scale: 1.0,
            status_message: String::new(),
            export_format: ExportFormat::Png,
            jpeg_quality: 90,
            ctx: None,
            tray_manager,
        }
    }

    fn setup_custom_fonts(ctx: &egui::Context) {
        let mut fonts = FontDefinitions::default();

        if let Some(font_data) = Self::load_system_font() {
            fonts.font_data.insert(
                "msyh".to_owned(),
                FontData::from_owned(font_data).into(),
            );
            fonts.families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "msyh".to_owned());
            fonts.families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "msyh".to_owned());
        } else {
            log::warn!("Failed to load system font, using default font");
        }

        ctx.set_fonts(fonts);
    }

    fn load_system_font() -> Option<Vec<u8>> {
        let windir = std::env::var("WINDIR").ok()?;
        let font_paths = [
            format!("{windir}\\Fonts\\msyh.ttc"),
            format!("{windir}\\Fonts\\msyh.ttf"),
            format!("{windir}\\Fonts\\simhei.ttf"),
            format!("{windir}\\Fonts\\simsun.ttc"),
        ];

        for path in &font_paths {
            if let Ok(data) = std::fs::read(path) {
                return Some(data);
            }
        }
        None
    }

    fn rgba_image_to_colorimage(img: &RgbaImage) -> egui::ColorImage {
        let (w, h) = img.dimensions();
        let pixels = img.as_raw();
        let mut rgba = Vec::with_capacity(pixels.len() / 4);
        for chunk in pixels.chunks(4) {
            rgba.push(egui::Color32::from_rgba_unmultiplied(
                chunk[0],
                chunk[1],
                chunk[2],
                255,
            ));
        }
        egui::ColorImage {
            size: [w as usize, h as usize],
            pixels: rgba,
        }
    }

    fn start_capture(&mut self, ctx: &egui::Context) {
        self.status_message = "正在截图...".to_string();
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));

        std::thread::sleep(std::time::Duration::from_millis(100));

        let result = ScreenCapture::capture_primary();

        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));

        match result {
            Ok(img) => {
                self.full_screenshot = Some(img);
                self.screenshot = None;
                self.screenshot_texture = None;
                self.overlay_texture = None;
                self.selector.reset();
                self.editor_state = EditorState::new();
                self.state = AppState::Selecting;
                self.status_message = "请拖拽选择截图区域，双击确认".to_string();
            }
            Err(e) => {
                self.status_message = format!("截图失败: {e}");
            }
        }
    }

    fn capture_full_screen(&mut self, ctx: &egui::Context) {
        self.status_message = "正在全屏截图...".to_string();
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));

        std::thread::sleep(std::time::Duration::from_millis(100));

        let result = ScreenCapture::capture_primary();

        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));

        match result {
            Ok(img) => {
                self.full_screenshot = Some(img.clone());
                self.screenshot = Some(img);
                self.screenshot_texture = None;
                self.overlay_texture = None;
                self.editor_state = EditorState::new();
                self.state = AppState::Editing;
                self.status_message = "全屏截图完成，可进行编辑".to_string();
            }
            Err(e) => {
                self.status_message = format!("截图失败: {e}");
            }
        }
    }

    fn confirm_selection(&mut self) {
        if let (Some(sel), Some(full_img)) = (&self.selector.selection, &self.full_screenshot) {
            let x = sel.x.max(0) as u32;
            let y = sel.y.max(0) as u32;
            let w = sel.width.min(full_img.width().saturating_sub(x));
            let h = sel.height.min(full_img.height().saturating_sub(y));

            if w == 0 || h == 0 {
                self.status_message = "选区无效".to_string();
                return;
            }

            let cropped = image::DynamicImage::ImageRgba8(full_img.as_ref().clone())
                .crop_imm(x, y, w, h)
                .to_rgba8();

            self.screenshot = Some(Arc::new(cropped));
            self.screenshot_texture = None;
            self.editor_state = EditorState::new();
            self.state = AppState::Editing;
            self.status_message = "截图完成，可进行编辑".to_string();
        }
    }

    fn save_screenshot(&mut self) {
        if let Some(screenshot) = &self.screenshot {
            let final_image = EditorPanel::render_to_image(screenshot, &self.editor_state.layers);

            if let Some(path) = ImageExporter::save_dialog(&self.export_format) {
                match ImageExporter::save(&final_image, &path, &self.export_format, self.jpeg_quality) {
                    Ok(()) => {
                        self.status_message = format!("已保存到: {}", path.display());
                    }
                    Err(e) => {
                        self.status_message = format!("保存失败: {e}");
                    }
                }
            }
        }
    }

    fn copy_to_clipboard(&mut self) {
        if let Some(screenshot) = &self.screenshot {
            let final_image = EditorPanel::render_to_image(screenshot, &self.editor_state.layers);
            match ImageExporter::copy_to_clipboard(&final_image) {
                Ok(()) => {
                    self.status_message = "已复制到剪贴板".to_string();
                }
                Err(e) => {
                    self.status_message = format!("复制失败: {e}");
                }
            }
        }
    }

    fn cancel(&mut self) {
        self.state = AppState::Idle;
        self.screenshot = None;
        self.full_screenshot = None;
        self.screenshot_texture = None;
        self.overlay_texture = None;
        self.selector.reset();
        self.editor_state = EditorState::new();
        self.status_message.clear();
    }
}

impl eframe::App for PincerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ctx = Some(ctx.clone());

        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested {
            if self.tray_manager.is_some() && !self.tray_manager.as_ref().unwrap().should_exit() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                self.tray_manager.as_mut().unwrap().set_minimized(true);
                return;
            }
        }

        if let Some(tray_manager) = &mut self.tray_manager {
            let actions = tray_manager.poll_events();
            for action in actions {
                match action {
                    TrayAction::ShowWindow => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        tray_manager.set_minimized(false);
                    }
                    TrayAction::RegionCapture => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        tray_manager.set_minimized(false);
                        self.pending_action = PendingAction::StartCapture;
                    }
                    TrayAction::FullScreenCapture => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        tray_manager.set_minimized(false);
                        self.pending_action = PendingAction::CaptureFullScreen;
                    }
                    TrayAction::Exit => {
                        tray_manager.request_exit();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    TrayAction::None => {}
                }
            }
        }

        let action = self.pending_action.clone();
        if action != PendingAction::None {
            self.pending_action = PendingAction::None;
            match action {
                PendingAction::StartCapture => self.start_capture(ctx),
                PendingAction::CaptureFullScreen => self.capture_full_screen(ctx),
                PendingAction::None => {}
            }
        }

        match self.state {
            AppState::Idle => {
                self.show_idle_view(ctx);
            }
            AppState::Selecting => {
                self.show_selection_view(ctx);
            }
            AppState::Editing => {
                self.show_editing_view(ctx);
            }
        }
    }
}

impl PincerApp {
    fn show_idle_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.heading("Pincer 截图工具");
                ui.add_space(10.0);
                ui.label("快捷键: Ctrl+Shift+A 区域截图 | Ctrl+Shift+F 全屏截图");
                ui.add_space(30.0);

                ui.horizontal(|ui| {
                    if ui
                        .add_sized([160.0, 40.0], egui::Button::new("区域截图"))
                        .clicked()
                    {
                        self.pending_action = PendingAction::StartCapture;
                    }
                    if ui
                        .add_sized([160.0, 40.0], egui::Button::new("全屏截图"))
                        .clicked()
                    {
                        self.pending_action = PendingAction::CaptureFullScreen;
                    }
                });

                if !self.status_message.is_empty() {
                    ui.add_space(20.0);
                    ui.colored_label(Color32::from_rgb(200, 80, 80), &self.status_message);
                }
            });
        });

        self.handle_global_shortcuts(ctx);
    }

    fn show_selection_view(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::BLACK))
            .show(ctx, |ui| {
                if self.overlay_texture.is_none() {
                    if let Some(full_img) = &self.full_screenshot {
                        let color_image = Self::rgba_image_to_colorimage(full_img);
                        let tex = ui.ctx().load_texture(
                            "overlay_screenshot",
                            color_image,
                            egui::TextureOptions::NEAREST,
                        );
                        self.overlay_texture = Some(tex);
                    }
                }

                let screen_rect = ui.max_rect();

                if let Some(tex) = &self.overlay_texture {
                    ui.painter().image(
                        tex.id(),
                        screen_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }

                let (response, painter) =
                    ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());

                if response.drag_started() {
                    self.selector.selecting = true;
                    self.selector.start_pos = response.interact_pointer_pos();
                    self.selector.current_pos = self.selector.start_pos;
                    self.selector.selection = None;
                    self.selector.confirmed = false;
                }

                if response.dragged() {
                    self.selector.current_pos = response.interact_pointer_pos();
                }

                if response.drag_stopped() {
                    if let (Some(start), Some(end)) =
                        (self.selector.start_pos, self.selector.current_pos)
                    {
                        let rect = SelectionRect::from_points(start, end);
                        if rect.is_valid() {
                            self.selector.selection = Some(rect);
                        }
                    }
                    self.selector.selecting = false;
                }

                if let Some(_sel) = &self.selector.selection {
                    if response.double_clicked() {
                        self.selector.confirmed = true;
                    }
                }

                self.draw_selection_overlay(&painter, ui.max_rect());

                ui.painter().text(
                    egui::pos2(10.0, 10.0),
                    egui::Align2::LEFT_TOP,
                    "拖拽选择区域 | 双击确认 | Esc 取消",
                    egui::FontId::proportional(16.0),
                    Color32::WHITE,
                );
            });

        if self.selector.confirmed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            self.confirm_selection();
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            self.cancel();
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            if self.selector.selection.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                self.confirm_selection();
            }
        }

        ctx.request_repaint();
    }

    fn draw_selection_overlay(&self, painter: &egui::Painter, screen_rect: egui::Rect) {
        let overlay_color = Color32::from_rgba_unmultiplied(0, 0, 0, 100);

        if let (Some(start), Some(current)) = (self.selector.start_pos, self.selector.current_pos) {
            if self.selector.selecting {
                let sel_rect = egui::Rect::from_two_pos(start, current);

                self.draw_dimmed_areas(painter, screen_rect, sel_rect, overlay_color);
                painter.rect_stroke(
                    sel_rect,
                    0.0,
                    egui::Stroke::new(1.5, Color32::from_rgb(0, 120, 215)),
                    egui::StrokeKind::Outside,
                );

                let size_text = format!(
                    "{} x {}",
                    sel_rect.width() as i32,
                    sel_rect.height() as i32
                );
                painter.text(
                    egui::pos2(sel_rect.min.x, sel_rect.min.y - 18.0),
                    egui::Align2::LEFT_BOTTOM,
                    size_text,
                    egui::FontId::proportional(14.0),
                    Color32::WHITE,
                );
            }
        }

        if let Some(sel) = &self.selector.selection {
            if !self.selector.selecting {
                let sel_rect = sel.to_egui_rect();
                self.draw_dimmed_areas(painter, screen_rect, sel_rect, overlay_color);
                painter.rect_stroke(
                    sel_rect,
                    0.0,
                    egui::Stroke::new(2.0, Color32::from_rgb(0, 120, 215)),
                    egui::StrokeKind::Outside,
                );

                let size_text = format!("{} x {}", sel.width, sel.height);
                painter.text(
                    egui::pos2(sel_rect.min.x, sel_rect.min.y - 18.0),
                    egui::Align2::LEFT_BOTTOM,
                    size_text,
                    egui::FontId::proportional(14.0),
                    Color32::WHITE,
                );

                painter.text(
                    sel_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "双击确认选区 / Enter 确认",
                    egui::FontId::proportional(14.0),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 180),
                );
            }
        }
    }

    fn draw_dimmed_areas(
        &self,
        painter: &egui::Painter,
        screen: egui::Rect,
        sel: egui::Rect,
        color: Color32,
    ) {
        if sel.min.y > screen.min.y {
            painter.rect_filled(
                egui::Rect::from_min_max(screen.min, egui::pos2(screen.max.x, sel.min.y)),
                0.0,
                color,
            );
        }
        if sel.max.y < screen.max.y {
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(screen.min.x, sel.max.y), screen.max),
                0.0,
                color,
            );
        }
        if sel.min.x > screen.min.x {
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(screen.min.x, sel.min.y),
                    egui::pos2(sel.min.x, sel.max.y),
                ),
                0.0,
                color,
            );
        }
        if sel.max.x < screen.max.x {
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(sel.max.x, sel.min.y),
                    egui::pos2(screen.max.x, sel.max.y),
                ),
                0.0,
                color,
            );
        }
    }

    fn show_editing_view(&mut self, ctx: &egui::Context) {
        if let Some(img) = &self.screenshot {
            let img_w = img.width() as f32;
            let img_h = img.height() as f32;

            let screen_size = ctx.screen_rect().size();
            let toolbar_height = 80.0;
            let bottom_height = 50.0;
            let available_h = screen_size.y - toolbar_height - bottom_height;
            let available_w = screen_size.x - 40.0;

            let scale_x = available_w / img_w;
            let scale_y = available_h / img_h;
            self.scale = scale_x.min(scale_y).min(1.0);
        }

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            Toolbar::show(
                ui,
                &mut self.editor_state.current_tool,
                &mut self.editor_state.stroke_width,
                &mut self.editor_state.current_color,
                &mut self.editor_state.filled,
            );
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("保存").clicked() {
                    self.save_screenshot();
                }
                if ui.button("复制到剪贴板").clicked() {
                    self.copy_to_clipboard();
                }
                ui.separator();
                if ui.button("撤销").clicked() {
                    self.editor_state.undo();
                }
                if ui.button("重做").clicked() {
                    self.editor_state.redo();
                }
                ui.separator();
                if ui.button("清除标注").clicked() {
                    self.editor_state.clear();
                }
                ui.separator();

                ui.label("格式:");
                let current_fmt = self.export_format.name().to_string();
                egui::ComboBox::from_id_salt("export_format")
                    .selected_text(&current_fmt)
                    .show_ui(ui, |ui| {
                        let mut selected = self.export_format.clone();
                        for fmt in ExportFormat::all() {
                            ui.selectable_value(&mut selected, fmt.clone(), fmt.name());
                        }
                        self.export_format = selected;
                    });

                if self.export_format == ExportFormat::Jpeg {
                    ui.add(egui::Slider::new(&mut self.jpeg_quality, 1..=100).text("质量"));
                }

                ui.separator();

                if ui.button("新截图").clicked() {
                    self.pending_action = PendingAction::StartCapture;
                }
                if ui.button("取消").clicked() {
                    self.cancel();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !self.status_message.is_empty() {
                        ui.colored_label(Color32::LIGHT_GREEN, &self.status_message);
                    }
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.editor_state.current_tool == DrawTool::Text {
                ui.horizontal(|ui| {
                    ui.label("文字:");
                    ui.text_edit_singleline(&mut self.editor_state.text_input);
                });
            }

            EditorPanel::show(
                ui,
                &mut self.editor_state,
                self.screenshot.as_ref().unwrap_or(&Arc::new(RgbaImage::new(1, 1))),
                &mut self.screenshot_texture,
                self.scale,
            );
        });

        self.handle_editor_shortcuts(ctx);
    }

    fn handle_global_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Key {
                    key: egui::Key::A,
                    modifiers,
                    ..
                } = event
                {
                    if modifiers.ctrl && modifiers.shift {
                        self.pending_action = PendingAction::StartCapture;
                    }
                }
                if let egui::Event::Key {
                    key: egui::Key::F,
                    modifiers,
                    ..
                } = event
                {
                    if modifiers.ctrl && modifiers.shift {
                        self.pending_action = PendingAction::CaptureFullScreen;
                    }
                }
            }
        });
    }

    fn handle_editor_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                self.cancel();
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::S) {
                self.save_screenshot();
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Z) {
                if i.modifiers.shift {
                    self.editor_state.redo();
                } else {
                    self.editor_state.undo();
                }
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Y) {
                self.editor_state.redo();
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::C) {
                self.copy_to_clipboard();
            }
        });
    }
}
