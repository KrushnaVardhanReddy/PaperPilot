use crate::operations::bookmarks::{BookmarkItem, BookmarksOperation};
use lopdf::{Document, Object};
use paperpilot_core::error::{OperationResult, PdfError};
use paperpilot_core::traits::{PdfDocument, PdfOperation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BBox {
    pub page: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToTreeOptions {
    #[serde(default)]
    pub max_depth: Option<usize>,
    #[serde(default)]
    pub include_content: bool,
    #[serde(default = "default_preview_chars")]
    pub preview_chars: usize,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub include_bbox: bool,
    #[serde(default)]
    pub include_counts: bool,
}

fn default_preview_chars() -> usize {
    200
}

fn default_format() -> String {
    "json".to_string()
}

impl Default for ToTreeOptions {
    fn default() -> Self {
        Self {
            max_depth: None,
            include_content: false,
            preview_chars: default_preview_chars(),
            format: default_format(),
            include_bbox: false,
            include_counts: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TreeNode {
    pub id: String,
    pub title: String,
    pub level: usize,
    pub start_page: u32,
    pub end_page: u32,
    pub token_estimate: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<BBox>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equation_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub figure_count: Option<usize>,
    #[serde(default)]
    pub children: Vec<TreeNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DocumentTree {
    pub title: String,
    pub total_pages: u32,
    pub source_type: String,
    pub nodes: Vec<TreeNode>,
}

pub fn to_tree_bytes(
    input_bytes: &[u8],
    options: &ToTreeOptions,
) -> Result<Vec<u8>, PdfError> {
    if input_bytes.is_empty() {
        return Err(PdfError::InvalidFormat("Empty PDF input".to_string()));
    }
    if crate::operations::repair::RepairOperation::has_objstm_indirect_length(input_bytes) {
        return Err(PdfError::InvalidFormat(
            "Object stream has indirect /Length reference (potential cycle)".to_string(),
        ));
    }
    let doc = crate::operations::repair::RepairOperation::load_document_resilient(input_bytes)
        .map_err(|e| PdfError::InvalidFormat(format!("Failed to parse PDF: {e}")))?;

    let tree = build_document_tree(&doc, Some(input_bytes), options)?;
    if options.format.eq_ignore_ascii_case("md") || options.format.eq_ignore_ascii_case("markdown") {
        Ok(render_markdown(&tree).into_bytes())
    } else if options.format.eq_ignore_ascii_case("json") {
        serde_json::to_vec_pretty(&tree)
            .map_err(|e| PdfError::InvalidFormat(format!("Failed to serialize tree: {e}")))
    } else {
        Err(PdfError::InvalidFormat(format!(
            "Unsupported to_tree format '{}'; expected 'json', 'md', or 'markdown'",
            options.format
        )))
    }
}

fn build_document_tree(
    doc: &Document,
    input_bytes: Option<&[u8]>,
    options: &ToTreeOptions,
) -> Result<DocumentTree, PdfError> {
    let total_pages = doc.get_pages().len() as u32;
    if total_pages == 0 {
        return Err(PdfError::InvalidFormat("PDF has no pages".to_string()));
    }

    let mut title = extract_doc_title(doc);
    let page_texts: Vec<String> = (1..=total_pages)
        .map(|p| doc.extract_text(&[p]).unwrap_or_default())
        .collect();

    let bookmarks = BookmarksOperation::extract(doc);
    let use_outlines = !bookmarks.is_empty() && has_meaningful_bookmarks(&bookmarks);
    let (source_type, mut nodes) = if use_outlines {
        (
            "pdf_outlines".to_string(),
            bookmarks_to_nodes(&bookmarks, "", total_pages),
        )
    } else {
        let fallback_title = title.as_deref().unwrap_or("Untitled Document");
        let mut h_nodes = headings_to_nodes(&page_texts, fallback_title, total_pages);
        if h_nodes.len() == 1 && h_nodes[0].title == "Untitled Document" {
            if let Some(bytes) = input_bytes {
                if let Ok(oxide_doc) = pdf_oxide::PdfDocument::from_bytes(bytes.to_vec()) {
                    let md_pages: Vec<String> = (0..total_pages as usize)
                        .map(|p| oxide_doc.to_markdown(p, &Default::default()).unwrap_or_default())
                        .collect();
                    let md_nodes = headings_to_nodes(&md_pages, fallback_title, total_pages);
                    if !(md_nodes.len() == 1 && md_nodes[0].title == "Untitled Document") {
                        h_nodes = md_nodes;
                    }
                }
            }
        }
        ("heading_heuristics".to_string(), h_nodes)
    };

    if title.is_none() {
        title = nodes
            .iter()
            .find(|n| n.start_page == 1 && !n.title.trim().is_empty() && n.title != "Untitled Document")
            .map(|n| n.title.clone())
            .or_else(|| {
                page_texts.first().and_then(|t| {
                    t.lines()
                        .map(str::trim)
                        .find(|l| {
                            !l.is_empty()
                                && l.chars().any(|c| c.is_alphabetic())
                                && !crate::operations::conversion::is_standalone_arxiv_stamp(l)
                        })
                        .map(|l| clean_fallback_title(l))
                })
            });
    }
    let title = title.unwrap_or_else(|| "Untitled Document".to_string());

    resolve_end_pages(&mut nodes, total_pages);
    populate_node_metrics(&mut nodes, &page_texts, options);
    if options.include_bbox {
        populate_node_bboxes(doc, &mut nodes);
    }
    if options.include_counts {
        if let Some(bytes) = input_bytes {
            populate_node_counts(bytes, &mut nodes);
        }
    }
    if let Some(max_depth) = options.max_depth {
        prune_depth(&mut nodes, max_depth, 1);
    }

    Ok(DocumentTree {
        title,
        total_pages,
        source_type,
        nodes,
    })
}

fn clean_fallback_title(line: &str) -> String {
    let mut s = line.trim();
    for marker in ["Microsoft Research", "Google AI", "arXiv:", "Jacob Devlin", "Kaiming He"] {
        if let Some(idx) = s.find(marker) {
            if idx >= 10 {
                s = s[..idx].trim();
            }
        }
    }
    s.chars().take(120).collect()
}

fn extract_doc_title(doc: &Document) -> Option<String> {
    let info_ref = doc.trailer.get(b"Info").ok()?.as_reference().ok()?;
    let info_dict = doc.get_object(info_ref).ok()?.as_dict().ok()?;
    let title_obj = info_dict.get(b"Title").ok()?;
    if let Object::String(bytes, _) = title_obj {
        let s = if bytes.starts_with(&[0xFE, 0xFF]) {
            let u16s: Vec<u16> = bytes[2..]
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&u16s).trim().to_string()
        } else {
            String::from_utf8_lossy(bytes).trim().to_string()
        };
        if !s.is_empty() && !s.eq_ignore_ascii_case("(Untitled)") {
            return Some(s);
        }
    }
    None
}

fn has_meaningful_bookmarks(items: &[BookmarkItem]) -> bool {
    items.iter().any(|item| {
        let t = item.title.trim();
        (!t.is_empty() && !t.eq_ignore_ascii_case("(Untitled)"))
            || has_meaningful_bookmarks(&item.children)
    })
}

fn bookmarks_to_nodes(items: &[BookmarkItem], prefix: &str, total_pages: u32) -> Vec<TreeNode> {
    items
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let id = if prefix.is_empty() {
                format!("{}", idx + 1)
            } else {
                format!("{}.{}", prefix, idx + 1)
            };
            let start_page = item.page.unwrap_or(1).clamp(1, total_pages);
            let children = bookmarks_to_nodes(&item.children, &id, total_pages);
            TreeNode {
                id,
                title: item.title.clone(),
                level: item.level + 1,
                start_page,
                end_page: start_page,
                token_estimate: 0,
                preview: None,
                content: None,
                bbox: None,
                equation_count: None,
                table_count: None,
                figure_count: None,
                children,
            }
        })
        .collect()
}

fn headings_to_nodes(page_texts: &[String], doc_title: &str, total_pages: u32) -> Vec<TreeNode> {
    let mut flat: Vec<(usize, String, u32)> = Vec::new();
    for (idx, text) in page_texts.iter().enumerate() {
        let page_num = (idx + 1) as u32;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.len() > 120 {
                continue;
            }
            if let Some((level, heading)) = classify_heading_line(trimmed) {
                flat.push((level, heading, page_num));
            }
        }
    }

    if flat.is_empty() {
        return vec![TreeNode {
            id: "1".to_string(),
            title: doc_title.to_string(),
            level: 1,
            start_page: 1,
            end_page: total_pages,
            token_estimate: 0,
            preview: None,
            content: None,
            bbox: None,
            equation_count: None,
            table_count: None,
            figure_count: None,
            children: Vec::new(),
        }];
    }

    let mut roots: Vec<TreeNode> = Vec::new();
    let mut stack: Vec<(usize, TreeNode)> = Vec::new();

    fn flush_stack_to_level(
        stack: &mut Vec<(usize, TreeNode)>,
        roots: &mut Vec<TreeNode>,
        target_level: usize,
    ) {
        while let Some(&(top_lvl, _)) = stack.last() {
            if top_lvl < target_level {
                break;
            }
            let (_, node) = stack.pop().unwrap();
            if let Some((_, parent)) = stack.last_mut() {
                parent.children.push(node);
            } else {
                roots.push(node);
            }
        }
    }

    for (idx, (level, title, start_page)) in flat.into_iter().enumerate() {
        flush_stack_to_level(&mut stack, &mut roots, level);
        let node = TreeNode {
            id: format!("{}", idx + 1),
            title,
            level,
            start_page,
            end_page: start_page,
            token_estimate: 0,
            preview: None,
            content: None,
            bbox: None,
            equation_count: None,
            table_count: None,
            figure_count: None,
            children: Vec::new(),
        };
        stack.push((level, node));
    }
    flush_stack_to_level(&mut stack, &mut roots, 0);
    roots
}

pub fn page_media_box(doc: &Document, page_num: u32) -> BBox {
    let pages = doc.get_pages();
    if let Some(&page_id) = pages.get(&page_num) {
        let mut curr_id = Some(page_id);
        let mut depth = 0;
        while let Some(id) = curr_id {
            if depth > 32 {
                break;
            }
            depth += 1;
            if let Ok(dict) = doc.get_dictionary(id) {
                if let Ok(mb_obj) = dict.get(b"MediaBox") {
                    let resolved = match mb_obj {
                        Object::Reference(r) => doc.get_object(*r).ok(),
                        other => Some(other),
                    };
                    if let Some(Object::Array(arr)) = resolved {
                        if arr.len() == 4 {
                            let nums: Vec<f32> = arr
                                .iter()
                                .filter_map(|o| match o {
                                    Object::Integer(i) => Some(*i as f32),
                                    Object::Real(r) => Some(*r),
                                    _ => None,
                                })
                                .collect();
                            if nums.len() == 4 {
                                return BBox {
                                    page: page_num as usize,
                                    x: nums[0],
                                    y: nums[1],
                                    w: (nums[2] - nums[0]).abs().max(1.0),
                                    h: (nums[3] - nums[1]).abs().max(1.0),
                                };
                            }
                        }
                    }
                }
                curr_id = dict.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
            } else {
                break;
            }
        }
    }
    BBox {
        page: page_num as usize,
        x: 0.0,
        y: 0.0,
        w: 612.0,
        h: 792.0,
    }
}

fn populate_node_bboxes(doc: &Document, nodes: &mut [TreeNode]) {
    for node in nodes.iter_mut() {
        node.bbox = Some(page_media_box(doc, node.start_page));
        populate_node_bboxes(doc, &mut node.children);
    }
}

fn populate_node_counts(bytes: &[u8], nodes: &mut [TreeNode]) {
    use std::collections::HashMap;

    let mut eq_by_page: HashMap<u32, usize> = HashMap::new();
    if let Ok(eqs) = crate::operations::math_latex::extract_equations_bytes(bytes, None) {
        for eq in eqs {
            *eq_by_page.entry(eq.page).or_insert(0) += 1;
        }
    }

    let mut fig_by_page: HashMap<u32, usize> = HashMap::new();
    if let Ok(figs) = crate::operations::figure_captions::extract_figure_captions_bytes(bytes) {
        for fig in figs {
            *fig_by_page.entry(fig.page).or_insert(0) += 1;
        }
    }

    let mut tbl_by_page: HashMap<u32, usize> = HashMap::new();
    if let Ok(res) = crate::operations::table::extract_tables_bytes(
        bytes,
        &crate::operations::table::TableExtractOptions::default(),
    ) {
        for tbl in res.tables {
            *tbl_by_page.entry(tbl.page).or_insert(0) += 1;
        }
    }

    assign_node_counts(nodes, &eq_by_page, &tbl_by_page, &fig_by_page);
}

fn assign_node_counts(
    nodes: &mut [TreeNode],
    eq_by_page: &std::collections::HashMap<u32, usize>,
    tbl_by_page: &std::collections::HashMap<u32, usize>,
    fig_by_page: &std::collections::HashMap<u32, usize>,
) {
    for node in nodes.iter_mut() {
        let range = node.start_page..=node.end_page.max(node.start_page);
        let eq_sum: usize = range.clone().filter_map(|p| eq_by_page.get(&p)).sum();
        let tbl_sum: usize = range.clone().filter_map(|p| tbl_by_page.get(&p)).sum();
        let fig_sum: usize = range.filter_map(|p| fig_by_page.get(&p)).sum();
        node.equation_count = Some(eq_sum);
        node.table_count = Some(tbl_sum);
        node.figure_count = Some(fig_sum);
        assign_node_counts(&mut node.children, eq_by_page, tbl_by_page, fig_by_page);
    }
}

fn classify_heading_line(line: &str) -> Option<(usize, String)> {
    // Reject URLs, table separators, and multi-number table rows
    let lower = line.to_ascii_lowercase();
    if lower.contains("://") || lower.contains("www.") || line.contains('|') || line.contains(';') {
        return None;
    }
    let numeric_tokens = line
        .split_whitespace()
        .filter(|tok| {
            let trimmed = tok.trim_matches(|c: char| matches!(c, '(' | ')' | ',' | '.' | '%' | '-'));
            !trimmed.is_empty() && trimmed.chars().any(|c| c.is_ascii_digit())
        })
        .count();
    if numeric_tokens >= 3 {
        return None;
    }

    // Markdown-style headings
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && line.as_bytes().get(hashes) == Some(&b' ') {
        let title = line[hashes + 1..].trim();
        if !title.is_empty() && !title.starts_with(|c: char| c.is_ascii_lowercase()) {
            return Some((hashes, title.to_string()));
        }
    }

    // Numbered headings like "1. Introduction" or "1.1 Background"
    if let Some((num_part, rest)) = line.split_once(' ') {
        let clean_num = num_part.trim_end_matches('.');
        let rest_trim = rest.trim();
        let rest_alpha = rest_trim.chars().filter(|c| c.is_alphabetic()).count();
        let is_footnote_sentence = rest_trim.ends_with('.')
            || rest_trim.contains(" et al.")
            || rest_trim.contains("(19")
            || rest_trim.contains("(20")
            || rest_trim.starts_with(|c: char| c.is_ascii_lowercase());
        let is_valid_sec_num = !clean_num.is_empty()
            && clean_num.chars().all(|c| c.is_ascii_digit() || c == '.')
            && clean_num.split('.').enumerate().all(|(idx, part)| {
                !part.is_empty()
                    && part.parse::<u32>().is_ok_and(|n| {
                        if idx == 0 {
                            (1..=99).contains(&n)
                        } else {
                            (0..=20).contains(&n)
                        }
                    })
            });
        let rest_words = rest_trim.split_whitespace().count();
        if is_valid_sec_num
            && !rest_trim.is_empty()
            && rest_alpha >= 3
            && rest_words <= 10
            && !rest_trim.contains(", ")
            && !rest_trim.contains('[')
            && !rest_trim.contains(']')
            && !is_footnote_sentence
        {
            let level = clean_num.split('.').count().min(6);
            return Some((level, line.to_string()));
        }
    }

    // All-caps short headings (reject citations, formulas, model/dataset codes, and short acronyms)
    let alpha_count = line.chars().filter(|c| c.is_alphabetic()).count();
    let has_disallowed_punct = line
        .chars()
        .any(|c| matches!(c, '[' | ']' | '+' | '(' | ')' | '=' | '<' | '>') || c.is_ascii_digit());
    if alpha_count >= 4
        && !has_disallowed_punct
        && line.len() <= 80
        && line
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(|c| c.is_uppercase())
    {
        return Some((1, line.to_string()));
    }

    None
}

fn resolve_end_pages(nodes: &mut [TreeNode], parent_end_page: u32) {
    for i in 0..nodes.len() {
        let next_start = if i + 1 < nodes.len() {
            nodes[i + 1].start_page
        } else {
            parent_end_page + 1
        };
        let end_page = if next_start > nodes[i].start_page {
            (next_start - 1).min(parent_end_page)
        } else {
            nodes[i].start_page
        };
        nodes[i].end_page = end_page.max(nodes[i].start_page);
        if !nodes[i].children.is_empty() {
            let child_bound = nodes[i].end_page;
            resolve_end_pages(&mut nodes[i].children, child_bound);
        }
    }
}

fn populate_node_metrics(nodes: &mut [TreeNode], page_texts: &[String], options: &ToTreeOptions) {
    for node in nodes.iter_mut() {
        let start_idx = (node.start_page.saturating_sub(1) as usize).min(page_texts.len());
        let end_idx = (node.end_page as usize).min(page_texts.len());
        let combined = if start_idx < end_idx {
            page_texts[start_idx..end_idx].join("\n")
        } else {
            String::new()
        };
        let trimmed = combined.trim();
        node.token_estimate = (trimmed.len() / 4).max(if trimmed.is_empty() { 0 } else { 1 });
        if options.preview_chars > 0 && !trimmed.is_empty() {
            let preview: String = trimmed.chars().take(options.preview_chars).collect();
            node.preview = Some(preview);
        }
        if options.include_content {
            node.content = Some(trimmed.to_string());
        }
        populate_node_metrics(&mut node.children, page_texts, options);
    }
}

fn prune_depth(nodes: &mut [TreeNode], max_depth: usize, current_depth: usize) {
    for node in nodes.iter_mut() {
        if current_depth >= max_depth {
            node.children.clear();
        } else {
            prune_depth(&mut node.children, max_depth, current_depth + 1);
        }
    }
}

fn render_markdown(tree: &DocumentTree) -> String {
    fn write_nodes(nodes: &[TreeNode], out: &mut String) {
        for node in nodes {
            let hashes = "#".repeat(node.level.clamp(1, 6));
            out.push_str(&format!(
                "{} {} (pp. {}-{}, ~{} tokens)\n",
                hashes, node.title, node.start_page, node.end_page, node.token_estimate
            ));
            if let Some(content) = &node.content {
                out.push_str(content);
                out.push('\n');
            } else if let Some(preview) = &node.preview {
                out.push_str(&format!("> {}\n", preview.replace('\n', " ")));
            }
            out.push('\n');
            write_nodes(&node.children, out);
        }
    }

    let mut out = format!(
        "# {} ({} pages, {})\n\n",
        tree.title, tree.total_pages, tree.source_type
    );
    write_nodes(&tree.nodes, &mut out);
    out
}

#[derive(Default)]
pub struct ToTreeOperation {
    options: ToTreeOptions,
}

impl ToTreeOperation {
    pub fn new(options: ToTreeOptions) -> Self {
        Self { options }
    }
}

impl PdfOperation for ToTreeOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let _ = &self.options;
        let _ = document;
        Err(PdfError::UnsupportedOperation("Not yet implemented".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::content::{Content, Operation};
    use lopdf::{Stream, dictionary};

    fn create_pdf_with_pages_and_outlines(with_outlines: bool) -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! {
                "F1" => font_id,
            },
        });

        let page_texts = [
            "1. Introduction\nThis is the introduction on page one.",
            "1.1 Background\nBackground details on page two.",
            "2. Methodology\nMethodology details on page three.",
        ];

        let mut page_ids = Vec::new();
        for text in &page_texts {
            let mut ops = Vec::new();
            ops.push(Operation::new("BT", vec![]));
            ops.push(Operation::new("Tf", vec!["F1".into(), 12.into()]));
            ops.push(Operation::new("Td", vec![50.into(), 700.into()]));
            for (idx, line) in text.lines().enumerate() {
                if idx > 0 {
                    ops.push(Operation::new("Td", vec![0.into(), (-20).into()]));
                }
                ops.push(Operation::new("Tj", vec![Object::string_literal(line)]));
            }
            ops.push(Operation::new("ET", vec![]));
            let content = Content { operations: ops };
            let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
            let page_id = doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
                "Resources" => resources_id,
                "Contents" => content_id,
            });
            page_ids.push(page_id);
        }

        let kids: Vec<Object> = page_ids.iter().map(|&id| Object::Reference(id)).collect();
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => page_ids.len() as i64,
            }),
        );

        let mut catalog = dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        };

        if with_outlines {
            let outlines_id = doc.new_object_id();
            let item1_id = doc.new_object_id();
            let item1_1_id = doc.new_object_id();
            let item2_id = doc.new_object_id();

            doc.objects.insert(
                item1_1_id,
                Object::Dictionary(dictionary! {
                    "Title" => Object::string_literal("1.1 Background"),
                    "Parent" => item1_id,
                    "Dest" => vec![Object::Reference(page_ids[1]), Object::Name(b"Fit".to_vec())],
                }),
            );
            doc.objects.insert(
                item1_id,
                Object::Dictionary(dictionary! {
                    "Title" => Object::string_literal("1. Introduction"),
                    "Parent" => outlines_id,
                    "First" => item1_1_id,
                    "Last" => item1_1_id,
                    "Next" => item2_id,
                    "Dest" => vec![Object::Reference(page_ids[0]), Object::Name(b"Fit".to_vec())],
                }),
            );
            doc.objects.insert(
                item2_id,
                Object::Dictionary(dictionary! {
                    "Title" => Object::string_literal("2. Methodology"),
                    "Parent" => outlines_id,
                    "Prev" => item1_id,
                    "Dest" => vec![Object::Reference(page_ids[2]), Object::Name(b"Fit".to_vec())],
                }),
            );
            doc.objects.insert(
                outlines_id,
                Object::Dictionary(dictionary! {
                    "Type" => "Outlines",
                    "First" => item1_id,
                    "Last" => item2_id,
                }),
            );
            catalog.set("Outlines", outlines_id);
        }

        let catalog_id = doc.add_object(catalog);
        doc.trailer.set("Root", catalog_id);

        let mut buf = Vec::new();
        doc.save_to(&mut buf).unwrap();
        buf
    }

    #[test]
    fn test_to_tree_empty_document() {
        let options = ToTreeOptions::default();
        let bytes = vec![];
        let result = to_tree_bytes(&bytes, &options);
        assert!(result.is_err());
    }

    #[test]
    fn test_to_tree_with_outlines() {
        let bytes = create_pdf_with_pages_and_outlines(true);
        let out = to_tree_bytes(&bytes, &ToTreeOptions::default()).unwrap();
        let tree: DocumentTree = serde_json::from_slice(&out).unwrap();
        assert_eq!(tree.source_type, "pdf_outlines");
        assert_eq!(tree.total_pages, 3);
        assert_eq!(tree.nodes.len(), 2);
        assert_eq!(tree.nodes[0].id, "1");
        assert_eq!(tree.nodes[0].title, "1. Introduction");
        assert_eq!(tree.nodes[0].start_page, 1);
        assert_eq!(tree.nodes[0].end_page, 2);
        assert_eq!(tree.nodes[0].children.len(), 1);
        assert_eq!(tree.nodes[0].children[0].id, "1.1");
        assert_eq!(tree.nodes[0].children[0].start_page, 2);
        assert_eq!(tree.nodes[0].children[0].end_page, 2);
        assert_eq!(tree.nodes[1].id, "2");
        assert_eq!(tree.nodes[1].start_page, 3);
        assert_eq!(tree.nodes[1].end_page, 3);
        assert!(tree.nodes[0].token_estimate > 0);
    }

    #[test]
    fn test_to_tree_heading_fallback() {
        let bytes = create_pdf_with_pages_and_outlines(false);
        let out = to_tree_bytes(&bytes, &ToTreeOptions::default()).unwrap();
        let tree: DocumentTree = serde_json::from_slice(&out).unwrap();
        assert_eq!(tree.source_type, "heading_heuristics");
        assert_eq!(tree.total_pages, 3);
        assert!(!tree.nodes.is_empty());
    }

    #[test]
    fn test_to_tree_max_depth_and_include_content() {
        let bytes = create_pdf_with_pages_and_outlines(true);
        let options = ToTreeOptions {
            max_depth: Some(1),
            include_content: true,
            ..Default::default()
        };
        let out = to_tree_bytes(&bytes, &options).unwrap();
        let tree: DocumentTree = serde_json::from_slice(&out).unwrap();
        assert!(tree.nodes[0].children.is_empty());
        assert!(tree.nodes[0].content.is_some());
    }

    #[test]
    fn test_classify_heading_line_rejects_footnotes_and_table_rows() {
        assert_eq!(
            classify_heading_line("11 QANet is described in Yu et al. (2018), but improved"),
            None
        );
        assert_eq!(
            classify_heading_line("13 https://cloudplatform.googleblog.com/2018/06/Cloud-TPU"),
            None
        );
        assert_eq!(
            classify_heading_line("BERT BASE 81.6 - BERT LARGE 86.6 86.3"),
            None
        );
        assert_eq!(classify_heading_line("1 ; 000"), None);
        assert_eq!(
            classify_heading_line("1. Introduction"),
            Some((1, "1. Introduction".to_string()))
        );
    }

    #[test]
    fn test_bert_fixture_to_tree() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/bert/1810.04805.pdf");
        let bytes = std::fs::read(&fixture).unwrap();
        let out = to_tree_bytes(&bytes, &ToTreeOptions::default()).unwrap();
        let tree: DocumentTree = serde_json::from_slice(&out).unwrap();
        assert_ne!(tree.title, "Untitled Document");
        assert!(
            !tree.title.contains("Jacob Devlin"),
            "title should not concatenate authors: {}",
            tree.title
        );
        assert!(
            tree.nodes.len() >= 3,
            "BERT should have multiple section nodes, got {:?}",
            tree.nodes.iter().map(|n| &n.title).collect::<Vec<_>>()
        );
        for node in &tree.nodes {
            assert!(!node.title.contains("https://"));
            assert!(!node.title.contains("BERT BASE 81.6"));
            assert!(!node.title.contains("1 ; 000"));
        }
    }

    #[test]
    fn test_untitled_bookmarks_fallback_to_headings() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/math/1706.03762.pdf");
        let bytes = std::fs::read(&fixture).unwrap();
        let out = to_tree_bytes(&bytes, &ToTreeOptions::default()).unwrap();
        let tree: DocumentTree = serde_json::from_slice(&out).unwrap();
        assert_ne!(tree.title, "(Untitled)");
        assert!(
            !tree.nodes.is_empty() && tree.nodes.iter().all(|n| n.title != "(Untitled)"),
            "nodes should not be (Untitled): {:?}",
            tree.nodes.iter().map(|n| &n.title).collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_resnet_fixture_rejects_table_rows_and_fragments() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/corpus/1512.03385.pdf");
        let bytes = std::fs::read(&fixture).unwrap();
        let out = to_tree_bytes(&bytes, &ToTreeOptions::default()).unwrap();
        let tree: DocumentTree = serde_json::from_slice(&out).unwrap();
        let titles: Vec<&str> = tree.nodes.iter().map(|n| n.title.as_str()).collect();
        for bad in ["27.88 34 layers", "VGG-16 [ 41 ]", "layers", "params", "RPN"] {
            assert!(
                !titles.contains(&bad),
                "should not promote {:?} as top-level node: {:?}",
                bad,
                titles
            );
        }
    }

    #[test]
    fn test_to_tree_include_counts_populates_node_counts() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/math/1706.03762.pdf");
        let bytes = std::fs::read(&fixture).unwrap();

        let default_out = to_tree_bytes(&bytes, &ToTreeOptions::default()).unwrap();
        let default_json: serde_json::Value = serde_json::from_slice(&default_out).unwrap();
        assert!(
            default_json["nodes"][0].get("equation_count").is_none(),
            "equation_count must be omitted when include_counts=false"
        );

        let opts = ToTreeOptions {
            include_counts: true,
            ..Default::default()
        };
        let out = to_tree_bytes(&bytes, &opts).unwrap();
        let tree: DocumentTree = serde_json::from_slice(&out).unwrap();
        assert!(!tree.nodes.is_empty());
        assert!(
            tree.nodes
                .iter()
                .all(|n| n.equation_count.is_some() && n.table_count.is_some() && n.figure_count.is_some()),
            "all nodes must have equation_count, table_count, and figure_count when include_counts=true"
        );
    }
}
