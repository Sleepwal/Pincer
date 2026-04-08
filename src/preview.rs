use iced::widget::image::Handle;
use chrono::Local;

pub struct PreviewWindow {
    image_handle: Handle,
    zoom_level: f32,
    show_grid: bool,
}

#[derive(Debug, Clone)]
pub enum PreviewMessage {
    ZoomIn,
    ZoomOut,
    ResetZoom,
    ToggleGrid,
    SaveAs,
    CopyToClipboard,
    Close,
}

impl PreviewWindow {
    pub fn new(image_handle: Handle) -> Self {
        PreviewWindow {
            image_handle,
            zoom_level: 1.0,
            show_grid: false,
        }
    }

    pub fn update(&mut self, message: PreviewMessage) -> Option<PreviewAction> {
        match message {
            PreviewMessage::ZoomIn => {
                self.zoom_level = (self.zoom_level * 1.25).min(5.0);
                None
            }
            PreviewMessage::ZoomOut => {
                self.zoom_level = (self.zoom_level / 1.25).max(0.1);
                None
            }
            PreviewMessage::ResetZoom => {
                self.zoom_level = 1.0;
                None
            }
            PreviewMessage::ToggleGrid => {
                self.show_grid = !self.show_grid;
                None
            }
            PreviewMessage::SaveAs => {
                Some(PreviewAction::SaveImage)
            }
            PreviewMessage::CopyToClipboard => {
                Some(PreviewAction::CopyToClipboard)
            }
            PreviewMessage::Close => {
                Some(PreviewAction::Close)
            }
        }
    }

    pub fn get_image_handle(&self) -> &Handle {
        &self.image_handle
    }

    pub fn get_zoom_level(&self) -> f32 {
        self.zoom_level
    }

    pub fn should_show_grid(&self) -> bool {
        self.show_grid
    }

    pub fn generate_filename(&self, format: &str) -> String {
        let timestamp = Local::now().format("%Y%m%d_%H%M%S");
        format!("screenshot_{}.{}", timestamp, format)
    }
}

pub enum PreviewAction {
    SaveImage,
    CopyToClipboard,
    Close,
}
