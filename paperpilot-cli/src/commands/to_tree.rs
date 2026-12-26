use paperpilot_core::error::PdfError;
use std::path::PathBuf;

pub fn handle_to_tree_command(
    input: &PathBuf,
    output: &PathBuf,
    max_depth: Option<usize>,
    include_content: bool,
    format: &str,
    include_bbox: bool,
    include_counts: bool,
) -> Result<(), PdfError> {
    let input_bytes = std::fs::read(input).map_err(PdfError::IoError)?;

    let options = paperpilot_pdf::operations::to_tree::ToTreeOptions {
        max_depth,
        include_content,
        format: format.to_string(),
        include_bbox,
        include_counts,
        ..Default::default()
    };

    let output_bytes = paperpilot_pdf::operations::to_tree::to_tree_bytes(&input_bytes, &options)
        .map_err(|e| PdfError::Other(e.to_string()))?;

    std::fs::write(output, output_bytes).map_err(PdfError::IoError)?;

    eprintln!("ToTree complete.");
    Ok(())
}
