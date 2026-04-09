//! 编辑器工具栏组件。
//!
//! 显示绘图工具选择按钮、线宽滑块、颜色选择器和填充模式开关。

use crate::editor::DrawTool;

/// 工具栏 UI 组件。
///
/// 以水平布局显示所有可用的绘图工具按钮，
/// 以及线宽、颜色和填充等工具属性控件。
pub struct Toolbar;

impl Toolbar {
    /// 渲染工具栏 UI。
    ///
    /// 上排显示工具选择按钮（当前选中的工具前显示 ▶ 标记），
    /// 下排显示线宽滑块、颜色选择器和填充复选框。
    ///
    /// # 参数
    ///
    /// * `ui` - egui UI 上下文
    /// * `current_tool` - 当前选中的工具（可变引用，用户点击可更改）
    /// * `stroke_width` - 线条宽度（可变引用，1.0-20.0 px）
    /// * `color` - 绘图颜色（可变引用）
    /// * `filled` - 是否填充（可变引用）
    pub fn show(ui: &mut egui::Ui, current_tool: &mut DrawTool, stroke_width: &mut f32, color: &mut egui::Color32, filled: &mut bool) {
        ui.horizontal(|ui| {
            for tool in DrawTool::all() {
                let is_selected = *current_tool == tool;
                let label = if is_selected {
                    format!("▶ {}", tool.label())
                } else {
                    format!("  {}", tool.label())
                };

                if ui.selectable_label(is_selected, label).clicked() {
                    *current_tool = tool;
                }
            }
        });

        ui.separator();

        ui.horizontal(|ui| {
            ui.label("线宽:");
            ui.add(egui::Slider::new(stroke_width, 1.0..=20.0).text("px"));

            ui.separator();

            ui.label("颜色:");
            ui.color_edit_button_srgba(color);

            ui.separator();

            ui.checkbox(filled, "填充");
        });
    }
}
