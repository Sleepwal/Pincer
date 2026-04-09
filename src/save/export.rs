//! 图片导出核心实现。
//!
//! 提供 PNG/JPEG 编码保存、原生保存对话框和剪贴板复制功能。
//! JPEG 导出时会自动将 RGBA 转换为 RGB（去除 Alpha 通道），
//! 因为 JPEG 格式不支持透明度。

use image::{DynamicImage, ImageFormat, RgbaImage};
use std::path::PathBuf;

/// 图片导出格式。
#[derive(Clone, Debug, PartialEq)]
pub enum ExportFormat {
    /// PNG 无损格式，支持透明度。
    Png,
    /// JPEG 有损格式，不支持透明度，可调节压缩质量。
    Jpeg,
}

impl ExportFormat {
    /// 获取格式的文件扩展名。
    pub fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Png => "png",
            ExportFormat::Jpeg => "jpg",
        }
    }

    /// 获取格式的显示名称。
    pub fn name(&self) -> &'static str {
        match self {
            ExportFormat::Png => "PNG",
            ExportFormat::Jpeg => "JPEG",
        }
    }

    /// 获取所有支持的导出格式。
    pub fn all() -> Vec<ExportFormat> {
        vec![ExportFormat::Png, ExportFormat::Jpeg]
    }
}

/// 图片导出工具，提供静态方法进行保存和剪贴板操作。
pub struct ImageExporter;

impl ImageExporter {
    /// 根据格式生成默认文件名。
    ///
    /// 格式为 `Screenshot_YYYY-MM-DD_HH-MM-SS.ext`，
    /// 使用本地时间戳确保文件名唯一性。
    ///
    /// # 参数
    ///
    /// * `format` - 导出格式，决定文件扩展名
    pub fn default_filename(format: &ExportFormat) -> String {
        let now = chrono::Local::now();
        format!(
            "Screenshot_{}.{}",
            now.format("%Y-%m-%d_%H-%M-%S"),
            format.extension()
        )
    }

    /// 将图片保存到指定路径。
    ///
    /// PNG 格式直接保存；JPEG 格式自动将 RGBA 转换为 RGB
    /// （JPEG 不支持 Alpha 通道），并使用指定的压缩质量。
    ///
    /// # 参数
    ///
    /// * `image` - 要保存的 RGBA 图像
    /// * `path` - 保存路径
    /// * `format` - 导出格式
    /// * `jpeg_quality` - JPEG 压缩质量（1-100），仅 JPEG 格式有效
    ///
    /// # 错误
    ///
    /// - 文件创建失败（权限不足、路径无效等）
    /// - 编码写入失败
    pub fn save(
        image: &RgbaImage,
        path: &PathBuf,
        format: &ExportFormat,
        jpeg_quality: u8,
    ) -> Result<(), String> {
        let dynamic = DynamicImage::ImageRgba8(image.clone());

        match format {
            ExportFormat::Png => dynamic
                .save_with_format(path, ImageFormat::Png)
                .map_err(|e| format!("Failed to save PNG: {e}")),
            ExportFormat::Jpeg => {
                // JPEG 不支持 Alpha 通道，需转换为 RGB
                let rgb = dynamic.to_rgb8();
                let jpeg_dynamic = DynamicImage::ImageRgb8(rgb);
                let file = std::fs::File::create(path)
                    .map_err(|e| format!("Failed to create file: {e}"))?;
                let mut buf = std::io::BufWriter::new(file);
                let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, jpeg_quality);
                jpeg_dynamic
                    .write_with_encoder(encoder)
                    .map_err(|e| format!("Failed to save JPEG: {e}"))
            }
        }
    }

    /// 弹出原生文件保存对话框。
    ///
    /// 预填带时间戳的默认文件名，并按指定格式过滤文件类型。
    ///
    /// # 参数
    ///
    /// * `format` - 默认导出格式，决定文件过滤器和默认扩展名
    ///
    /// # 返回值
    ///
    /// 用户选择保存路径返回 `Some(PathBuf)`，取消对话框返回 `None`。
    pub fn save_dialog(format: &ExportFormat) -> Option<PathBuf> {
        let filename = Self::default_filename(format);

        rfd::FileDialog::new()
            .set_file_name(&filename)
            .add_filter(format.name(), &[format.extension()])
            .save_file()
    }

    /// 将图片复制到系统剪贴板。
    ///
    /// # 参数
    ///
    /// * `image` - 要复制的 RGBA 图像
    ///
    /// # 错误
    ///
    /// - 剪贴板打开失败（被其他应用占用）
    /// - 写入剪贴板失败
    pub fn copy_to_clipboard(image: &RgbaImage) -> Result<(), String> {
        let mut clipboard = arboard::Clipboard::new()
            .map_err(|e| format!("Failed to open clipboard: {e}"))?;
        let dynamic = DynamicImage::ImageRgba8(image.clone());
        let rgba = dynamic.to_rgba8();
        clipboard
            .set_image(arboard::ImageData {
                width: rgba.width() as usize,
                height: rgba.height() as usize,
                bytes: rgba.into_raw().into(),
            })
            .map_err(|e| format!("Failed to copy to clipboard: {e}"))
    }
}
