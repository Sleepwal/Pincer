use egui::{Color32, Pos2};

#[derive(Clone, Debug, PartialEq)]
pub enum DrawTool {
    Pen,
    Arrow,
    Rectangle,
    Ellipse,
    Line,
    Text,
    Mosaic,
    Eraser,
}

impl DrawTool {
    pub fn label(&self) -> &'static str {
        match self {
            DrawTool::Pen => "画笔",
            DrawTool::Arrow => "箭头",
            DrawTool::Rectangle => "矩形",
            DrawTool::Ellipse => "椭圆",
            DrawTool::Line => "直线",
            DrawTool::Text => "文字",
            DrawTool::Mosaic => "马赛克",
            DrawTool::Eraser => "橡皮擦",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            DrawTool::Pen => "✏️",
            DrawTool::Arrow => "➡️",
            DrawTool::Rectangle => "⬜",
            DrawTool::Ellipse => "⭕",
            DrawTool::Line => "📏",
            DrawTool::Text => "🔤",
            DrawTool::Mosaic => "🟫",
            DrawTool::Eraser => "🧹",
        }
    }

    pub fn all() -> Vec<DrawTool> {
        vec![
            DrawTool::Pen,
            DrawTool::Arrow,
            DrawTool::Line,
            DrawTool::Rectangle,
            DrawTool::Ellipse,
            DrawTool::Text,
            DrawTool::Mosaic,
            DrawTool::Eraser,
        ]
    }
}

#[derive(Clone, Debug)]
pub struct DrawLayer {
    pub tool: DrawTool,
    pub points: Vec<Pos2>,
    pub color: Color32,
    pub stroke_width: f32,
    pub text_content: Option<String>,
    pub font_size: f32,
    pub filled: bool,
}

impl DrawLayer {
    pub fn new(tool: DrawTool, color: Color32, stroke_width: f32) -> Self {
        DrawLayer {
            tool,
            points: Vec::new(),
            color,
            stroke_width,
            text_content: None,
            font_size: 16.0,
            filled: false,
        }
    }

    pub fn with_text(tool: DrawTool, color: Color32, font_size: f32, text: String) -> Self {
        DrawLayer {
            tool,
            points: Vec::new(),
            color,
            stroke_width: 1.0,
            text_content: Some(text),
            font_size,
            filled: false,
        }
    }
}

const MAX_UNDO_STEPS: usize = 50;

#[derive(Clone, Debug)]
pub struct EditorState {
    pub current_tool: DrawTool,
    pub current_color: Color32,
    pub stroke_width: f32,
    pub font_size: f32,
    pub layers: Vec<DrawLayer>,
    pub undo_stack: Vec<Vec<DrawLayer>>,
    pub is_drawing: bool,
    pub text_input: String,
    pub filled: bool,
}

impl EditorState {
    pub fn new() -> Self {
        EditorState {
            current_tool: DrawTool::Pen,
            current_color: Color32::RED,
            stroke_width: 3.0,
            font_size: 16.0,
            layers: Vec::new(),
            undo_stack: Vec::new(),
            is_drawing: false,
            text_input: String::new(),
            filled: false,
        }
    }

    pub fn begin_stroke(&mut self, pos: Pos2) {
        if self.current_tool == DrawTool::Text {
            return;
        }
        self.save_undo();
        let mut layer = DrawLayer::new(self.current_tool.clone(), self.current_color, self.stroke_width);
        layer.filled = self.filled;
        layer.points.push(pos);
        self.layers.push(layer);
        self.is_drawing = true;
    }

    pub fn continue_stroke(&mut self, pos: Pos2) {
        if !self.is_drawing {
            return;
        }
        if let Some(layer) = self.layers.last_mut() {
            match layer.tool {
                DrawTool::Pen | DrawTool::Eraser | DrawTool::Mosaic => {
                    layer.points.push(pos);
                }
                DrawTool::Arrow | DrawTool::Rectangle | DrawTool::Ellipse | DrawTool::Line => {
                    if layer.points.len() >= 2 {
                        layer.points.pop();
                    }
                    layer.points.push(pos);
                }
                DrawTool::Text => {}
            }
        }
    }

    pub fn end_stroke(&mut self) {
        self.is_drawing = false;
    }

    pub fn add_text(&mut self, pos: Pos2, text: String) {
        if text.is_empty() {
            return;
        }
        self.save_undo();
        let mut layer = DrawLayer::with_text(DrawTool::Text, self.current_color, self.font_size, text);
        layer.points.push(pos);
        self.layers.push(layer);
    }

    pub fn undo(&mut self) {
        if !self.layers.is_empty() {
            self.undo_stack.push(self.layers.clone());
            self.layers.pop();
        }
    }

    pub fn redo(&mut self) {
        if let Some(state) = self.undo_stack.pop() {
            self.layers = state;
        }
    }

    pub fn clear(&mut self) {
        self.save_undo();
        self.layers.clear();
    }

    fn save_undo(&mut self) {
        self.undo_stack.push(self.layers.clone());
        if self.undo_stack.len() > MAX_UNDO_STEPS {
            self.undo_stack.remove(0);
        }
    }
}
