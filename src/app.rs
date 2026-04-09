//! Pincer 截图工具主应用模块。
//!
//! 实现应用状态机、视图切换、截图流程控制和 UI 渲染。
//! 本模块是整个应用的核心，协调截图、选区、编辑、保存等子模块。
//!
//! # 应用状态机
//!
//! ```text
//!   ┌───────┐  start_capture  ┌───────────┐
//!   │ 空闲  │────────────────>│ 选区中    │
//!   └───┬───┘                 └─────┬─────┘
//!       ^                           │ confirm(确认)
//!       │ cancel(取消)              v
//!       │                     ┌──────────┐
//!       │<────────────────────│ 编辑中   │
//!       │    cancel(取消)     └──────────┘
//! ```
//!
//! # 截图流程
//!
//! 1. 用户触发截图（按钮/快捷键/托盘菜单）
//! 2. 设置 `PendingAction`，在下一帧 `update()` 中执行
//! 3. 最小化窗口 → 等待 100ms → 截取屏幕 → 恢复窗口
//! 4. 进入选区模式（区域截图）或直接进入编辑模式（全屏截图）
//! 5. 选区确认后从全屏截图数据中裁剪目标区域
//! 6. 在编辑模式中提供标注工具，最终保存或复制

use crate::capture::ScreenCapture;
use crate::editor::{DrawTool, EditorState};
use crate::save::{ExportFormat, ImageExporter};
use crate::selection::{RectSelector, SelectionRect};
use crate::tray::{TrayAction, TrayManager};
use crate::ui::{EditorPanel, Toolbar};
use egui::{Color32, FontData, FontDefinitions, FontFamily};
use image::RgbaImage;
use std::sync::Arc;

/// 应用主状态，控制当前显示的视图。
///
/// 状态转换由用户操作驱动：
/// - `Idle` → `Selecting`：用户点击区域截图
/// - `Idle` → `Editing`：用户点击全屏截图
/// - `Selecting` → `Editing`：用户确认选区（双击/Enter）
/// - `Editing` → `Idle`：用户取消或保存完成
/// - 任意 → `Idle`：用户按 Esc 取消
#[derive(Clone, Debug, PartialEq)]
pub enum AppState {
    /// 空闲状态，显示主界面。
    Idle,
    /// 选区状态，全屏覆盖窗口显示截图，等待用户选择区域。
    Selecting,
    /// 编辑状态，显示截图预览和标注工具。
    Editing,
}

/// 延迟执行的动作。
///
/// 由于截图操作需要访问 `egui::Context`（在闭包中不可用），
/// 使用此枚举将操作延迟到 `update()` 主循环中执行。
#[derive(Clone, Debug, PartialEq)]
pub enum PendingAction {
    /// 无待执行动作。
    None,
    /// 开始区域截图。
    StartCapture,
    /// 开始全屏截图。
    CaptureFullScreen,
}

/// Pincer 应用主结构体。
///
/// 持有所有应用状态，实现 `eframe::App` trait 驱动 UI 更新循环。
/// 包含截图数据、选区状态、编辑器状态、纹理缓存和系统托盘管理器。
pub struct PincerApp {
    /// 当前应用状态。
    state: AppState,
    /// 待执行的延迟动作。
    pending_action: PendingAction,
    /// 矩形选区交互状态。
    selector: RectSelector,
    /// 编辑器状态（工具、图层、撤销栈）。
    editor_state: EditorState,
    /// 当前编辑中的截图（裁剪后的区域或全屏截图）。
    screenshot: Option<Arc<RgbaImage>>,
    /// 全屏截图数据（用于选区裁剪的源数据）。
    full_screenshot: Option<Arc<RgbaImage>>,
    /// 编辑器截图纹理句柄（持有 GPU 资源，防止提前释放）。
    screenshot_texture: Option<egui::TextureHandle>,
    /// 选区覆盖层纹理句柄。
    overlay_texture: Option<egui::TextureHandle>,
    /// 编辑器显示缩放比例（自适应计算，不超过 1.0）。
    scale: f32,
    /// 状态栏提示消息。
    status_message: String,
    /// 当前导出格式。
    export_format: ExportFormat,
    /// JPEG 压缩质量（1-100）。
    jpeg_quality: u8,
    /// 缓存的 egui Context 引用（供托盘等异步操作使用）。
    ctx: Option<egui::Context>,
    /// 系统托盘管理器。
    tray_manager: Option<TrayManager>,
}

impl PincerApp {
    /// 创建应用实例。
    ///
    /// 初始化中文字体、系统托盘，设置默认状态。
    ///
    /// # 参数
    ///
    /// * `cc` - eframe 创建上下文，用于访问 egui Context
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

