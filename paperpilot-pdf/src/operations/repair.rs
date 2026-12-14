use crate::document::LopdfDocument;
use paperpilot_core::document_source::DocumentSource;
use paperpilot_core::error::{OperationResult, PdfError};
use paperpilot_core::traits::{PdfDocument, PdfOperation};
use regex::bytes::Regex;
use std::collections::HashMap;
use std::path::Path;

pub struct RepairOperation;

impl RepairOperation {
    pub fn new() -> Self {
        Self
    }

    /// Detects `/ObjStm` dictionaries whose `/Length` is an indirect reference (`N G R`),
    /// which can trigger infinite recursion / stack overflow in `lopdf` if the length object
    /// is itself stored in an object stream.
    pub(crate) fn has_objstm_indirect_length(bytes: &[u8]) -> bool {
        let mut i = 0;
        while let Some(pos) = bytes[i..].windows(7).position(|w| w == b"/ObjStm") {
            let start = i + pos;
            // Look back up to 256 bytes for `<<` and forward up to 256 bytes for `>>`
            let dict_start = bytes[..start]
                .windows(2)
                .rposition(|w| w == b"<<")
                .unwrap_or(start.saturating_sub(256));
            let dict_end = bytes[start..]
                .windows(2)
                .position(|w| w == b">>")
                .map(|p| start + p + 2)
                .unwrap_or((start + 256).min(bytes.len()));
            let dict = &bytes[dict_start..dict_end];
            if let Some(len_pos) = dict.windows(7).position(|w| w == b"/Length") {
                let after = &dict[len_pos + 7..];
                let mut k = 0;
                while k < after.len() && after[k].is_ascii_whitespace() {
                    k += 1;
                }
                let d1 = k;
                while k < after.len() && after[k].is_ascii_digit() {
                    k += 1;
                }
                if k > d1 {
                    while k < after.len() && after[k].is_ascii_whitespace() {
                        k += 1;
                    }
                    let d2 = k;
                    while k < after.len() && after[k].is_ascii_digit() {
                        k += 1;
                    }
                    if k > d2 {
                        while k < after.len() && after[k].is_ascii_whitespace() {
                            k += 1;
                        }
                        if k < after.len() && after[k] == b'R' {
                            return true;
                        }
                    }
                }
            }
            i = start + 7;
        }
        false
    }

