//! 图片编辑工具模块。
//!
//! 定义截图编辑器中的绘图工具类型、图层结构和编辑状态管理。
//! 支持画笔、箭头、矩形、椭圆、直线、文字、马赛克和橡皮擦共 8 种工具。

pub mod tools;

pub use tools::{DrawLayer, DrawTool, EditorState};
