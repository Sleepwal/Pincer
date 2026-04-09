use egui::Context;
use tray_icon::{
    TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

const MENU_ID_SHOW: &str = "show_window";
const MENU_ID_REGION_CAPTURE: &str = "region_capture";
const MENU_ID_FULL_CAPTURE: &str = "full_capture";
const MENU_ID_EXIT: &str = "exit";

#[derive(Clone, Debug, PartialEq)]
pub enum TrayAction {
    None,
    ShowWindow,
    RegionCapture,
    FullScreenCapture,
    Exit,
}

pub struct TrayManager {
    _tray_icon: TrayIcon,
    minimized_to_tray: bool,
    force_exit: bool,
}

impl TrayManager {
    pub fn new(ctx: &Context) -> Result<Self, String> {
        let icon = Self::create_icon()?;

        let menu = Menu::new();
        let show_window = MenuItem::with_id(MENU_ID_SHOW, "显示主窗口", true, None);
        let region_capture = MenuItem::with_id(MENU_ID_REGION_CAPTURE, "区域截图", true, None);
        let full_capture = MenuItem::with_id(MENU_ID_FULL_CAPTURE, "全屏截图", true, None);
        let exit = MenuItem::with_id(MENU_ID_EXIT, "退出", true, None);

        menu.append(&show_window)
            .map_err(|e| format!("Failed to append menu item: {e}"))?;
        menu.append(&region_capture)
            .map_err(|e| format!("Failed to append menu item: {e}"))?;
        menu.append(&full_capture)
            .map_err(|e| format!("Failed to append menu item: {e}"))?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| format!("Failed to append separator: {e}"))?;
        menu.append(&exit)
            .map_err(|e| format!("Failed to append menu item: {e}"))?;

        let ctx_clone = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |_| {
            ctx_clone.request_repaint();
        }));

        let ctx_clone = ctx.clone();
        MenuEvent::set_event_handler(Some(move |_| {
            ctx_clone.request_repaint();
        }));

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Pincer 截图工具")
            .with_icon(icon)
            .build()
            .map_err(|e| format!("Failed to create tray icon: {e}"))?;

        Ok(Self {
            _tray_icon: tray_icon,
            minimized_to_tray: false,
            force_exit: false,
        })
    }

    fn create_icon() -> Result<tray_icon::Icon, String> {
        let size = 32u32;
        let center = size / 2;
        let outer_radius = 13.0_f32;
        let inner_radius = 5.0_f32;
        let mut rgba = Vec::with_capacity((size * size * 4) as usize);

        for y in 0..size {
            for x in 0..size {
                let dx = x as f32 - center as f32;
                let dy = y as f32 - center as f32;
                let dist = (dx * dx + dy * dy).sqrt();

                if dist <= outer_radius {
                    if dist <= inner_radius {
                        rgba.extend_from_slice(&[255, 255, 255, 255]);
                    } else {
                        rgba.extend_from_slice(&[0, 120, 215, 255]);
                    }
                } else {
                    rgba.extend_from_slice(&[0, 0, 0, 0]);
                }
            }
        }

        tray_icon::Icon::from_rgba(rgba, size, size)
            .map_err(|e| format!("Failed to create icon: {e}"))
    }

    pub fn poll_events(&mut self) -> TrayAction {
        if let Ok(event) = MenuEvent::receiver().try_recv() {
            let id = event.id().as_ref();
            return match id {
                MENU_ID_SHOW => TrayAction::ShowWindow,
                MENU_ID_REGION_CAPTURE => TrayAction::RegionCapture,
                MENU_ID_FULL_CAPTURE => TrayAction::FullScreenCapture,
                MENU_ID_EXIT => TrayAction::Exit,
                _ => TrayAction::None,
            };
        }

        if let Ok(event) = TrayIconEvent::receiver().try_recv() {
            match event {
                TrayIconEvent::Click { button, .. }
                | TrayIconEvent::DoubleClick { button, .. } => {
                    if button == tray_icon::MouseButton::Left {
                        return TrayAction::ShowWindow;
                    }
                }
                _ => {}
            }
        }

        TrayAction::None
    }

    pub fn set_minimized(&mut self, minimized: bool) {
        self.minimized_to_tray = minimized;
    }

    #[allow(dead_code)]
    pub fn is_minimized(&self) -> bool {
        self.minimized_to_tray
    }

    pub fn request_exit(&mut self) {
        self.force_exit = true;
    }

    pub fn should_exit(&self) -> bool {
        self.force_exit
    }
}
