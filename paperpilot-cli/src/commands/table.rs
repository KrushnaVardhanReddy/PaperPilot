use paperpilot_core::error::PdfError;
use paperpilot_pdf::operations::table::{TableExtractOptions, extract_tables_source};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

pub fn execute(
    input: PathBuf,
    output: Option<PathBuf>,
    format: String,
    pages: String,
    include_bbox: bool,
) -> Result<(), PdfError> {
    let doc_source = Arc::new(super::open_document_source(&input)?);

    let options = TableExtractOptions {
        format: format.clone(),
        pages,
        include_bbox,
        ..Default::default()
    };

    let result = extract_tables_source(doc_source, &options)?;

    let out_str = if format.to_lowercase() == "csv" {
        result.csv_output.unwrap_or_default()
    } else {
        serde_json::to_string_pretty(&result).map_err(|e| PdfError::ParseError(e.to_string()))?
    };

    if let Some(out_path) = output {
        fs::write(&out_path, out_str).map_err(PdfError::IoError)?;
        println!("Extracted {} tables to {:?}", result.total_tables, out_path);
    } else {
        println!("{}", out_str);
    }

    Ok(())
}
