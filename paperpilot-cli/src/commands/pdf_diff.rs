use paperpilot_core::error::PdfError;
use std::path::PathBuf;

pub fn handle_pdf_diff_command(
    input: &PathBuf,
    output: &PathBuf,
) -> Result<(), PdfError> {
    let input_bytes = std::fs::read(input).map_err(PdfError::IoError)?;

    let options = paperpilot_pdf::operations::pdf_diff::PdfDiffOptions::default();

    let result = paperpilot_pdf::operations::pdf_diff::pdf_diff_bytes(&input_bytes, &input_bytes, &options)
        .map_err(|e| PdfError::Other(e.to_string()))?;
    let output_bytes = serde_json::to_vec_pretty(&result)
        .map_err(|e| PdfError::Other(e.to_string()))?;

    std::fs::write(output, output_bytes).map_err(PdfError::IoError)?;

    println!("PdfDiff complete.");
    Ok(())
}
