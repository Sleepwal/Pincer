use image::{DynamicImage, ImageFormat, RgbaImage};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum ExportFormat {
    Png,
    Jpeg,
}

impl ExportFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Png => "png",
            ExportFormat::Jpeg => "jpg",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ExportFormat::Png => "PNG",
            ExportFormat::Jpeg => "JPEG",
        }
    }

    pub fn all() -> Vec<ExportFormat> {
        vec![ExportFormat::Png, ExportFormat::Jpeg]
    }
}

pub struct ImageExporter;

impl ImageExporter {
    pub fn default_filename(format: &ExportFormat) -> String {
        let now = chrono::Local::now();
        format!(
            "Screenshot_{}.{}",
            now.format("%Y-%m-%d_%H-%M-%S"),
            format.extension()
        )
    }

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

    pub fn save_dialog(format: &ExportFormat) -> Option<PathBuf> {
        let filename = Self::default_filename(format);

        rfd::FileDialog::new()
            .set_file_name(&filename)
            .add_filter(format.name(), &[format.extension()])
            .save_file()
    }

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
