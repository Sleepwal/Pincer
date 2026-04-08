use iced::widget::image::Handle;
use image::{DynamicImage, RgbaImage};
use screenshots::Screen;

pub struct ScreenCapture {
    screens: Vec<Screen>,
}

impl ScreenCapture {
    pub fn new() -> Self {
        let screens = Screen::all().unwrap_or_default();
        ScreenCapture { screens }
    }

    pub fn capture_screen(&self) -> Result<Handle, String> {
        if self.screens.is_empty() {
            return Err("未检测到显示器".to_string());
        }

        let screen = &self.screens[0];
        let image_buffer = screen.capture()
            .map_err(|e| format!("截图失败: {}", e))?;

        let (width, height) = image_buffer.dimensions();
        let raw_pixels = image_buffer.into_raw();
        
        let handle = Handle::from_rgba(width, height, raw_pixels);
        Ok(handle)
    }

    pub fn capture_area(
        &self,
        x: i32,
        y: i32,
        width: u32,
        height: u32
    ) -> Result<Handle, String> {
        let full_capture = self.capture_screen()?;
        let mut img = load_from_handle(&full_capture);
        let cropped = img.crop(x as u32, y as u32, width, height);
        let handle = create_image_handle(cropped.to_rgba8());
        Ok(handle)
    }

    pub fn get_screens_info(&self) -> Vec<(i32, i32, u32, u32)> {
        self.screens.iter()
            .map(|s| (s.display_info.x, s.display_info.y, s.display_info.width, s.display_info.height))
            .collect()
    }
    
    pub fn get_screen_size(&self) -> Option<(u32, u32)> {
        if !self.screens.is_empty() {
            Some((self.screens[0].display_info.width, self.screens[0].display_info.height))
        } else {
            None
        }
    }
}

impl Default for ScreenCapture {
    fn default() -> Self {
        Self::new()
    }
}

fn create_image_handle(rgba: RgbaImage) -> Handle {
    Handle::from_rgba(rgba.width(), rgba.height(), rgba.into_raw())
}

fn load_from_handle(handle: &Handle) -> DynamicImage {
    match handle {
        Handle::Rgba { width, height, pixels, .. } => {
            DynamicImage::ImageRgba8(RgbaImage::from_raw(*width, *height, pixels.to_vec())
                .unwrap_or_else(|| RgbaImage::new(*width, *height)))
        }
        Handle::Path(_, _) | Handle::Bytes(_, _) => {
            DynamicImage::ImageRgba8(RgbaImage::new(100, 100))
        }
    }
}