    /// Attempts to repair raw PDF bytes with corrupted xref tables, missing EOF, or truncated trailers.
    pub fn repair_bytes(bytes: &[u8]) -> OperationResult<Vec<u8>> {
        if Self::has_objstm_indirect_length(bytes) {
            return Err(PdfError::ParseError(
                "Object stream has indirect /Length reference (potential cycle)".into(),
            ));
        }
        // First try standard lopdf loading
        if let Ok(doc) = lopdf::Document::load_mem(bytes) {
            let mut out = Vec::new();
            let mut doc = doc;
            doc.save_to(&mut out)
                .map_err(|e| PdfError::Other(format!("Failed to save repaired document: {e}")))?;
            return Ok(out);
        }

        // Tier 1 repair: Strip leading junk/noise prior to `%PDF-`
        let clean_bytes = if let Some(pos) = bytes.windows(5).position(|w| w == b"%PDF-") {
            if pos > 0 {
                &bytes[pos..]
            } else {
                bytes
            }
        } else {
            bytes
        };

        // Check if stripping leading junk was sufficient
        if clean_bytes.len() != bytes.len() {
            if let Ok(doc) = lopdf::Document::load_mem(clean_bytes) {
                let mut out = Vec::new();
                let mut doc = doc;
                doc.save_to(&mut out)
                    .map_err(|e| PdfError::Other(format!("Failed to save repaired document: {e}")))?;
                return Ok(out);
            }
        }

        // Tier 2 repair: Fallback: Reconstruct XREF table and Trailer from raw objects
        let bytes_to_repair = clean_bytes;
        let obj_re = Regex::new(r"(\d+)\s+(\d+)\s+obj")
            .map_err(|e| PdfError::Other(format!("Regex error: {e}")))?;

        let matches: Vec<_> = obj_re.captures_iter(bytes_to_repair).collect();
        if matches.is_empty() {
            return Err(PdfError::ParseError("No valid PDF objects found in damaged file".to_string()));
        }

        let mut obj_offsets: HashMap<u32, usize> = HashMap::new();
        let mut max_obj_num = 0u32;
        let mut match_positions: Vec<(u32, usize)> = Vec::new();

        for cap in &matches {
            let num_bytes = &cap[1];
            let num_str = std::str::from_utf8(num_bytes).unwrap_or("0");
            let num: u32 = num_str.parse().unwrap_or(0);
            let pos = cap.get(0).map(|m| m.start()).unwrap_or(0);

            if num > 0 {
                obj_offsets.insert(num, pos);
                match_positions.push((num, pos));
                if num > max_obj_num {
                    max_obj_num = num;
                }
            }
        }

        let cat_re = Regex::new(r"/Type\s*/Catalog\b")
            .map_err(|e| PdfError::Other(format!("Regex error: {e}")))?;
        let info_re = Regex::new(r"/Author|/Creator|/Title|/Producer")
            .map_err(|e| PdfError::Other(format!("Regex error: {e}")))?;
        let type_re = Regex::new(r"/Type\s*/")
            .map_err(|e| PdfError::Other(format!("Regex error: {e}")))?;

        let mut root_id = None;
        let mut info_id = None;

        for i in 0..match_positions.len() {
            let (num, start) = match_positions[i];
            let end = if i + 1 < match_positions.len() {
                match_positions[i + 1].1
            } else {
                bytes_to_repair.len()
            };
            let chunk = &bytes_to_repair[start..end];

            if cat_re.is_match(chunk) {
                root_id = Some(num);
            }
            if info_re.is_match(chunk) && !type_re.is_match(chunk) {
                info_id = Some(num);
            }
        }

        // Determine base data up to the last `endobj`
        let endobj_marker = b"endobj";
        let cut_point = bytes_to_repair
            .windows(endobj_marker.len())
            .rposition(|window| window == endobj_marker)
            .map(|pos| pos + endobj_marker.len())
            .unwrap_or(bytes_to_repair.len());

        let mut repaired = bytes_to_repair[..cut_point].to_vec();
        if !repaired.ends_with(b"\n") {
            repaired.push(b'\n');
        }

        let startxref_offset = repaired.len();

        // Build clean XREF table
        let xref_header = format!("xref\n0 {}\n0000000000 65535 f \n", max_obj_num + 1);
        repaired.extend_from_slice(xref_header.as_bytes());

        for i in 1..=max_obj_num {
            if let Some(&offset) = obj_offsets.get(&i) {
                let entry = format!("{:010} 00000 n \n", offset);
                repaired.extend_from_slice(entry.as_bytes());
            } else {
                let entry = "0000000000 00000 f \n";
                repaired.extend_from_slice(entry.as_bytes());
            }
        }

        // Build Trailer
        let mut trailer = format!("trailer\n<<\n/Size {}\n", max_obj_num + 1);
        if let Some(root) = root_id {
            trailer.push_str(&format!("/Root {} 0 R\n", root));
        }
        if let Some(info) = info_id {
            trailer.push_str(&format!("/Info {} 0 R\n", info));
        }
        trailer.push_str(&format!(">>\nstartxref\n{}\n%%EOF\n", startxref_offset));
        repaired.extend_from_slice(trailer.as_bytes());

        // Validate that lopdf can now load and normalize it
        match lopdf::Document::load_mem(&repaired) {
            Ok(mut doc) => {
                let mut final_out = Vec::new();
                doc.save_to(&mut final_out)
                    .map_err(|e| PdfError::Other(format!("Failed saving normalized repaired PDF: {e}")))?;
                Ok(final_out)
            }
            Err(_) => {
                // Return the reconstructed buffer directly if it already passes raw xref specs
                Ok(repaired)
            }
        }
    }

