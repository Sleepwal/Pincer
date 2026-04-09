use crate::editor::DrawTool;

pub struct Toolbar;

impl Toolbar {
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
