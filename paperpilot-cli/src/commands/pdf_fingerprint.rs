use paperpilot_core::error::PdfError;
use std::path::PathBuf;

pub fn handle_pdf_fingerprint_command(
    input: &PathBuf,
    output: &PathBuf,
) -> Result<(), PdfError> {
    let input_bytes = std::fs::read(input).map_err(PdfError::IoError)?;

    let mut options = paperpilot_pdf::operations::pdf_fingerprint::PdfFingerprintOptions::default();
    if options.recipient_id.is_empty() {
        options.recipient_id = "default".to_string();
    }

    let output_bytes = paperpilot_pdf::operations::pdf_fingerprint::pdf_fingerprint_embed_bytes(&input_bytes, &options)
        .map_err(|e| PdfError::Other(e.to_string()))?;

    std::fs::write(output, output_bytes).map_err(PdfError::IoError)?;

    println!("PdfFingerprint complete.");
    Ok(())
}
