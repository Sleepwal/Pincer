//! Pincer 截图工具 - 应用入口模块。
//!
//! 本模块负责初始化 eframe 应用框架、配置窗口属性并启动主事件循环。
//! Pincer 是一款基于 Rust + egui 的 Windows 截图工具，支持区域截图、
//! 全屏截图、图片编辑和多种格式导出。

mod app;
mod capture;
mod editor;
mod selection;
mod save;
mod tray;
mod ui;

/// 应用程序入口点。
///
/// 初始化日志系统，配置 eframe 窗口选项（初始大小 400x300，最小 320x200），
/// 加载图片解码器，创建 `PincerApp` 实例并启动原生事件循环。
///
/// # 返回值
///
/// - `Ok(())` - 应用正常退出
/// - `Err(...)` - eframe 框架初始化或运行时错误
fn main() -> eframe::Result<()> {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 300.0])
            .with_min_inner_size([320.0, 200.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Pincer",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app::PincerApp::new(cc)))
        }),
    )
}
