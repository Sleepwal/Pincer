//! 矩形选区工具实现。
//!
//! 定义截图区域选择所需的数据结构和交互逻辑。
//! 选区坐标使用物理像素，与屏幕实际分辨率一致。

use egui::{Pos2, Rect};

/// 屏幕截图的矩形选区，使用物理像素坐标。
///
/// 表示用户在屏幕上划定的矩形区域，用于指定截图范围。
///
/// # 不变量
///
/// - `width` 和 `height` 必须大于 0 才构成有效选区
/// - 坐标相对于屏幕左上角（虚拟屏幕坐标系）
/// - 值可能超出显示器边界（由调用方负责裁剪）
///
/// # 坐标系
///
/// 对于 HiDPI 显示器，此处使用物理像素而非逻辑点。
/// egui 传入的鼠标坐标已经是物理像素，无需额外缩放。
#[derive(Clone, Debug)]
pub struct SelectionRect {
    /// 选区左上角 X 坐标（物理像素）。
    pub x: i32,
    /// 选区左上角 Y 坐标（物理像素）。
    pub y: i32,
    /// 选区宽度（物理像素），必须大于 0。
    pub width: u32,
    /// 选区高度（物理像素），必须大于 0。
    pub height: u32,
}

impl SelectionRect {
    /// 从两个鼠标位置点构造选区矩形。
    ///
    /// 自动处理任意方向的拖拽（从右下到左上等），
    /// 确保生成的矩形坐标始终合法。
    ///
    /// # 参数
    ///
    /// * `start` - 拖拽起始点
    /// * `end` - 拖拽结束点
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

    /// 检查选区是否有效（宽高均大于 2 像素）。
    ///
    /// 2 像素阈值用于过滤掉误触产生的极小选区。
    pub fn is_valid(&self) -> bool {
        self.width > 2 && self.height > 2
    }

    /// 将选区转换为 egui 的 `Rect`，用于 UI 渲染。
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

/// 矩形选区交互状态管理器。
///
/// 跟踪用户在选区视图中的拖拽操作，维护选区的起止位置和确认状态。
/// 由 `PincerApp::show_selection_view()` 直接操作其字段。
pub struct RectSelector {
    /// 是否正在拖拽选择中。
    pub selecting: bool,
    /// 拖拽起始位置。
    pub start_pos: Option<Pos2>,
    /// 当前鼠标位置（拖拽中实时更新）。
    pub current_pos: Option<Pos2>,
    /// 已完成的选区（拖拽释放后生成）。
    pub selection: Option<SelectionRect>,
    /// 用户是否已确认选区（双击或 Enter）。
    pub confirmed: bool,
}

impl RectSelector {
    /// 创建初始状态的选区管理器。
    pub fn new() -> Self {
        RectSelector {
            selecting: false,
            start_pos: None,
            current_pos: None,
            selection: None,
            confirmed: false,
        }
    }

    /// 重置所有选区状态，用于开始新的截图操作。
    pub fn reset(&mut self) {
        self.selecting = false;
        self.start_pos = None;
        self.current_pos = None;
        self.selection = None;
        self.confirmed = false;
    }
}