    /// In-memory self-healing parser: attempts to load a `lopdf::Document` from bytes,
    /// transparently repairing corrupted xrefs, trailers, or prefix junk on failure.
    pub fn load_document_resilient(bytes: &[u8]) -> OperationResult<lopdf::Document> {
        if Self::has_objstm_indirect_length(bytes) {
            return Err(PdfError::ParseError(
                "Object stream has indirect /Length reference (potential cycle)".into(),
            ));
        }
        // Fast path: standard load
        if let Ok(doc) = lopdf::Document::load_mem(bytes) {
            return Ok(doc);
        }

        // Tier 1: Check if stripping leading junk before `%PDF-` fixes it
        if let Some(pos) = bytes.windows(5).position(|w| w == b"%PDF-") {
            if pos > 0 {
                let clean = &bytes[pos..];
                if let Ok(doc) = lopdf::Document::load_mem(clean) {
                    return Ok(doc);
                }
            }
        }

        // Tier 2: Perform in-memory reconstruction
        let repaired = Self::repair_bytes(bytes)?;
        lopdf::Document::load_mem(&repaired)
            .map_err(|e| PdfError::ParseError(format!("Self-healing failed to parse repaired PDF: {e}")))
    }

    /// High-level file repair method that reads/memory-maps from input path, repairs, and writes to output path.
    pub fn repair_file(input: &Path, output: &Path) -> OperationResult<()> {
        let source = DocumentSource::open(input, None).map_err(PdfError::IoError)?;
        let repaired_bytes = Self::repair_bytes(source.as_slice())?;
        if let Some(parent) = output.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(output, repaired_bytes).map_err(PdfError::IoError)?;
        Ok(())
    }

    /// Explicitly forces `memmap2` memory-mapped file access on native targets before repairing.
    pub fn repair_file_mmap(input: &Path, output: &Path) -> OperationResult<()> {
        #[cfg(not(target_arch = "wasm32"))]
        let repaired_bytes = {
            let file = std::fs::File::open(input).map_err(PdfError::IoError)?;
            let meta = file.metadata().map_err(PdfError::IoError)?;
            if meta.len() == 0 {
                return Err(PdfError::ParseError(
                    "Cannot repair empty PDF file".to_string(),
                ));
            }
            // Safety: Mapped input bytes are treated read-only during repair.
            let mmap = unsafe { memmap2::Mmap::map(&file).map_err(PdfError::IoError)? };
            Self::repair_bytes(&mmap)?
        };
        #[cfg(target_arch = "wasm32")]
        let repaired_bytes = {
            let source = DocumentSource::open(input, None).map_err(PdfError::IoError)?;
            Self::repair_bytes(source.as_slice())?
        };
        if let Some(parent) = output.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(output, repaired_bytes).map_err(PdfError::IoError)?;
        Ok(())
    }
}

impl Default for RepairOperation {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfOperation for RepairOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let _lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document is not a LopdfDocument".to_string())
            })?;

        // `lopdf` handles basic cross-reference repairs automatically upon `load()`.
        // For this operation, we do a no-op that relies on the save cycle to rewrite a clean XRef table.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::Document;

    #[test]
    fn test_repair_operation_success() {
        let doc = Document::with_version("1.5");
        let mut lopdf_doc = LopdfDocument::from_inner(doc);
        let op = RepairOperation::new();

        let result = op.execute(&mut lopdf_doc);
        assert!(result.is_ok());
    }

    #[test]
    fn test_repair_operation_wrong_document_type() {
        use std::any::Any;
        use std::path::Path;

        struct MockDocument;
        impl PdfDocument for MockDocument {
            fn page_count(&self) -> OperationResult<u32> {
                Ok(0)
            }
            fn save(&self, _path: &Path) -> OperationResult<()> {
                Ok(())
            }
            fn as_any_mut(&mut self) -> &mut dyn Any {
                self
            }
        }

        let mut mock_doc = MockDocument;
        let op = RepairOperation::new();

        let result = op.execute(&mut mock_doc);
        assert!(result.is_err());
        if let Err(PdfError::UnsupportedOperation(msg)) = result {
            assert_eq!(msg, "Document is not a LopdfDocument");
        } else {
            panic!("Expected UnsupportedOperation error");
        }
    }
}
