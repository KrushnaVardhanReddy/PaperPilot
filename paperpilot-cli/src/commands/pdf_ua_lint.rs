use paperpilot_core::error::PdfError;
use std::path::PathBuf;

pub fn handle_pdf_ua_lint_command(
    input: &PathBuf,
    output: &PathBuf,
) -> Result<(), PdfError> {
    let input_bytes = std::fs::read(input).map_err(PdfError::IoError)?;

    let result = paperpilot_pdf::operations::pdf_ua_lint::pdf_ua_lint_bytes(&input_bytes)
        .map_err(|e| PdfError::Other(e.to_string()))?;
    let output_bytes = serde_json::to_vec_pretty(&result)
        .map_err(|e| PdfError::Other(e.to_string()))?;

    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(PdfError::IoError)?;
    file.write_all(&output_bytes).map_err(PdfError::IoError)?;

    eprintln!("PdfUaLint complete.");
    Ok(())
}