    /// 配置中文字体，解决默认字体不支持中文的问题。
    ///
    /// 从 Windows 系统字体目录加载微软雅黑（首选）、黑体或宋体，
    /// 将其设为 Proportional 和 Monospace 字体族的首选字体。
    fn setup_custom_fonts(ctx: &egui::Context) {
        let mut fonts = FontDefinitions::default();

        if let Some(font_data) = Self::load_system_font() {
            fonts.font_data.insert(
                "msyh".to_owned(),
                FontData::from_owned(font_data).into(),
            );
            // 插入到字体族首位，优先使用中文字体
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

    /// 从 Windows 系统目录加载中文字体文件。
    ///
    /// 按优先级尝试加载：微软雅黑 → 黑体 → 宋体。
    ///
    /// # 返回值
    ///
    /// 成功返回字体文件的二进制数据，失败返回 `None`。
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

    /// 将 `RgbaImage` 转换为 egui 的 `ColorImage`。
    ///
    /// 强制 Alpha=255 修复 Windows DXGI 截图 Alpha=0 导致全黑的问题。
    fn rgba_image_to_colorimage(img: &RgbaImage) -> egui::ColorImage {
        let (w, h) = img.dimensions();
        let pixels = img.as_raw();
        let mut rgba = Vec::with_capacity(pixels.chunks(4).count());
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

    /// 开始区域截图流程。
    ///
    /// 1. 最小化窗口（避免截取自身）
    /// 2. 等待 100ms 让窗口消失
    /// 3. 截取主显示器
    /// 4. 恢复窗口
    /// 5. 进入选区模式
    fn start_capture(&mut self, ctx: &egui::Context) {
        self.status_message = "正在截图...".to_string();
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));

        // 等待窗口最小化完成，避免截到自身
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

    /// 开始全屏截图流程。
    ///
    /// 与 `start_capture` 类似，但截图后直接进入编辑模式，
    /// 不需要选区步骤。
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

    /// 确认选区，从全屏截图数据中裁剪目标区域。
    ///
    /// 直接在内存中裁剪（而非重新调用截图 API），避免截到编辑界面。
    /// 裁剪坐标自动限制在截图边界内。
    fn confirm_selection(&mut self) {
        if let (Some(sel), Some(full_img)) = (&self.selector.selection, &self.full_screenshot) {
            // 将选区坐标限制在截图边界内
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

    /// 保存截图到文件。
    ///
    /// 合成截图底图和所有编辑图层，弹出原生保存对话框，
    /// 按用户选择的格式和路径保存。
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

    /// 将截图复制到系统剪贴板。
    ///
    /// 合成最终图像后调用 `ImageExporter::copy_to_clipboard`。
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

    /// 取消当前操作，重置所有状态回到空闲界面。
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
    /// 主更新循环，每帧调用一次。
    ///
    /// 处理顺序：
    /// 1. 缓存 egui Context
    /// 2. 处理窗口关闭请求（最小化到托盘而非关闭）
    /// 3. 轮询托盘事件
    /// 4. 执行延迟动作（截图操作）
    /// 5. 根据当前状态渲染对应视图
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ctx = Some(ctx.clone());

        // 处理窗口关闭请求：最小化到托盘而非退出
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested {
            if let Some(tray_manager) = &mut self.tray_manager {
                if !tray_manager.should_exit() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                    tray_manager.set_minimized(true);
                    return;
                }
            }
        }

        // 轮询系统托盘事件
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

        // 执行延迟动作（截图操作需要 egui Context）
        let action = self.pending_action.clone();
        if action != PendingAction::None {
            self.pending_action = PendingAction::None;
            match action {
                PendingAction::StartCapture => self.start_capture(ctx),
                PendingAction::CaptureFullScreen => self.capture_full_screen(ctx),
                PendingAction::None => {}
            }
        }

        // 根据当前状态渲染对应视图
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
    /// 渲染空闲视图（主界面）。
    ///
    /// 居中显示应用标题、快捷键提示和两个操作按钮。
    /// 同时监听全局快捷键（Ctrl+Shift+A/F）。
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

    /// 渲染选区视图（全屏覆盖窗口）。
    ///
    /// 全屏显示桌面截图，用户拖拽选择矩形区域。
    /// 未选中区域覆盖半透明黑色遮罩，选中区域显示原始图像。
    /// 双击或 Enter 确认选区，Esc 取消。
    fn show_selection_view(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::BLACK))
            .show(ctx, |ui| {
                // 首次显示时创建覆盖层纹理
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

                // 渲染桌面截图作为背景
                if let Some(tex) = &self.overlay_texture {
                    ui.painter().image(
                        tex.id(),
                        screen_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }

                // 分配拖拽交互区域
                let (response, painter) =
                    ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());

                // 处理拖拽开始
                if response.drag_started() {
                    self.selector.selecting = true;
                    self.selector.start_pos = response.interact_pointer_pos();
                    self.selector.current_pos = self.selector.start_pos;
                    self.selector.selection = None;
                    self.selector.confirmed = false;
                }

                // 处理拖拽中（实时更新鼠标位置）
                if response.dragged() {
                    self.selector.current_pos = response.interact_pointer_pos();
                }

                // 处理拖拽结束（生成选区）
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

                // 双击确认选区
                if let Some(_sel) = &self.selector.selection {
                    if response.double_clicked() {
                        self.selector.confirmed = true;
                    }
                }

                // 绘制半透明遮罩和选区边框
                self.draw_selection_overlay(&painter, ui.max_rect());

                // 左上角操作提示
                ui.painter().text(
                    egui::pos2(10.0, 10.0),
                    egui::Align2::LEFT_TOP,
                    "拖拽选择区域 | 双击确认 | Esc 取消",
                    egui::FontId::proportional(16.0),
                    Color32::WHITE,
                );
            });

        // 选区确认后退出全屏并裁剪
        if self.selector.confirmed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            self.confirm_selection();
        }

        // Esc 取消选区
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            self.cancel();
        }

