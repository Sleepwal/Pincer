use egui::{Pos2, Rect};

#[derive(Clone, Debug)]
pub struct SelectionRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl SelectionRect {
    pub fn from_points(start: Pos2, end: Pos2) -> Self {
        let min_x = start.x.min(end.x);
        let min_y = start.y.min(end.y);
        let max_x = start.x.max(end.x);
        let max_y = start.y.max(end.y);
        SelectionRect {
            x: min_x as i32,
            y: min_y as i32,
            width: (max_x - min_x) as u32,
            height: (max_y - min_y) as u32,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.width > 2 && self.height > 2
    }

    pub fn to_egui_rect(&self) -> Rect {
        Rect::from_min_max(
            Pos2::new(self.x as f32, self.y as f32),
            Pos2::new(
                (self.x + self.width as i32) as f32,
                (self.y + self.height as i32) as f32,
            ),
        )
    }
}

pub struct RectSelector {
    pub selecting: bool,
    pub start_pos: Option<Pos2>,
    pub current_pos: Option<Pos2>,
    pub selection: Option<SelectionRect>,
    pub confirmed: bool,
}

impl RectSelector {
    pub fn new() -> Self {
        RectSelector {
            selecting: false,
            start_pos: None,
            current_pos: None,
            selection: None,
            confirmed: false,
        }
    }

    pub fn reset(&mut self) {
        self.selecting = false;
        self.start_pos = None;
        self.current_pos = None;
        self.selection = None;
        self.confirmed = false;
    }
}
