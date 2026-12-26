use paperpilot_core::error::PdfError;
use std::path::PathBuf;

pub fn handle_ocr_image_command(
    input: &PathBuf,
    output: &PathBuf,
    language: Option<&str>,
) -> Result<(), PdfError> {
    let input_bytes = std::fs::read(input).map_err(PdfError::IoError)?;
    let options = paperpilot_pdf::operations::ocr_image::OcrImageOptions {
        language: language.map(str::to_string),
    };
    let text = paperpilot_pdf::operations::ocr_image::ocr_image_bytes(&input_bytes, &options)
        .map_err(|e| PdfError::Other(e.to_string()))?;

    std::fs::write(output, text.as_bytes()).map_err(PdfError::IoError)?;
    if !std::env::args().any(|a| a == "--json") {
        println!("{text}");
    }
    Ok(())
}