        // Enter 确认选区
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            if self.selector.selection.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                self.confirm_selection();
            }
        }

        // 持续重绘以响应鼠标移动
        ctx.request_repaint();
    }

    /// 绘制选区覆盖层（半透明遮罩 + 选区边框 + 尺寸提示）。
    ///
    /// 在选区外的区域覆盖半透明黑色，选区内保持原始图像，
    /// 选区边框使用蓝色高亮，左上角显示选区尺寸。
    fn draw_selection_overlay(&self, painter: &egui::Painter, screen_rect: egui::Rect) {
        let overlay_color = Color32::from_rgba_unmultiplied(0, 0, 0, 100);

        // 拖拽中：实时显示选区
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

        // 拖拽完成：显示已确认的选区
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

                // 选区中央提示确认操作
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

    /// 绘制选区外的半透明遮罩区域。
    ///
    /// 将屏幕分为选区上、下、左、右四个矩形区域，
    /// 分别填充半透明黑色，形成"聚光灯"效果。
    fn draw_dimmed_areas(
        &self,
        painter: &egui::Painter,
        screen: egui::Rect,
        sel: egui::Rect,
        color: Color32,
    ) {
        // 上方遮罩
        if sel.min.y > screen.min.y {
            painter.rect_filled(
                egui::Rect::from_min_max(screen.min, egui::pos2(screen.max.x, sel.min.y)),
                0.0,
                color,
            );
        }
        // 下方遮罩
        if sel.max.y < screen.max.y {
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(screen.min.x, sel.max.y), screen.max),
                0.0,
                color,
            );
        }
        // 左侧遮罩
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
        // 右侧遮罩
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

    /// 渲染编辑视图（截图预览 + 工具栏 + 状态栏）。
    ///
    /// 布局：顶部工具栏 → 中央编辑面板 → 底部状态栏。
    /// 自动计算缩放比例使截图适应可用空间。
    fn show_editing_view(&mut self, ctx: &egui::Context) {
        // 自适应缩放：截图适应可用空间，但不超过 1.0（原始大小）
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

        // 顶部工具栏：工具选择 + 属性控件
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            Toolbar::show(
                ui,
                &mut self.editor_state.current_tool,
                &mut self.editor_state.stroke_width,
                &mut self.editor_state.current_color,
                &mut self.editor_state.filled,
            );
        });

        // 底部状态栏：操作按钮 + 格式选择 + 状态消息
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

                // 右侧显示状态消息
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !self.status_message.is_empty() {
                        ui.colored_label(Color32::LIGHT_GREEN, &self.status_message);
                    }
                });
            });
        });

        // 中央编辑面板
        egui::CentralPanel::default().show(ctx, |ui| {
            // 文字工具输入框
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

    /// 处理空闲视图的全局快捷键。
    ///
    /// - `Ctrl+Shift+A` → 区域截图
    /// - `Ctrl+Shift+F` → 全屏截图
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

    /// 处理编辑视图的快捷键。
    ///
    /// - `Esc` → 取消
    /// - `Ctrl+S` → 保存
    /// - `Ctrl+Z` → 撤销
    /// - `Ctrl+Shift+Z` / `Ctrl+Y` → 重做
    /// - `Ctrl+C` → 复制到剪贴板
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
