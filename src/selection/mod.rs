//! 区域选择模块。
//!
//! 提供屏幕截图时的矩形选区功能，支持拖拽绘制、尺寸提示和确认操作。

pub mod rect_selector;

pub use rect_selector::{RectSelector, SelectionRect};
