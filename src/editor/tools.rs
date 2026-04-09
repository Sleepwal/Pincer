//! 编辑工具定义与状态管理。
//!
//! 包含绘图工具枚举、图层数据结构和编辑器状态管理器。
//! 编辑器采用图层叠加模型：每个绘图操作生成一个 `DrawLayer`，
//! 渲染时按顺序叠加在截图底图之上。

use egui::{Color32, Pos2};

/// 绘图工具类型枚举。
///
/// 定义截图编辑器中可用的 8 种标注工具。
/// 每种工具有不同的交互模式和渲染逻辑。
#[derive(Clone, Debug, PartialEq)]
pub enum DrawTool {
    /// 自由画笔，记录鼠标轨迹点序列。
    Pen,
    /// 箭头标注，两点确定方向和长度。
    Arrow,
    /// 矩形框，支持描边和填充模式。
    Rectangle,
    /// 椭圆框，由外接矩形确定。
    Ellipse,
    /// 直线，两点连线。
    Line,
    /// 文字标注，点击定位后输入文本。
    Text,
    /// 马赛克，对选定区域进行像素化模糊。
    Mosaic,
    /// 橡皮擦，移除指定位置的图层。
    Eraser,
}

impl DrawTool {
    /// 获取工具的中文显示名称。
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

    /// 获取工具的 Emoji 图标。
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

    /// 获取所有可用工具的列表（按工具栏显示顺序）。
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

/// 单个绘图图层，记录一次绘图操作的所有信息。
///
/// 每次用户完成一次绘图操作（如画一条线、添加一段文字），
/// 就会生成一个 `DrawLayer` 实例。所有图层按顺序叠加渲染在截图之上。
///
/// # 点集语义
///
/// 不同工具对 `points` 字段的使用方式不同：
/// - **画笔/马赛克/橡皮擦**：记录鼠标轨迹的所有采样点
/// - **箭头/直线/矩形/椭圆**：仅使用前两个点（起点和终点），
///   拖拽过程中实时替换第二个点
/// - **文字**：仅使用第一个点作为文字定位点
#[derive(Clone, Debug)]
pub struct DrawLayer {
    /// 使用的绘图工具类型。
    pub tool: DrawTool,
    /// 绘图采样点序列（图像坐标系，非屏幕坐标）。
    pub points: Vec<Pos2>,
    /// 绘图颜色。
    pub color: Color32,
    /// 线条宽度（像素）。
    pub stroke_width: f32,
    /// 文字内容（仅 `DrawTool::Text` 使用）。
    pub text_content: Option<String>,
    /// 文字字号（像素，仅 `DrawTool::Text` 使用）。
    pub font_size: f32,
    /// 是否填充（仅矩形和椭圆有效）。
    pub filled: bool,
}

impl DrawLayer {
    /// 创建形状类工具的图层。
    ///
    /// # 参数
    ///
    /// * `tool` - 绘图工具类型
    /// * `color` - 绘图颜色
    /// * `stroke_width` - 线条宽度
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

    /// 创建文字工具的图层。
    ///
    /// # 参数
    ///
    /// * `tool` - 应为 `DrawTool::Text`
    /// * `color` - 文字颜色
    /// * `font_size` - 字号（像素）
    /// * `text` - 文字内容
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

/// 撤销栈最大深度。
///
/// 超过此限制时，最早的历史状态将被丢弃。
const MAX_UNDO_STEPS: usize = 50;

/// 编辑器状态管理器，维护当前工具、图层列表和撤销/重做栈。
///
/// # 撤销/重做机制
///
/// - 每次开始新的绘图操作前，当前图层快照被压入 `undo_stack`
/// - `undo()` 将当前完整图层列表压入撤销栈，然后移除最后一个图层
/// - `redo()` 从撤销栈恢复最近一次快照
/// - 撤销栈最多保留 `MAX_UNDO_STEPS` 条历史记录
#[derive(Clone, Debug)]
pub struct EditorState {
    /// 当前选中的绘图工具。
    pub current_tool: DrawTool,
    /// 当前绘图颜色。
    pub current_color: Color32,
    /// 当前线条宽度。
    pub stroke_width: f32,
    /// 当前文字字号。
    pub font_size: f32,
    /// 所有已完成的绘图图层。
    pub layers: Vec<DrawLayer>,
    /// 撤销历史栈，存储每次操作前的图层快照。
    pub undo_stack: Vec<Vec<DrawLayer>>,
    /// 是否正在拖拽绘图。
    pub is_drawing: bool,
    /// 文字工具的输入缓冲区。
    pub text_input: String,
    /// 是否启用填充模式（矩形/椭圆）。
    pub filled: bool,
}

impl EditorState {
    /// 创建默认状态的编辑器。
    ///
    /// 默认工具为画笔，颜色为红色，线宽 3px。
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

    /// 开始一次绘图笔画。
    ///
    /// 保存当前状态到撤销栈，创建新图层并记录起始点。
    /// 文字工具不使用笔画机制，调用此方法会被忽略。
    ///
    /// # 参数
    ///
    /// * `pos` - 笔画起始点（图像坐标系）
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

    /// 继续绘图笔画，更新当前图层的采样点。
    ///
    /// 对于画笔类工具，追加新采样点；对于形状类工具，替换终点。
    ///
    /// # 参数
    ///
    /// * `pos` - 当前鼠标位置（图像坐标系）
    pub fn continue_stroke(&mut self, pos: Pos2) {
        if !self.is_drawing {
            return;
        }
        if let Some(layer) = self.layers.last_mut() {
            match layer.tool {
                // 画笔类：追加轨迹点
                DrawTool::Pen | DrawTool::Eraser | DrawTool::Mosaic => {
                    layer.points.push(pos);
                }
                // 形状类：替换终点实现实时预览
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

    /// 结束当前绘图笔画。
    pub fn end_stroke(&mut self) {
        self.is_drawing = false;
    }

    /// 在指定位置添加文字标注。
    ///
    /// 如果文字内容为空则忽略。
    ///
    /// # 参数
    ///
    /// * `pos` - 文字定位点（图像坐标系）
    /// * `text` - 文字内容
    pub fn add_text(&mut self, pos: Pos2, text: String) {
        if text.is_empty() {
            return;
        }
        self.save_undo();
        let mut layer = DrawLayer::with_text(DrawTool::Text, self.current_color, self.font_size, text);
        layer.points.push(pos);
        self.layers.push(layer);
    }

    /// 撤销最后一次绘图操作。
    ///
    /// 将当前图层列表压入撤销栈，然后移除最后一个图层。
    pub fn undo(&mut self) {
        if !self.layers.is_empty() {
            self.undo_stack.push(self.layers.clone());
            self.layers.pop();
        }
    }

    /// 重做最近一次撤销的操作。
    ///
    /// 从撤销栈恢复最近一次快照，替换当前图层列表。
    pub fn redo(&mut self) {
        if let Some(state) = self.undo_stack.pop() {
            self.layers = state;
        }
    }

    /// 清除所有绘图图层。
    ///
    /// 清除前会保存当前状态到撤销栈，支持撤销此操作。
    pub fn clear(&mut self) {
        self.save_undo();
        self.layers.clear();
    }

    /// 将当前图层快照保存到撤销栈。
    ///
    /// 超过 `MAX_UNDO_STEPS` 限制时，丢弃最早的历史记录。
    fn save_undo(&mut self) {
        self.undo_stack.push(self.layers.clone());
        if self.undo_stack.len() > MAX_UNDO_STEPS {
            self.undo_stack.remove(0);
        }
    }
}
