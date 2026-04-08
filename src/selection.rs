use iced::widget::image::Handle;
use iced::{Point, Rectangle, Size as IcedSize};
use image::RgbaImage;

pub struct SelectionState {
    image_handle: Handle,
    image_width: u32,
    image_height: u32,
    raw_pixels: Vec<u8>,
    start_point: Option<Point>,
    current_point: Option<Point>,
    is_selecting: bool,
}

#[derive(Debug, Clone)]
pub enum SelectionMessage {
    StartSelection(Point),
    UpdateSelection(Point),
    EndSelection(Point),
    CancelSelection,
}

impl SelectionState {
    pub fn new(image_handle: Handle) -> Self {
        let (width, height, pixels) = extract_pixels(&image_handle);
        
        SelectionState {
            image_handle,
            image_width: width,
            image_height: height,
            raw_pixels: pixels,
            start_point: None,
            current_point: None,
            is_selecting: false,
        }
    }

    pub fn update(&mut self, message: SelectionMessage) {
        match message {
            SelectionMessage::StartSelection(point) => {
                self.start_point = Some(point);
                self.current_point = Some(point);
                self.is_selecting = true;
            }
            SelectionMessage::UpdateSelection(point) => {
                if self.is_selecting {
                    self.current_point = Some(point);
                }
            }
            SelectionMessage::EndSelection(_) => {
                self.is_selecting = false;
            }
            SelectionMessage::CancelSelection => {
                self.start_point = None;
                self.current_point = None;
                self.is_selecting = false;
            }
        }
    }

    pub fn get_selection_rect(&self) -> Option<Rectangle<f32>> {
        match (self.start_point, self.current_point) {
            (Some(start), Some(current)) => {
                let x = start.x.min(current.x);
                let y = start.y.min(current.y);
                let width = (start.x - current.x).abs();
                let height = (start.y - current.y).abs();

                Some(Rectangle::new(
                    Point::new(x, y),
                    IcedSize::new(width, height)
                ))
            }
            _ => None,
        }
    }

    pub fn get_cropped_image(&self) -> Option<Handle> {
        let rect = self.get_selection_rect()?;
        
        if rect.width < 1.0 || rect.height < 1.0 {
            return None;
        }

        use image::GenericImageView;
        
        let img = RgbaImage::from_raw(self.image_width, self.image_height, self.raw_pixels.clone())?;
        
        let crop_x = rect.x as u32;
        let crop_y = rect.y as u32;
        let crop_width = rect.width as u32;
        let crop_height = rect.height as u32;

        let cropped = img.view(
            crop_x.min(self.image_width),
            crop_y.min(self.image_height),
            crop_width.min(self.image_width.saturating_sub(crop_x)),
            crop_height.min(self.image_height.saturating_sub(crop_y)),
        ).to_image();

        Some(Handle::from_rgba(
            cropped.width(),
            cropped.height(),
            cropped.into_raw()
        ))
    }

    pub fn get_size_info(&self) -> Option<String> {
        let rect = self.get_selection_rect()?;
        Some(format!("{} x {}", rect.width as i32, rect.height as i32))
    }

    pub fn is_valid_selection(&self) -> bool {
        match self.get_selection_rect() {
            Some(rect) => rect.width >= 5.0 && rect.height >= 5.0,
            None => false,
        }
    }

    pub fn is_selecting(&self) -> bool {
        self.is_selecting
    }

    pub fn reset(&mut self) {
        self.start_point = None;
        self.current_point = None;
        self.is_selecting = false;
    }
    
    pub fn get_handle(&self) -> &Handle {
        &self.image_handle
    }
    
    pub fn get_full_image_handle(&self) -> Handle {
        Handle::from_rgba(self.image_width, self.image_height, self.raw_pixels.clone())
    }
}

fn extract_pixels(handle: &Handle) -> (u32, u32, Vec<u8>) {
    match handle {
        Handle::Rgba { width, height, pixels, .. } => {
            (*width, *height, pixels.to_vec())
        }
        _ => (100, 100, vec![0; 100 * 100 * 4]),
    }
}
