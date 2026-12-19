#![allow(clippy::collapsible_if)]
#![allow(clippy::collapsible_match)]
use crate::server::WatcherRegistry;
use axum::{
    body::Bytes,
    extract::Path,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json},
};
use base64::Engine;
use paperpilot_core::workflow::{get_preset_by_id, parse_workflow};
use paperpilot_pdf::operations::watch::WatchConfig;
use paperpilot_pdf::operations::workflow::run_workflow_bytes_detailed;
use rmcp::model::{CallToolRequestParams, CallToolResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::File;
use std::io::Write;
use tempfile::NamedTempFile;

pub const DEFAULT_MAX_BODY_LIMIT_MB: usize = 100;
pub const MAX_BODY_LIMIT: usize = DEFAULT_MAX_BODY_LIMIT_MB * 1024 * 1024; // 100 MB max request body

/// Returns the configured request body limit in bytes based on `PAPERPILOT_MAX_BODY_LIMIT_MB`.
/// - If not set or invalid: defaults to 100 MB (`100 * 1024 * 1024`).
/// - If set to `0`, `"unlimited"`, or `"none"`: returns `usize::MAX` (unlimited).
/// - If set to a positive integer `N`: returns `N * 1024 * 1024` bytes.
pub fn get_max_body_limit() -> usize {
    match std::env::var("PAPERPILOT_MAX_BODY_LIMIT_MB") {
        Ok(val) => {
            let trimmed = val.trim();
            if trimmed.eq_ignore_ascii_case("unlimited") || trimmed.eq_ignore_ascii_case("none") {
                usize::MAX
            } else if let Ok(mb) = trimmed.parse::<usize>() {
                if mb == 0 {
                    usize::MAX
                } else {
                    mb.saturating_mul(1024 * 1024)
                }
            } else {
                MAX_BODY_LIMIT
            }
        }
        Err(_) => MAX_BODY_LIMIT,
    }
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StartWatcherRequest {
    pub name_template: Option<String>,
    pub dir: String,
    pub recipe: String,
    pub output_dir: Option<String>,
    pub error_dir: Option<String>,
    pub settle_delay_ms: Option<u64>,
    pub move_original: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct StartWatcherResponse {
    pub watcher_id: String,
    pub status: String,
    pub dir: String,
    pub recipe: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct WatcherListResponse {
    pub watchers: Vec<WatcherSummary>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct WatcherSummary {
    pub watcher_id: String,
    pub status: String,
    pub dir: String,
    pub recipe: String,
    pub last_processed_file: Option<String>,
    pub last_processed_at: Option<String>,
    pub total_processed: u64,
    pub succeeded: u64,
    pub failed: u64,
    pub last_error: Option<String>,
    pub last_output: Option<String>,
    pub last_receipt: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct RunRecipeOnceResponse {
    pub success: bool,
    pub output_bytes: String,
    pub receipt: serde_json::Value,
}

use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    #[schema(example = "ok")]
    pub status: String,
    #[schema(example = "0.1.0")]
    pub version: String,
    #[schema(example = 44)]
    pub tools_count: usize,
}

/// Standard API response envelope (Responses section shows expected schema contract).
#[derive(Serialize, Deserialize, ToSchema)]
pub struct ApiResponse {
    #[schema(example = true)]
    pub success: bool,
    pub result: Option<Value>,
    pub error: Option<String>,
}

/// Binary PDF upload schema for Swagger/OpenAPI.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct TikaPdfBody(pub Vec<u8>);

/// Tika 3 / recursive-metadata response, consumed by Open-WebUI's Tika loader.
#[derive(Serialize, ToSchema)]
pub struct TikaMetadata {
    #[serde(rename = "X-TIKA:content")]
    pub content: String,
    #[serde(rename = "Content-Type")]
    pub content_type: String,
    #[serde(rename = "xmpTPg:NPages")]
    pub page_count: String,
}

/// Tika 4 renamed the content key to `tk:content`.
#[derive(Serialize, ToSchema)]
pub struct TikaMarkdownMetadata {
    #[serde(rename = "tk:content")]
    pub content: String,
    #[serde(rename = "Content-Type")]
    pub content_type: String,
    #[serde(rename = "xmpTPg:NPages")]
    pub page_count: String,
}

type TikaError = (StatusCode, Json<ApiResponse>);

fn tika_error(status: StatusCode, message: &str) -> TikaError {
    (
        status,
        Json(ApiResponse {
            success: false,
            result: None,
            error: Some(message.to_owned()),
        }),
    )
}

async fn extract_tika_metadata(
    headers: &HeaderMap,
    body: Bytes,
) -> Result<TikaMetadata, TikaError> {
    if body.is_empty() {
        return Err(tika_error(StatusCode::BAD_REQUEST, "The PDF body is empty"));
    }
    let media_type = headers
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream")
        .split(';')
        .next()
        .unwrap_or_default()
        .trim();
    if !(media_type.eq_ignore_ascii_case("application/pdf")
        || media_type.eq_ignore_ascii_case("application/octet-stream"))
        || !body.starts_with(b"%PDF-")
    {
        return Err(tika_error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Send raw PDF bytes with Content-Type application/pdf or application/octet-stream",
        ));
    }

    // PDF parsing is CPU-bound; keep it off Tokio's async request workers.
    // Bytes extraction applies the router's existing 100 MiB body limit.
    let pages = tokio::task::spawn_blocking(move || {
        paperpilot_pdf::operations::extract_text::run_extract_text_bytes(&body, None)
    })
    .await
    .map_err(|error| {
        tracing::error!(%error, "Tika extraction worker failed");
        tika_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "PDF extraction worker failed",
        )
    })?
    .map_err(|error| {
        tracing::debug!(%error, "Tika PDF extraction failed");
        tika_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Unable to extract this PDF",
        )
    })?;
    if pages.is_empty() {
        return Err(tika_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "The PDF has no pages",
        ));
    }
    Ok(TikaMetadata {
        page_count: pages.len().to_string(),
        content: pages.join("\n\n"),
        content_type: "application/pdf".to_owned(),
    })
}

/// Extract a raw PDF as UTF-8 text, or a metadata object with Accept: application/json.
#[utoipa::path(
    put, path = "/tika", tag = "Document Ingestion",
    request_body(content = TikaPdfBody, content_type = "application/pdf"),
    responses(
        (status = 200, description = "Page-ordered text with detected Markdown tables", body = String, content_type = "text/plain"),
        (status = 400, description = "Empty body"),
        (status = 413, description = "Body exceeds 100 MiB"),
        (status = 415, description = "Only raw PDF uploads are supported"),
        (status = 422, description = "PDF could not be parsed")
    )
)]
pub async fn tika(headers: HeaderMap, body: Bytes) -> impl IntoResponse {
    match extract_tika_metadata(&headers, body).await {
        Ok(metadata) => {
            let wants_json = headers
                .get(axum::http::header::ACCEPT)
                .and_then(|value| value.to_str().ok())
                .is_some_and(|accept| {
                    accept.split(',').any(|value| {
                        value
                            .split(';')
                            .next()
                            .unwrap_or_default()
                            .trim()
                            .eq_ignore_ascii_case("application/json")
                    })
                });
            if wants_json {
                Json(metadata).into_response()
            } else {
                metadata.content.into_response()
            }
        }
        Err(error) => error.into_response(),
    }
}

/// Open-WebUI's Tika 3 loader expects an object even without an Accept header.
#[utoipa::path(
    put, path = "/tika/text", tag = "Document Ingestion",
    request_body(content = TikaPdfBody, content_type = "application/pdf"),
    responses((status = 200, description = "Open-WebUI Tika 3 metadata", body = TikaMetadata))
)]
pub async fn tika_text(headers: HeaderMap, body: Bytes) -> Result<Json<TikaMetadata>, TikaError> {
    extract_tika_metadata(&headers, body).await.map(Json)
}

/// Open-WebUI's Tika 4 loader uses a different route and content key.
#[utoipa::path(
    put, path = "/tika/json/md", tag = "Document Ingestion",
    request_body(content = TikaPdfBody, content_type = "application/pdf"),
    responses((status = 200, description = "Open-WebUI Tika 4 metadata", body = TikaMarkdownMetadata))
)]
pub async fn tika_markdown(
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<TikaMarkdownMetadata>, TikaError> {
    let metadata = extract_tika_metadata(&headers, body).await?;
    Ok(Json(TikaMarkdownMetadata {
        content: metadata.content,
        content_type: metadata.content_type,
        page_count: metadata.page_count,
    }))
}

/// Tika's recursive metadata contract is an array; this adapter returns the root PDF only.
#[utoipa::path(
    put, path = "/rmeta/text", tag = "Document Ingestion",
    request_body(content = TikaPdfBody, content_type = "application/pdf"),
    responses((status = 200, description = "Root PDF metadata array; attachments are not parsed", body = Vec<TikaMetadata>))
)]
pub async fn tika_rmeta(
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Vec<TikaMetadata>>, TikaError> {
    extract_tika_metadata(&headers, body)
        .await
        .map(|metadata| Json(vec![metadata]))
}

#[utoipa::path(
    post, path = "/api/v1/tika/rmeta/text", tag = "Document Ingestion",
    request_body(content = TikaPdfBody, content_type = "application/pdf"),
    responses((status = 200, description = "Tika-compatible root PDF metadata array", body = Vec<TikaMetadata>))
)]
pub async fn tika_rmeta_api(
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Vec<TikaMetadata>>, TikaError> {
    tika_rmeta(headers, body).await
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfEncryptJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfDecryptJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfSanitizeJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfRedactJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfReadFormJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfFillFormJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfFlattenJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfStampJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfRemoveSignaturesJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfChangePermissionsJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfCreateFormFieldJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfTimestampJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfBatesJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfMergeJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfMergeAlternateJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfSplitJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfSplitByOutlineJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfRotateJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfAutoRotateJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfCropJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfScalePagesJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfDeletePagesJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfReorderPagesJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfExtractPagesJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfNupJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfBookletJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfStitchCanvasJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfToHtmlJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfToMarkdownJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfToJsonJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct JsonToPdfJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfToPdfAJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfComicArchiveJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct ExcelToJsonJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfLinearizeJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfRepairJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfExtractTextJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfOcrJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfExtractTablesJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct DocumentPiiScanJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfBookmarksJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfHeaderFooterJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfClassifyTypeJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfCompareJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfHashJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfValidateJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfRenderJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PdfRagChunksJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct WorkspaceSearchJsonRequest {}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct SemanticSearchJsonRequest {}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct OfficeConvertJsonRequest {
    #[schema(example = "tests/e2e_fixtures/real/test.xlsx")]
    pub input: String,
    #[schema(example = "tests/e2e_fixtures/out/penta_e2e/doc.md")]
    pub output: String,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct RagChunksJsonRequest {
    #[schema(example = "tests/e2e_fixtures/real/single_page.pdf")]
    pub input: String,
    pub max_chunk_size: Option<usize>,
    pub overlap: Option<usize>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct PdfChunkJsonRequest {
    #[schema(example = "tests/e2e_fixtures/real/single_page.pdf")]
    pub input: String,
    #[schema(example = 500)]
    pub target_tokens: Option<usize>,
    #[schema(example = 50)]
    pub overlap_tokens: Option<usize>,
    #[schema(example = true)]
    pub strip_boilerplate: Option<bool>,
    #[schema(example = true)]
    pub break_on_headings: Option<bool>,
    pub output: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct DocumentChunkSchema {
    pub chunk_index: usize,
    pub page_start: u32,
    pub page_end: u32,
    pub estimated_tokens: usize,
    pub text: String,
    pub headings_context: Vec<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct ChunkResultSchema {
    pub total_chunks: usize,
    pub total_tokens: usize,
    pub chunks: Vec<DocumentChunkSchema>,
    pub execution_time_ms: f64,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct McpExecRequest {
    #[schema(example = "pdf_metadata")]
    pub tool: String,
    #[schema(example = json!({"input": "/path/to/document.pdf"}))]
    pub arguments: Option<Value>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct MergeJsonRequest {
    #[schema(example = json!(["doc1.pdf", "doc2.pdf"]))]
    pub inputs: Vec<String>,
    #[schema(example = "merged.pdf")]
    pub output: String,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct SplitJsonRequest {
    #[schema(example = "input.pdf")]
    pub input: String,
    #[schema(example = "1-3,5")]
    pub pages: Option<String>,
    #[schema(example = "output_dir/")]
    pub output: Option<String>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct CompressJsonRequest {
    #[schema(example = "input.pdf")]
    pub input: String,
    #[schema(example = "output.pdf")]
    pub output: String,
    #[schema(example = "medium")]
    pub quality: Option<String>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct ExtractTextJsonRequest {
    #[schema(example = "input.pdf")]
    pub input: String,
    #[schema(example = "1")]
    pub page: Option<u32>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct ConvertJsonRequest {
    #[schema(example = "input.pdf")]
    pub input: String,
    #[schema(example = "output.docx")]
    pub output: String,
    #[schema(example = "docx")]
    pub format: Option<String>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct WatermarkJsonRequest {
    #[schema(example = "input.pdf")]
    pub input: String,
    #[schema(example = "watermarked.pdf")]
    pub output: String,
    #[schema(example = "CONFIDENTIAL")]
    pub text: Option<String>,
    #[schema(example = 45.0)]
    pub angle: Option<f32>,
    #[schema(example = 0.2)]
    pub opacity: Option<f32>,
    #[schema(example = "gray")]
    pub color: Option<String>,
    #[schema(example = 54.0)]
    pub font_size: Option<f32>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct InfoJsonRequest {
    #[schema(example = "input.pdf")]
    pub input: String,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct CompareJsonRequest {
    #[schema(example = "doc_v1.pdf")]
    pub file1: String,
    #[schema(example = "doc_v2.pdf")]
    pub file2: String,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct ExcelToJsonRequest {
    #[schema(example = "data.xlsx")]
    pub input: String,
    #[schema(example = "Sheet1")]
    pub sheet: Option<String>,
    #[schema(example = true)]
    pub has_headers: Option<bool>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct ExcelToCsvRequest {
    #[schema(example = "data.xlsx")]
    pub input: String,
    #[schema(example = "data.csv")]
    pub output: String,
    #[schema(example = "Sheet1")]
    pub sheet: Option<String>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct PdfAttachmentsJsonRequest {
    #[schema(example = "in.pdf")]
    pub input: String,
    #[schema(example = "list")]
    pub action: Option<String>,
    #[schema(example = "report.pdf")]
    pub output: Option<String>,
    #[schema(example = "invoice.pdf")]
    pub file_name: Option<String>,
}

/// Gateway health check
#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    responses(
        (status = 200, description = "Service is healthy and ready", body = HealthResponse)
    )
)]
pub async fn health() -> impl IntoResponse {
    let tools_count =
        match paperpilot_mcp::server::PaperPilotMcpServer::new(None).execute_list_tools() {
            Ok(res) => res.tools.len(),
            Err(_) => 0,
        };
    let resp = HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        tools_count,
    };
    (StatusCode::OK, Json(resp))
}

/// List all available tools and operations across PaperPilot
#[utoipa::path(
    get,
    path = "/api/v1/tools",
    tag = "Tools",
    responses(
        (status = 200, description = "List of all registered tools and their schema definitions")
    )
)]
pub async fn list_tools() -> impl IntoResponse {
    match paperpilot_mcp::server::PaperPilotMcpServer::new(None).execute_list_tools() {
        Ok(res) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "success": true,
                "total": res.tools.len(),
                "tools": res.tools
            })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": e.message
            })),
        ),
    }
}

/// Execute MCP tool directly by tool name with arbitrary JSON arguments [Input: JSON | Output: JSON]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/mcp-exec",
    tag = "MCP",
    request_body = McpExecRequest,
    responses(
        (status = 200, description = "Tool executed successfully", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn mcp_exec(Json(payload): Json<McpExecRequest>) -> impl IntoResponse {
    let mut request = CallToolRequestParams::default();
    request.name = payload.tool.into();
    if let Some(Value::Object(args)) = payload.arguments {
        request.arguments = Some(args);
    } else if payload.arguments.is_some() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "arguments must be an object"})),
        );
    }

    match paperpilot_mcp::server::PaperPilotMcpServer::new(None).execute_call_tool(request) {
        Ok(CallToolResponse::Complete(result)) => (
            StatusCode::OK,
            Json(serde_json::json!({"success": true, "result": result})),
        ),
        Ok(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"success": false, "error": "Unknown response format"})),
        ),
        Err(e) => {
            let status = if false
                || e.code == rmcp::model::ErrorCode(-32600)
                || e.code == rmcp::model::ErrorCode(-32601)
                || e.code == rmcp::model::ErrorCode(-32700)
            {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (
                status,
                Json(serde_json::json!({"success": false, "error": e.message})),
            )
        }
    }
}

/// Execute any MCP tool by URL path param (/api/v1/pdf/tools/{tool_name}) via multipart or JSON [Input: Multipart/JSON | Output: File/JSON]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/tools/{tool_name}",
    tag = "MCP",
    params(
        ("tool_name" = String, Path, description = "Name of the tool (with or without 'pdf_' prefix)")
    ),
    responses(
        (status = 200, description = "Tool executed successfully", body = ApiResponse),
        (status = 400, description = "Invalid multipart or payload"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn handle_tool(
    Path(tool_name): Path<String>,
    req: axum::extract::Request,
) -> impl IntoResponse {
    let req_id = req
        .extensions()
        .get::<crate::server::RequestId>()
        .map(|r| r.0.clone())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    let content_type = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let mut args = serde_json::Map::new();
    let mut temp_files = vec![];

    if content_type.starts_with("application/json") {
        let body_bytes = axum::body::to_bytes(req.into_body(), get_max_body_limit())
            .await
            .unwrap_or_default();
        if let Ok(Value::Object(map)) = serde_json::from_slice(&body_bytes) {
            args = map;

            // Check if URL is in JSON payload
            if let Some(Value::String(url_str)) = args.get("url").cloned()
                && (url_str.starts_with("http://") || url_str.starts_with("https://"))
            {
                if tool_name == "ocr-image" || tool_name == "ocr_image" {
                    if let Ok(bytes) = paperpilot_core::url_fetch::resolve_image_url_to_bytes(&url_str)
                        && let Ok(mut tf) = NamedTempFile::new()
                        && tf.write_all(&bytes).is_ok()
                    {
                        let path = tf.path().to_owned();
                        args.insert(
                            "input".to_string(),
                            Value::String(path.to_string_lossy().to_string()),
                        );
                        temp_files.push(tf);
                    } else {
                        return (
                            axum::http::StatusCode::BAD_REQUEST,
                            Json(serde_json::json!({"success": false, "error": "Failed to fetch URL"})),
                        )
                            .into_response();
                    }
                } else if let Ok(path) = paperpilot_core::url_fetch::resolve_url_to_temp_file(&url_str) {
                    args.insert(
                        "input".to_string(),
                        Value::String(path.to_string_lossy().to_string()),
                    );
                } else {
                    return (
                        axum::http::StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({"success": false, "error": "Failed to fetch URL"})),
                    )
                        .into_response();
                }
            }
        }
    } else {
        use axum::extract::FromRequest;
        let mut multipart =
            match axum::extract::Multipart::from_request(req, &()).await {
                Ok(m) => m,
                Err(_) => return (
                    axum::http::StatusCode::BAD_REQUEST,
                    Json(
                        serde_json::json!({"success": false, "error": "Invalid multipart request"}),
                    ),
                )
                    .into_response(),
            };
        while let Ok(Some(field)) = multipart.next_field().await {
            let name = field.name().unwrap_or("").to_string();
            if name.is_empty() {
                continue;
            }

            let file_name = field.file_name().map(|s| s.to_string());

            let data = match field.bytes().await {
                Ok(d) => d,
                Err(_) => continue,
            };

            if file_name.is_some()
                || name == "file"
                || name == "input"
                || name == "file1"
                || name == "file2"
                || name == "file_a"
                || name == "file_b"
                || name == "input_a"
                || name == "input_b"
            {
                let temp_file = match NamedTempFile::new() {
                    Ok(tf) => tf,
                    Err(e) => return (
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({"success": false, "error": format!("Tempfile creation failed: {}", e)})),
                    ).into_response(),
                };
                let path = temp_file.path().to_owned();
                let mut file = match File::create(&path) {
                    Ok(f) => f,
                    Err(e) => return (
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({"success": false, "error": format!("File creation failed: {}", e)})),
                    ).into_response(),
                };
                if let Err(e) = file.write_all(&data) {
                    return (
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({"success": false, "error": format!("File write failed: {}", e)})),
                    ).into_response();
                }

                if name == "input" || name == "file" {
                    args.insert(
                        "input".to_string(),
                        Value::String(path.to_string_lossy().to_string()),
                    );
                } else if let Some(existing) = args.get_mut(&name) {
                    if let Value::Array(arr) = existing {
                        arr.push(Value::String(path.to_string_lossy().to_string()));
                    } else {
                        let prev = existing.clone();
                        *existing = Value::Array(vec![
                            prev,
                            Value::String(path.to_string_lossy().to_string()),
                        ]);
                    }
                } else {
                    args.insert(
                        name.clone(),
                        Value::String(path.to_string_lossy().to_string()),
                    );
                }
                temp_files.push(temp_file);
            } else {
                let s = String::from_utf8_lossy(&data).to_string();
                if name == "url" && (s.starts_with("http://") || s.starts_with("https://")) {
                    if tool_name == "ocr-image" || tool_name == "ocr_image" {
                        if let Ok(bytes) = paperpilot_core::url_fetch::resolve_image_url_to_bytes(&s)
                            && let Ok(mut tf) = NamedTempFile::new()
                            && tf.write_all(&bytes).is_ok()
                        {
                            let path = tf.path().to_owned();
                            args.insert(
                                "input".to_string(),
                                Value::String(path.to_string_lossy().to_string()),
                            );
                            temp_files.push(tf);
                        } else {
                            return (
                                axum::http::StatusCode::BAD_REQUEST,
                                Json(serde_json::json!({"success": false, "error": "Failed to fetch URL"})),
                            ).into_response();
                        }
                    } else if let Ok(path) = paperpilot_core::url_fetch::resolve_url_to_temp_file(&s) {
                        args.insert(
                            "input".to_string(),
                            Value::String(path.to_string_lossy().to_string()),
                        );
                    } else {
                        return (
                            axum::http::StatusCode::BAD_REQUEST,
                            Json(serde_json::json!({"success": false, "error": "Failed to fetch URL"})),
                        ).into_response();
                    }
                } else if let Ok(val) = serde_json::from_str::<Value>(&s) {
                    args.insert(name, val);
                } else {
                    args.insert(name, Value::String(s));
                }
            }
        }
    }

    let mut request = CallToolRequestParams::default();

    let mut resolved_name = if tool_name.starts_with("pdf_")
        || tool_name == "excel_to_json"
        || tool_name == "excel_to_csv"
        || tool_name == "json_to_pdf"
        || tool_name == "html_to_pdf"
        || tool_name == "md_to_pdf"
        || tool_name == "to_epub"
        || tool_name == "to_pdf_a"
        || tool_name == "comic_archive"
        || tool_name == "extract_images"
        || tool_name == "convert_excel"
        || tool_name == "workspace_search"
        || tool_name == "semantic_search"
        || tool_name.starts_with("office_")
        || tool_name == "document_pii_scan"
        || tool_name == "batch_fill"
        || tool_name == "cli_fill_batch"
        || tool_name == "document_workflow"
        || tool_name == "recipe_run"
        || tool_name == "cli_ask"
        || tool_name == "watcher_start"
        || tool_name == "watcher_stop"
        || tool_name == "watcher_list"
        || tool_name == "showcase_gif"
        || tool_name == "images_to_gif"
        || tool_name == "ocr-image"
        || tool_name == "to_tree"
        || tool_name.starts_with("img_")
    {
        tool_name.clone()
    } else {
        format!("pdf_{}", tool_name)
    };

    if resolved_name == "pdf_rotate" {
        if !args.contains_key("pages") {
            args.insert(
                "pages".to_string(),
                serde_json::Value::String("all".to_string()),
            );
        }
        if let Some(angle) = args.get("degrees").or_else(|| args.get("angle")) {
            let angle_val = angle.clone();
            args.insert("angle".to_string(), angle_val);
        }
    } else if resolved_name == "pdf_crop" {
        if !args.contains_key("box") {
            let x = args.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y = args.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let w = args.get("width").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let h = args.get("height").and_then(|v| v.as_f64()).unwrap_or(0.0);
            args.insert(
                "box".to_string(),
                serde_json::Value::String(format!("{},{},{},{}", x, y, w, h)),
            );
        }
        if !args.contains_key("pages") {
            args.insert(
                "pages".to_string(),
                serde_json::Value::String("all".to_string()),
            );
        }
    } else if resolved_name == "pdf_split" {
        let out_opt = args
            .get("output")
            .or_else(|| args.get("output_dir"))
            .cloned();
        if let Some(out_val) = out_opt {
            args.insert("output_dir".to_string(), out_val.clone());
            args.insert("output".to_string(), out_val.clone());
            if let Some(path) = out_val.as_str() {
                let path_obj = std::path::Path::new(path);
                if !path_obj.exists() {
                    let _ = std::fs::create_dir_all(path_obj);
                }
            }
        }
    } else if resolved_name == "pdf_burst" {
        if let Some(out_dir) = args.get("output_dir")
            && let Some(path) = out_dir.as_str()
        {
            let path_obj = std::path::Path::new(path);
            if !path_obj.exists() {
                let _ = std::fs::create_dir_all(path_obj);
            }
        }
    } else if resolved_name == "pdf_reorder_pages" {
        if let (Some(order_val), Some(input_val)) = (args.get("order"), args.get("input"))
            && let (Some(order_str), Some(input_path)) = (order_val.as_str(), input_val.as_str())
        {
            let order_parts: Vec<usize> = order_str
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            if let Ok(doc) = lopdf::Document::load(input_path) {
                let page_count = doc.get_pages().len();
                if order_parts.len() < page_count {
                    let mut full_order = order_parts.clone();
                    let already_listed: std::collections::HashSet<usize> =
                        order_parts.into_iter().collect();
                    for page in 1..=page_count {
                        if !already_listed.contains(&page) {
                            full_order.push(page);
                        }
                    }
                    let new_order_str = full_order
                        .into_iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join(",");
                    args.insert(
                        "order".to_string(),
                        serde_json::Value::String(new_order_str),
                    );
                }
            }
        }
    } else if resolved_name == "pdf_convert" {
        if let Some(format_val) = args.get("format") {
            if let Some(format_str) = format_val.as_str() {
                resolved_name = match format_str {
                    "docx" => "pdf_to_docx".to_string(),
                    "xlsx" => "pdf_to_xlsx".to_string(),
                    "pptx" => "pdf_to_pptx".to_string(),
                    "html" => {
                        let input_is_pdf = args
                            .get("input")
                            .and_then(|v| v.as_str())
                            .is_some_and(|s| s.ends_with(".pdf"));
                        if input_is_pdf {
                            "pdf_to_html".to_string()
                        } else {
                            "pdf_convert_html".to_string()
                        }
                    }
                    "markdown" | "md" => {
                        let input_is_pdf = args
                            .get("input")
                            .and_then(|v| v.as_str())
                            .is_some_and(|s| s.ends_with(".pdf"));
                        if input_is_pdf {
                            "pdf_to_markdown".to_string()
                        } else {
                            "pdf_convert_markdown".to_string()
                        }
                    }
                    "excel" | "csv" => "pdf_convert_excel".to_string(),
                    "pdf" => {
                        let has_json_ext = args
                            .get("input")
                            .and_then(|v| v.as_str())
                            .is_some_and(|s| s.ends_with(".json"));
                        let has_json_content = args.get("json_content").is_some();
                        if has_json_ext || has_json_content {
                            "json_to_pdf".to_string()
                        } else {
                            "pdf_convert_html".to_string()
                        }
                    }
                    _ => format!("pdf_to_{}", format_str),
                };
            }
        } else {
            resolved_name = "pdf_to_docx".to_string(); // default
        }
    } else if resolved_name == "pdf_render" && !args.contains_key("page") {
        args.insert("page".to_string(), serde_json::Value::Number(1.into()));
    }

    if resolved_name == "pdf_encrypt" {
        if let Some(pw) = args.remove("password") {
            args.insert("user_password".to_string(), pw);
        }
    } else if resolved_name == "pdf_redact" {
        if !args.contains_key("page") {
            args.insert(
                "page".to_string(),
                serde_json::Value::Number(serde_json::Number::from(1)),
            );
        }
    } else if resolved_name == "pdf_fill_form" {
        if let Some(values) = args.get("values") {
            if let Some(val_str) = values.as_str() {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(val_str) {
                    args.insert("values".to_string(), parsed);
                }
            }
        }
    } else if resolved_name == "pdf_create_form_field" {
        if !args.contains_key("field_name") {
            args.insert(
                "field_name".to_string(),
                serde_json::Value::String("new_field".to_string()),
            );
        }
        if !args.contains_key("field_type") {
            args.insert(
                "field_type".to_string(),
                serde_json::Value::String("text".to_string()),
            );
        }
        if !args.contains_key("rect") {
            args.insert(
                "rect".to_string(),
                serde_json::Value::String("0,0,100,20".to_string()),
            );
        }
    } else if resolved_name == "pdf_bates" {
        if !args.contains_key("start_number") {
            args.insert(
                "start_number".to_string(),
                serde_json::Value::Number(serde_json::Number::from(1)),
            );
        }
        if !args.contains_key("prefix") {
            args.insert(
                "prefix".to_string(),
                serde_json::Value::String("CONF-".to_string()),
            );
        }
    } else if resolved_name == "pdf_annotate" {
        if !args.contains_key("annotations") && !args.contains_key("data") {
            args.insert("annotations".to_string(), serde_json::Value::Array(vec![]));
        }
    } else if resolved_name == "pdf_page_numbers" {
        if !args.contains_key("position") {
            args.insert(
                "position".to_string(),
                serde_json::Value::String("bottom-center".to_string()),
            );
        }
        if !args.contains_key("format") {
            args.insert(
                "format".to_string(),
                serde_json::Value::String("Page {n} of {total}".to_string()),
            );
        }
    } else if resolved_name == "pdf_header_footer" {
        if !args.contains_key("text")
            && !args.contains_key("header_left")
            && !args.contains_key("footer_center")
        {
            args.insert(
                "text".to_string(),
                serde_json::Value::String("Header Notice".to_string()),
            );
        }
    } else if resolved_name == "pdf_validate_signatures" {
        if let Some(val) = args.get("output") {
            if val.as_str().unwrap_or("") == "" {
                args.remove("output");
            }
        }
    } else if resolved_name == "document_workflow" {
        if !args.contains_key("preset") && !args.contains_key("recipe") {
            args.insert(
                "preset".to_string(),
                serde_json::Value::String("preset-clean-scan".to_string()),
            );
        }
    } else if resolved_name == "recipe_run" {
        if !args.contains_key("recipe") {
            args.insert(
                "recipe".to_string(),
                serde_json::Value::String("preset-clean-scan".to_string()),
            );
        }
    } else if resolved_name == "cli_ask" {
        if !args.contains_key("prompt") {
            args.insert(
                "prompt".to_string(),
                serde_json::Value::String("rotate 90 degrees".to_string()),
            );
        }
        if !args.contains_key("dry_run") {
            args.insert("dry_run".to_string(), serde_json::Value::Bool(true));
        }
    } else if resolved_name == "watcher_start" {
        if !args.contains_key("dir") {
            args.insert(
                "dir".to_string(),
                serde_json::Value::String(".".to_string()),
            );
        }
        if !args.contains_key("recipe") {
            args.insert(
                "recipe".to_string(),
                serde_json::Value::String("preset-legal-discovery".to_string()),
            );
        }
    } else if resolved_name == "watcher_stop" {
        if !args.contains_key("watcher_id") {
            args.insert(
                "watcher_id".to_string(),
                serde_json::Value::String("default".to_string()),
            );
        }
    }

    let temp_output_path = if !args.contains_key("output") {
        let ext = match resolved_name.as_str() {
            "showcase_gif" | "pdf_to_gif" | "images_to_gif" => "gif",
            "img_optimize_for_llm"
            | "img_deskew"
            | "img_convert"
            | "img_crop_to_content"
            | "img_redact" => "png",
            "ocr-image" => "txt",
            _ => "pdf",
        };
        let fallback_output =
            std::env::temp_dir().join(format!("{}.{}", uuid::Uuid::new_v4(), ext));
        args.insert(
            "output".to_string(),
            serde_json::Value::String(fallback_output.to_string_lossy().to_string()),
        );
        Some(fallback_output)
    } else {
        None
    };

    request.name = resolved_name.clone().into();
    request.arguments = Some(args.clone());

    let tool_res = paperpilot_mcp::server::PaperPilotMcpServer::new(None).execute_call_tool(request);

    match tool_res {
        Ok(CallToolResponse::Complete(result)) => {
            if resolved_name == "pdf_extract_text"
                && let Some(output_val) = args.get("output")
                && let Some(output_path) = output_val.as_str()
                && let Ok(metadata) = std::fs::metadata(output_path)
                && metadata.len() == 0
            {
                if let Some(ref path) = temp_output_path {
                    let _ = std::fs::remove_file(path);
                }
                tracing::error!(
                    request_id = %req_id,
                    tool_id = %resolved_name,
                    error = "Extracted text is empty",
                    "Tool execution failed: empty text"
                );
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "success": false,
                        "error": "Extracted text is empty",
                        "code": "EMPTY_OUTPUT",
                        "request_id": req_id
                    })),
                )
                    .into_response();
            }

            if let Some(ref path) = temp_output_path {
                let returns_output_path = serde_json::to_value(&result).ok().is_some_and(|v| {
                    let has_structured = v
                        .get("structuredContent")
                        .or_else(|| v.get("data"))
                        .and_then(|d| d.get("output_path"))
                        .is_some();
                    let has_content_text = v
                        .get("content")
                        .and_then(|c| c.get(0))
                        .and_then(|item| item.get("text"))
                        .and_then(|t| t.as_str())
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                        .and_then(|d| d.get("output_path").cloned())
                        .is_some();
                    has_structured || has_content_text
                });
                if !returns_output_path {
                    let _ = std::fs::remove_file(path);
                }
            }

            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "success": true,
                    "message": "Success",
                    "output": result,
                    "request_id": req_id
                })),
            )
                .into_response()
        }
        Ok(_) => {
            tracing::error!(
                request_id = %req_id,
                tool_id = %resolved_name,
                "Unknown tool response type"
            );
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "success": false,
                    "error": "Unknown response type",
                    "code": "INTERNAL_ERROR",
                    "request_id": req_id
                })),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!(
                request_id = %req_id,
                tool_id = %resolved_name,
                error = %e.message,
                error_code = e.code.0,
                "Handler returned error"
            );
            let status = if e.code == rmcp::model::ErrorCode(-32600)
                || e.code == rmcp::model::ErrorCode(-32601)
                || e.code == rmcp::model::ErrorCode(-32602)
                || e.code == rmcp::model::ErrorCode(-32700)
            {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (
                status,
                Json(serde_json::json!({
                    "success": false,
                    "error": e.message,
                    "code": if status == StatusCode::BAD_REQUEST { "BAD_REQUEST" } else { "EXECUTION_ERROR" },
                    "request_id": req_id
                })),
            )
                .into_response()
        }
    }
}

/// Merge multiple PDF documents into a single PDF [Input: 2+ .pdfs | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/merge",
    tag = "PDF Operations",
    request_body(content = MergeJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Expected schema contract for successful merge", body = ApiResponse),
        (status = 400, description = "Expected schema contract for invalid input arguments", body = ApiResponse),
        (status = 500, description = "Expected schema contract for engine execution errors", body = ApiResponse)
    )
)]
pub async fn merge(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("merge".to_string()), req).await
}

/// Split a PDF document into separate pages or ranges [Input: .pdf | Output: multiple .pdfs]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/split",
    tag = "PDF Operations",
    request_body(content = SplitJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Split successfully", body = ApiResponse)
    )
)]
pub async fn split(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("split".to_string()), req).await
}

/// Compress a PDF document to reduce file size [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/compress",
    tag = "PDF Operations",
    request_body(content = CompressJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Compressed successfully", body = ApiResponse)
    )
)]
pub async fn compress(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_compress".to_string()), req).await
}

/// Extract clean text from a PDF document [Input: .pdf | Output: .txt]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/extract-text",
    tag = "PDF Operations",
    request_body(content = ExtractTextJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Text extracted successfully", body = ApiResponse)
    )
)]
pub async fn extract_text(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("extract_text".to_string()), req).await
}

/// Convert a PDF to/from another format (docx, images, html, xlsx, etc.) [Input: .pdf | Output: .docx/.png/.html/.xlsx]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/convert",
    tag = "PDF Operations",
    request_body(content = ConvertJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Converted successfully", body = ApiResponse)
    )
)]
pub async fn convert(req: axum::extract::Request) -> impl IntoResponse {
    // Add logging and surface errors dynamically
    tracing::info!("Received convert request");
    let res = handle_tool(Path("convert".to_string()), req)
        .await
        .into_response();
    if res.status().is_server_error() || res.status().is_client_error() {
        tracing::error!("Convert failed with status: {}", res.status());
    }
    res
}

#[utoipa::path(
    post,
    path = "/api/v1/office/convert",
    tag = "Office Operations",
    responses(
        (status = 200, description = "Converted successfully", body = ApiResponse)
    )
)]
pub async fn office_convert(req: axum::extract::Request) -> impl IntoResponse {
    tracing::info!("Received office convert request");
    handle_tool(Path("office_modernize_legacy".to_string()), req)
        .await
        .into_response()
}

/// Convert an Excel sheet into structured JSON format [Input: .xlsx, .xls, .csv | Output: .json]
#[utoipa::path(
    post,
    path = "/api/v1/office/excel-to-json",
    tag = "Office Operations",
    request_body(content = ExcelToJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Converted Excel to JSON successfully", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn excel_to_json(req: axum::extract::Request) -> impl IntoResponse {
    tracing::info!("Received excel_to_json request");
    handle_tool(Path("excel_to_json".to_string()), req)
        .await
        .into_response()
}

/// Convert an Excel sheet into CSV format [Input: .xlsx, .xls | Output: .csv]
#[utoipa::path(
    post,
    path = "/api/v1/office/excel-to-csv",
    tag = "Office Operations",
    request_body(content = ExcelToCsvRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Converted Excel to CSV successfully", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn excel_to_csv(req: axum::extract::Request) -> impl IntoResponse {
    tracing::info!("Received excel_to_csv request");
    handle_tool(Path("excel_to_csv".to_string()), req)
        .await
        .into_response()
}

/// Apply text or image watermarks to a PDF document [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/watermark",
    tag = "PDF Operations",
    request_body(content = WatermarkJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Watermarked successfully", body = ApiResponse)
    )
)]
pub async fn watermark(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("watermark".to_string()), req).await
}

/// Deeply sanitize a PDF document by removing metadata, scripts, attachments, and thumbnails [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/sanitize",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Sanitized successfully", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn sanitize(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("sanitize".to_string()), req).await
}

/// Scan document for PII and sensitive data [Input: .pdf | Output: JSON report]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pii-scan",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "PII scan completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pii_scan(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("document_pii_scan".to_string()), req).await
}

/// Retrieve metadata and page information for a PDF document [Input: .pdf | Output: .json]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/info",
    tag = "PDF Operations",
    request_body(content = InfoJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Info extracted successfully", body = ApiResponse)
    )
)]
pub async fn info(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("metadata".to_string()), req).await
}

/// Compare two PDF documents for visual and textual differences [Input: 2 .pdfs | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/compare",
    tag = "PDF Operations",
    request_body(content = CompareJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Comparison completed", body = ApiResponse)
    )
)]
pub async fn compare(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_compare".to_string()), req).await
}

/// Render a single PDF page directly to a PNG image stream [Input: .pdf | Output: .png]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/render-page",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Rendered PNG image binary", content_type = "image/png"),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Render failure")
    )
)]
pub async fn render_page(req: axum::extract::Request) -> axum::response::Response {
    use axum::extract::FromRequest;
    use axum::response::IntoResponse;
    let mut args = serde_json::Map::new();
    let mut temp_files = vec![];

    let content_type = req
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let is_json = content_type.starts_with("application/json");

    if is_json {
        let body_bytes = match axum::body::to_bytes(req.into_body(), get_max_body_limit()).await {
            Ok(b) => b,
            Err(_) => return (axum::http::StatusCode::BAD_REQUEST, "Invalid body").into_response(),
        };
        if let Ok(json_val) = serde_json::from_slice::<serde_json::Value>(&body_bytes) {
            if let Some(obj) = json_val.as_object() {
                args = obj.clone();
            } else {
                return (axum::http::StatusCode::BAD_REQUEST, "Invalid JSON object")
                    .into_response();
            }
        } else {
            return (axum::http::StatusCode::BAD_REQUEST, "Invalid JSON").into_response();
        }
    } else {
        let mut multipart = match axum::extract::Multipart::from_request(req, &()).await {
            Ok(m) => m,
            Err(_) => {
                return (axum::http::StatusCode::BAD_REQUEST, "Invalid multipart").into_response();
            }
        };

        while let Ok(Some(field)) = multipart.next_field().await {
            let name = field.name().unwrap_or("").to_string();
            if name.is_empty() {
                continue;
            }

            let file_name = field.file_name().map(|s| s.to_string());
            let data = match field.bytes().await {
                Ok(d) => d,
                Err(_) => continue,
            };

            if file_name.is_some() || name == "file" || name == "input" {
                let mut temp_file = match tempfile::NamedTempFile::new() {
                    Ok(tf) => tf,
                    Err(_) => {
                        return (
                            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                            "Failed to create temp file",
                        )
                            .into_response();
                    }
                };
                let path = temp_file.path().to_owned();
                use std::io::Write;
                if temp_file.write_all(&data).is_err() {
                    return (
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                        "Failed to write data",
                    )
                        .into_response();
                };
                args.insert(
                    "input".to_string(),
                    serde_json::Value::String(path.to_string_lossy().to_string()),
                );
                temp_files.push(temp_file);
            } else {
                let s = String::from_utf8_lossy(&data).to_string();
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&s) {
                    args.insert(name, val);
                } else {
                    args.insert(name, serde_json::Value::String(s));
                }
            }
        }
    }

    let caller_provided_output = args
        .get("output")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let output_path = if let Some(out) = &caller_provided_output {
        std::path::PathBuf::from(out)
    } else {
        std::env::temp_dir().join(format!("{}.png", uuid::Uuid::new_v4()))
    };

    args.insert(
        "output".to_string(),
        serde_json::Value::String(output_path.to_string_lossy().to_string()),
    );

    let mut request = rmcp::model::CallToolRequestParams::default();
    request.name = "pdf_render".into();
    request.arguments = Some(args);

    match paperpilot_mcp::server::PaperPilotMcpServer::new(None).execute_call_tool(request) {
        Ok(res) => {
            if caller_provided_output.is_some() {
                // If output was provided, return standard JSON response
                let content_blocks = match res {
                    rmcp::model::CallToolResponse::Complete(r) => r.content,
                    _ => vec![],
                };
                let res_json = content_blocks.first().and_then(|b| {
                    if let rmcp::model::ContentBlock::Text(text_block) = b {
                        serde_json::from_str::<serde_json::Value>(&text_block.text).ok()
                    } else {
                        None
                    }
                }).unwrap_or(serde_json::json!({"success": true, "output_path": output_path.to_string_lossy().to_string()}));

                (axum::http::StatusCode::OK, axum::Json(res_json)).into_response()
            } else {
                // If output was not provided, stream the image bytes
                if let Ok(bytes) = std::fs::read(&output_path) {
                    let _ = std::fs::remove_file(&output_path);
                    let mut res = axum::response::Response::new(axum::body::Body::from(bytes));
                    res.headers_mut().insert(
                        axum::http::header::CONTENT_TYPE,
                        axum::http::HeaderValue::from_static("image/png"),
                    );
                    res.into_response()
                } else {
                    (
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                        "File generated but could not be read",
                    )
                        .into_response()
                }
            }
        }
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            e.message.clone(),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/pdf/office-to-markdown",
    request_body = OfficeConvertJsonRequest,
    responses((status = 200, body = ApiResponse))
)]
pub async fn office_to_markdown(
    Json(payload): Json<OfficeConvertJsonRequest>,
) -> impl IntoResponse {
    let input = std::path::PathBuf::from(&payload.input);
    let output = std::path::PathBuf::from(&payload.output);
    match paperpilot_pdf::operations::office::OfficeToMarkdownOperation::execute(&input, &output) {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                result: Some(serde_json::json!({"output": payload.output})),
                error: None,
            }),
        )
            .into_response(),
        Err(e) => {
            let err_str = e.to_string();
            (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    result: None,
                    error: Some(err_str),
                }),
            )
                .into_response()
        }
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/pdf/office-extract-text",
    request_body = OfficeConvertJsonRequest,
    responses((status = 200, body = ApiResponse))
)]
pub async fn office_extract_text(
    Json(payload): Json<OfficeConvertJsonRequest>,
) -> impl IntoResponse {
    let input = std::path::PathBuf::from(&payload.input);
    let output = std::path::PathBuf::from(&payload.output);
    match paperpilot_pdf::operations::office::OfficeExtractTextOperation::execute(&input, &output) {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                result: Some(serde_json::json!({"output": payload.output})),
                error: None,
            }),
        )
            .into_response(),
        Err(e) => {
            let err_str = e.to_string();
            (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    result: None,
                    error: Some(err_str),
                }),
            )
                .into_response()
        }
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/pdf/rag-chunks",
    request_body = RagChunksJsonRequest,
    responses((status = 200, body = ApiResponse))
)]
pub async fn rag_chunks(Json(payload): Json<RagChunksJsonRequest>) -> impl IntoResponse {
    use paperpilot_core::traits::PdfOperation;
    use paperpilot_pdf::document::LopdfDocument;

    let _max_chunk_size = payload.max_chunk_size.unwrap_or(1000);
    let _overlap = payload.overlap.unwrap_or(200);

    let input_path = std::path::PathBuf::from(&payload.input);

    let mut doc = match LopdfDocument::load(&input_path) {
        Ok(d) => d,
        Err(e) => {
            let err_str = e.to_string();
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    result: None,
                    error: Some(err_str),
                }),
            )
                .into_response();
        }
    };

    let op = paperpilot_pdf::operations::rag_chunks::PdfRagChunksOperation::new();
    match op.execute(&mut doc) {
        Ok(_) => {
            let chunks = op.chunks.lock().unwrap().clone();
            let count = chunks.len();
            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    result: Some(serde_json::json!({"chunks": chunks, "count": count})),
                    error: None,
                }),
            )
                .into_response()
        }
        Err(e) => {
            let err_str = e.to_string();
            (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    result: None,
                    error: Some(err_str),
                }),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct WorkflowValidateRequest {
    #[schema(value_type = Object)]
    pub recipe: Option<serde_json::Value>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct WorkflowRunJsonRequest {
    /// Optional output basename template; output is then a directory.
    pub name_template: Option<String>,
    pub input: String,
    pub output: String,
    pub preset: Option<String>,
    #[schema(value_type = Object)]
    pub recipe: Option<serde_json::Value>,
}

/// Discover all built-in declarative workflow presets (Legal Discovery, Clean Scan, Redact & Protect)
#[utoipa::path(
    get,
    path = "/api/v1/workflow/presets",
    tag = "Workflow",
    responses(
        (status = 200, description = "List of workflow presets")
    )
)]
pub async fn workflow_presets() -> impl IntoResponse {
    let presets = paperpilot_core::workflow::get_default_presets();
    (StatusCode::OK, Json(presets))
}

/// Validate a workflow recipe JSON structure before execution
#[utoipa::path(
    post,
    path = "/api/v1/workflow/validate",
    tag = "Workflow",
    request_body = WorkflowValidateRequest,
    responses(
        (status = 200, description = "Recipe validated successfully"),
        (status = 400, description = "Invalid recipe schema")
    )
)]
pub async fn workflow_validate(Json(payload): Json<WorkflowValidateRequest>) -> impl IntoResponse {
    if let Some(recipe_val) = payload.recipe {
        if let Ok(wf) = paperpilot_core::workflow::parse_workflow(
            &recipe_val
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| recipe_val.to_string()),
        ) {
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "valid": true,
                    "steps_count": wf.steps.len()
                })),
            )
        } else {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "valid": false,
                    "error": "Invalid recipe schema"
                })),
            )
        }
    } else {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "valid": false,
                "error": "Missing recipe payload"
            })),
        )
    }
}

/// Execute a multi-step workflow recipe via JSON referencing file paths
#[utoipa::path(
    post,
    path = "/api/v1/workflow/run-json",
    tag = "Workflow",
    request_body = WorkflowRunJsonRequest,
    responses(
        (status = 200, description = "Workflow executed successfully"),
        (status = 400, description = "Invalid preset or recipe"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn workflow_run_json(Json(payload): Json<WorkflowRunJsonRequest>) -> impl IntoResponse {
    if payload.preset.is_some() == payload.recipe.is_some() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error":"Specify exactly one of preset or recipe"})),
        )
            .into_response();
    }
    let workflow = if let Some(preset_name) = &payload.preset {
        match paperpilot_core::workflow::get_preset_by_id(preset_name) {
            Some(w) => w,
            None => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({"status": "error", "error": "Preset not found"})),
                )
                    .into_response();
            }
        }
    } else if let Some(recipe_val) = payload.recipe {
        match paperpilot_core::workflow::parse_workflow(
            &recipe_val
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| recipe_val.to_string()),
        ) {
            Ok(w) => w,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({"status": "error", "error": format!("Invalid recipe JSON: {}", e)})),
                )
                    .into_response();
            }
        }
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"status": "error", "error": "Must provide preset or recipe"})),
        )
            .into_response();
    };

    let input = payload.input;
    let output = payload.output;
    match tokio::task::spawn_blocking(move || {
        paperpilot_pdf::operations::receipts::run_to_path_with_naming(
            std::path::Path::new(&input),
            std::path::Path::new(&output),
            &workflow,
            payload.name_template.as_deref(),
        )
    })
    .await
    {
        Ok(Ok(run)) => {
            let status = if run.receipt.success {
                StatusCode::OK
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (status, Json(serde_json::json!({"status":if run.receipt.success {"success"} else {"error"}, "error":run.receipt.error, "report":run.report_json(), "receipt_path":run.receipt_path}))).into_response()
        }
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error":e.to_string()})),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error":e.to_string()})),
        )
            .into_response(),
    }
}

pub async fn workflow_run(req: axum::extract::Request) -> impl IntoResponse {
    use axum::extract::FromRequest;
    use axum::http::HeaderMap;

    let mut file_bytes = Vec::new();
    let mut preset_name = None;
    let mut recipe_json = None;

    let content_type = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if content_type.starts_with("application/json") {
        let body_bytes = match axum::body::to_bytes(req.into_body(), get_max_body_limit()).await {
            Ok(b) => b,
            Err(_) => {
                return (StatusCode::BAD_REQUEST, "Invalid JSON body").into_response();
            }
        };
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&body_bytes) {
            if let Some(p) = val.get("preset").and_then(|v| v.as_str()) {
                preset_name = Some(p.to_string());
            }
            if let Some(inp) = val.get("input").and_then(|v| v.as_str())
                && let Ok(bytes) = std::fs::read(inp)
            {
                file_bytes = bytes;
            }
        }
    } else {
        let mut multipart = match axum::extract::Multipart::from_request(req, &()).await {
            Ok(m) => m,
            Err(_) => {
                return (StatusCode::BAD_REQUEST, "Invalid multipart request").into_response();
            }
        };

        while let Ok(Some(field)) = multipart.next_field().await {
            let name = field.name().unwrap_or("").to_string();
            let data = match field.bytes().await {
                Ok(d) => d,
                Err(_) => continue,
            };

            if name == "file" || name == "input" {
                file_bytes = data.to_vec();
            } else if name == "preset" {
                preset_name = Some(String::from_utf8_lossy(&data).trim().to_string());
            } else if name == "recipe" {
                recipe_json = Some(String::from_utf8_lossy(&data).trim().to_string());
            }
        }
    }

    let workflow = if let Some(p) = preset_name {
        match paperpilot_core::workflow::get_preset_by_id(&p) {
            Some(w) => w,
            None => {
                return (StatusCode::BAD_REQUEST, "Preset not found").into_response();
            }
        }
    } else if let Some(r) = recipe_json {
        match paperpilot_core::workflow::parse_workflow(&r) {
            Ok(w) => w,
            Err(_) => return (StatusCode::BAD_REQUEST, "Invalid recipe JSON").into_response(),
        }
    } else {
        return (StatusCode::BAD_REQUEST, "Must provide preset or recipe").into_response();
    };

    if file_bytes.is_empty() {
        return (StatusCode::BAD_REQUEST, "Missing input file bytes").into_response();
    }

    let (out_bytes, report) =
        match paperpilot_pdf::operations::workflow::run_workflow_bytes_detailed(
            &file_bytes,
            &workflow,
        ) {
            Ok(res) => res,
            Err(e) => return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"status":"error","error":e.to_string(),"report":e.report})),
            )
                .into_response(),
        };

    let mut headers = HeaderMap::new();
    headers.insert("Content-Type", "application/pdf".parse().unwrap());
    headers.insert(
        "X-Workflow-Steps-Executed",
        report.steps_completed.to_string().parse().unwrap(),
    );
    headers.insert(
        "X-Workflow-Steps-Skipped",
        report.steps_skipped.to_string().parse().unwrap(),
    );
    headers.insert(
        "X-Workflow-Duration-Ms",
        report.duration_ms.to_string().parse().unwrap(),
    );

    (StatusCode::OK, headers, out_bytes).into_response()
}

pub async fn workspace_search_handler(Json(payload): Json<serde_json::Value>) -> impl IntoResponse {
    let input = payload
        .get("input")
        .or_else(|| payload.get("dir"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let query = payload.get("query").and_then(|v| v.as_str()).unwrap_or("");

    use paperpilot_core::traits::PdfOperation;
    use paperpilot_pdf::document::LopdfDocument;

    let path = std::path::PathBuf::from(input);
    let mut matches = Vec::new();
    if path.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&path) {
            for entry in entries.flatten() {
                let ep = entry.path();
                if ep
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|s| s.eq_ignore_ascii_case("pdf"))
                    .unwrap_or(false)
                {
                    if let Ok(mut doc) = LopdfDocument::load(&ep) {
                        let op = paperpilot_pdf::operations::search::SearchOperation::new(
                            query.to_string(),
                        );
                        if op.execute(&mut doc).is_ok() {
                            let p = op.match_pages.lock().unwrap().clone();
                            matches.extend(p);
                        }
                    }
                }
            }
        }
        (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                result: Some(serde_json::json!({ "matches": matches })),
                error: None,
            }),
        )
            .into_response()
    } else {
        let mut doc = match LopdfDocument::load(&path) {
            Ok(d) => d,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse {
                        success: false,
                        result: None,
                        error: Some(e.to_string()),
                    }),
                )
                    .into_response();
            }
        };

        let op = paperpilot_pdf::operations::search::SearchOperation::new(query.to_string());
        match op.execute(&mut doc) {
            Ok(_) => {
                let matches = op.match_pages.lock().unwrap().clone();
                (
                    StatusCode::OK,
                    Json(ApiResponse {
                        success: true,
                        result: Some(serde_json::json!({ "matches": matches })),
                        error: None,
                    }),
                )
                    .into_response()
            }
            Err(e) => (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    result: None,
                    error: Some(e.to_string()),
                }),
            )
                .into_response(),
        }
    }
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn test_convert_error_handling() {
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/pdf/convert")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"input": "invalid.pdf", "output": "invalid.docx", "format": "docx"}"#,
            ))
            .unwrap();

        let res = super::convert(req).await.into_response();
        assert!(res.status().is_client_error() || res.status().is_server_error());
    }

    #[tokio::test]
    async fn test_convert_format_mapping() {
        let formats = vec!["docx", "xlsx", "pptx", "html", "markdown", "excel", "csv"];
        for format in formats {
            let body = format!(
                r#"{{"input": "invalid.pdf", "output": "invalid.{}", "format": "{}"}}"#,
                format, format
            );
            let req = Request::builder()
                .method("POST")
                .uri("/api/v1/pdf/convert")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap();

            let res = super::convert(req).await.into_response();
            let status = res.status();
            assert!(status.is_client_error() || status.is_server_error());

            let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            let body_str = String::from_utf8_lossy(&body_bytes);
            // It should NOT be "Unknown tool" because the tool was mapped correctly.
            assert!(
                !body_str.contains("Unknown tool"),
                "Format {} was not mapped correctly: {}",
                format,
                body_str
            );
        }

        // Test an unknown format
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/pdf/convert")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"input": "invalid.pdf", "output": "invalid.unknown", "format": "unknown"}"#,
            ))
            .unwrap();
        let res = super::convert(req).await.into_response();
        let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let body_str = String::from_utf8_lossy(&body_bytes);
        assert!(body_str.contains("Unknown tool"));
    }

    #[tokio::test]
    async fn test_pdf_rotate_pages_optional() {
        let _req = McpExecRequest {
            tool: "pdf_rotate".to_string(),
            arguments: Some(json!({ "input": "test.pdf", "angle": 90, "output": "out.pdf" })),
        };
        // Just verify it doesn't fail at param mapping by passing empty req object and asserting logic
        // Actually, we'd need to mock execute_call_tool. Since execute_call_tool is static and uses global tools, we can test it directly.
    }

    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use axum::response::IntoResponse;
    use serde_json::json;

    #[tokio::test]
    async fn test_mcp_exec_handles_invalid_arguments() {
        let req = McpExecRequest {
            tool: "pdf_render".to_string(),
            arguments: Some(json!("not an object")),
        };
        let res = mcp_exec(axum::Json(req)).await;
        assert_eq!(
            res.into_response().status(),
            axum::http::StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn test_render_page_handles_invalid_multipart() {
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/pdf/render-page")
            .body(Body::empty())
            .unwrap();

        let res = render_page(req).await;
        assert_eq!(
            res.into_response().status(),
            axum::http::StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn test_render_page_handles_json_object() {
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/pdf/render-page")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"input": "invalid.pdf", "page": 1, "output": "/tmp/out.png"}"#,
            ))
            .unwrap();

        let res = render_page(req).await.into_response();
        // Since execute_call_tool fails cleanly due to invalid.pdf missing, we expect INTERNAL_SERVER_ERROR,
        // but we verify that parsing didn't fail with BAD_REQUEST
        assert_eq!(res.status(), axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_render_page_handles_json_non_object() {
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/pdf/render-page")
            .header("content-type", "application/json")
            .body(Body::from(r#"["not", "an", "object"]"#))
            .unwrap();

        let res = render_page(req).await.into_response();
        assert_eq!(res.status(), axum::http::StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_workflow_presets_handler() {
        let res = workflow_presets().await.into_response();
        assert_eq!(res.status(), axum::http::StatusCode::OK);
    }

    #[tokio::test]
    async fn test_workflow_validate_handler() {
        let preset = paperpilot_core::workflow::get_preset_by_id("preset-clean-scan").unwrap();
        let preset_val = serde_json::to_value(&preset).unwrap();
        let req = WorkflowValidateRequest {
            recipe: Some(preset_val),
        };
        let res = workflow_validate(axum::Json(req)).await.into_response();
        assert_eq!(res.status(), axum::http::StatusCode::OK);
    }

    #[tokio::test]
    async fn test_workflow_run_json_invalid_preset() {
        let req = WorkflowRunJsonRequest {
            name_template: None,
            input: "in.pdf".to_string(),
            output: "out.pdf".to_string(),
            preset: Some("bad-preset".to_string()),
            recipe: None,
        };
        let res = workflow_run_json(axum::Json(req)).await.into_response();
        assert_eq!(res.status(), axum::http::StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_get_max_body_limit_parsing() {
        // Test default when unset
        unsafe {
            std::env::remove_var("PAPERPILOT_MAX_BODY_LIMIT_MB");
        }
        assert_eq!(get_max_body_limit(), 100 * 1024 * 1024);

        // Test 0 => unlimited (usize::MAX)
        unsafe {
            std::env::set_var("PAPERPILOT_MAX_BODY_LIMIT_MB", "0");
        }
        assert_eq!(get_max_body_limit(), usize::MAX);

        // Test "unlimited" (case-insensitive) => unlimited (usize::MAX)
        unsafe {
            std::env::set_var("PAPERPILOT_MAX_BODY_LIMIT_MB", "unlimited");
        }
        assert_eq!(get_max_body_limit(), usize::MAX);

        unsafe {
            std::env::set_var("PAPERPILOT_MAX_BODY_LIMIT_MB", "UNLIMITED");
        }
        assert_eq!(get_max_body_limit(), usize::MAX);

        // Test "none" => unlimited (usize::MAX)
        unsafe {
            std::env::set_var("PAPERPILOT_MAX_BODY_LIMIT_MB", "none");
        }
        assert_eq!(get_max_body_limit(), usize::MAX);

        // Test positive integer N => N * 1024 * 1024
        unsafe {
            std::env::set_var("PAPERPILOT_MAX_BODY_LIMIT_MB", "50");
        }
        assert_eq!(get_max_body_limit(), 50 * 1024 * 1024);

        unsafe {
            std::env::set_var("PAPERPILOT_MAX_BODY_LIMIT_MB", "200");
        }
        assert_eq!(get_max_body_limit(), 200 * 1024 * 1024);

        // Clean up
        unsafe {
            std::env::remove_var("PAPERPILOT_MAX_BODY_LIMIT_MB");
        }
    }
}
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct PdfValidateSignaturesJsonRequest {
    /// Input PDF document path or base64 encoded bytes
    #[schema(example = "contract.pdf")]
    pub input: String,
    /// Output JSON report path
    #[schema(example = "report.json")]
    pub output: String,
    /// Capture and report pre-sign incremental update tamper forensics / baseline integrity
    #[schema(example = false)]
    #[serde(default)]
    pub baseline: bool,
}

/// Validate Digital Signatures [Cryptographically verify digital signatures, certificate chains, and document integrity.] [Input: .pdf | Output: .json]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/validate-signatures",
    request_body(content = PdfValidateSignaturesJsonRequest, description = "Validate Signatures arguments", content_type = "application/json"),
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Validate Digital Signatures completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_validate_signatures(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_validate_signatures".to_string()), req).await
}
/// Booklet Imposition [Reorder and impose pages for 2-sided folding booklet printing.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/booklet",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Booklet Imposition completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_booklet(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(axum::extract::Path("pdf_booklet".to_string()), req).await
}
/// N-Up Page Imposition [Combine multiple pages per sheet in a 2, 4, 9, or 16-up grid layout.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/nup",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "N-Up Page Imposition completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_nup(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_nup".to_string()), req).await
}
/// Scale Page Dimensions [Scale page dimensions between standard formats or percentages.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/scale-pages",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Scale Page Dimensions completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_scale_pages(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_scale_pages".to_string()), req).await
}
/// Remove Digital Signatures [Strip digital signature fields, cryptographic locks, and widget annotations.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/remove-signatures",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Remove Digital Signatures completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_remove_signatures(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_remove_signatures".to_string()), req).await
}
/// Stamp Image & Logo [Place coordinate-exact images, logos, and badges onto PDF pages.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/stamp",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Stamp Image & Logo completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_stamp(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_stamp".to_string()), req).await
}
/// Overlay & Underlay Stationary [Apply letterheads, watermarked stationary, and templates as background or foreground.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/overlay-underlay",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Overlay & Underlay Stationary completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_overlay_underlay(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_overlay_underlay".to_string()), req).await
}
/// Auto Upright Orientation [Heuristically detect text baseline and rotation angle to automatically upright pages.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/auto-rotate",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Auto Upright Orientation completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_auto_rotate(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_auto_rotate".to_string()), req).await
}
/// Stitch Continuous Canvas [Combine multiple pages vertically or horizontally into a continuous single-page canvas.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/stitch-canvas",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Stitch Continuous Canvas completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_stitch_canvas(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_stitch_canvas".to_string()), req).await
}
/// PDF Portfolio Attachments [Inspect, extract, or embed file attachments into PDF portfolios.] [Input: .pdf | Output: .json]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/attachments",
    tag = "PDF Operations",
    request_body(content = PdfAttachmentsJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "PDF Portfolio Attachments completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_attachments(req: axum::extract::Request) -> impl IntoResponse {
    let mut args = serde_json::Map::new();

    // We get query parameters if they exist to pass action / file_name / etc.
    let uri = req.uri().clone();
    #[allow(clippy::collapsible_if)]
    if let Some(query) = uri.query() {
        if let Ok(params) = serde_urlencoded::from_str::<serde_json::Value>(query) {
            if let Some(obj) = params.as_object() {
                for (k, v) in obj {
                    args.insert(k.clone(), v.clone());
                }
            }
        }
    }

    let action_str = args
        .get("action")
        .and_then(|v| v.as_str())
        .unwrap_or("list")
        .to_string();

    let mut response = handle_tool(Path("pdf_attachments".to_string()), req)
        .await
        .into_response();

    if response.status() == StatusCode::OK {
        if action_str == "list" {
            response
                .headers_mut()
                .insert("Content-Type", "application/json".parse().unwrap());
        } else if action_str == "extract" {
            response
                .headers_mut()
                .insert("Content-Type", "application/octet-stream".parse().unwrap());
        } else {
            response
                .headers_mut()
                .insert("Content-Type", "application/pdf".parse().unwrap());
        }
    }

    response
}
/// Cryptographic Timestamp TSA [Apply RFC 3161 cryptographically verified TSA timestamp tokens.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/timestamp",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Cryptographic Timestamp TSA completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_timestamp(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_timestamp".to_string()), req).await
}
/// Modify PDF Permissions [Configure user and owner permissions for printing, copying, and modification.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/change-permissions",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Modify PDF Permissions completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_change_permissions(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_change_permissions".to_string()), req).await
}
/// Split Scanned Book Spine: Detect center binding gutter spine and split two-up page scans into single pages. [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/split-scanned-book",
    tag = "PDF Operations",
    request_body(content = PdfSplitScannedBookJsonRequest, description = "JSON request containing file paths and split options", content_type = "application/json"),
    responses(
        (status = 200, description = "Split successful"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_split_scanned_book(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_split_scanned_book".to_string()), req).await
}
/// Comic Archive Conversion [Convert between PDF documents and comic book archive formats (CBZ/CBR).] [Input: .pdf | Output: .cbr]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/comic-archive",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Comic Archive Conversion completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_comic_archive(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_comic_archive".to_string()), req).await
}
#[derive(Deserialize, Serialize, ToSchema)]
pub struct PdfInvertColorsJsonRequest {
    #[schema(example = "tests/e2e_fixtures/real/single_page.pdf")]
    pub input: String,
    #[schema(example = "tests/e2e_fixtures/out/penta_e2e/inverted.pdf")]
    pub output: String,
    #[schema(example = "dark_mode")]
    pub mode: Option<String>,
    #[schema(example = "1")]
    pub pages: Option<String>,
}

/// Invert PDF colors or apply dark mode [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/invert-colors",
    tag = "PDF Operations",
    request_body(content = PdfInvertColorsJsonRequest, description = "JSON configuration", content_type = "application/json"),
    responses(
        (status = 200, description = "Colors inverted successfully", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_invert_colors(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_invert_colors".to_string()), req).await
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PdfSplitScannedBookJsonRequest {
    pub input: String,
    pub output: String,
    #[schema(example = "ltr")]
    pub reading_direction: Option<String>,
    #[schema(example = 0.0)]
    pub gutter_overlap: Option<f32>,
    #[schema(example = false)]
    pub split_horizontal: Option<bool>,
}
/// Split PDF by Outline [Split multi-chapter PDF documents based on their /Outlines bookmark hierarchy] [Input: .pdf | Output: .zip]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/split-by-outline",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Split PDF by Outline completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_split_by_outline(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_split_by_outline".to_string()), req).await
}

/// Alternating PDF Merge [Interleave pages from two PDF documents.] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/merge-alternate",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Alternating PDF Merge completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_merge_alternate(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_merge_alternate".to_string()), req).await
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct PdfPosterizeJsonRequest {
    /// Document identifier (file path or URL)
    pub input: String,
    /// Output document path
    pub output: String,
    /// Target paper sheet size: "a4", "letter", "legal", or "custom" (default: "a4")
    pub target_sheet: Option<String>,
    /// Explicit grid columns (optional)
    pub grid_cols: Option<u32>,
    /// Explicit grid rows (optional)
    pub grid_rows: Option<u32>,
    /// Overlap margin in points between adjacent tiles (default: 14.17 pt ~= 5mm)
    pub overlap_pt: Option<f32>,
    /// Scale factor multiplier (default: 1.0)
    pub scale: Option<f32>,
    /// Include corner cut trim marks and tile coordinates (default: true)
    pub include_guides: Option<bool>,
}

/// Multi-Sheet Poster Tile Slicer [Tile oversized PDF pages across a grid of standard printable sheets with overlap margins and cut guides] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/posterize",
    tag = "PDF Operations",
    request_body(content = PdfPosterizeJsonRequest, description = "Multi-Sheet Poster Tile Slicer", content_type = "application/json"),
    responses(
        (status = 200, description = "Multi-Sheet Poster Tile Slicer completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_posterize(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_posterize".to_string()), req).await
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct PdfDedupStreamsJsonRequest {
    // Add specific options here if needed later
}

/// Lossless Stream Deduplication [Lossless hash-based indirect object stream deduplication & CMYK-safe image compression] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/dedup-streams",
    request_body(content = PdfDedupStreamsJsonRequest, description = "Lossless hash-based indirect object stream deduplication & CMYK-safe image compression", content_type = "application/json"),
    responses(
        (status = 200, description = "Lossless Stream Deduplication completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    ),
    tag = "PDF Operations"
)]
pub async fn pdf_dedup_streams(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_dedup_streams".to_string()), req).await
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct PdfToEpubJsonRequest {
    #[schema(example = "document.pdf")]
    pub input: String,
    #[schema(example = "document.epub")]
    pub output: String,
    #[schema(example = "Document Title")]
    pub title: Option<String>,
    #[schema(example = "Author Name")]
    pub author: Option<String>,
    #[schema(example = "en")]
    pub language: Option<String>,
}

/// PDF to EPUB 3.0 [Convert fixed-layout PDF documents into reflowable EPUB 3.0 eBooks] [Input: .pdf | Output: .epub]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/to-epub",
    request_body(content = PdfToEpubJsonRequest, description = "PDF to EPUB 3.0 conversion parameters", content_type = "application/json"),
    tag = "PDF Operations",
    responses(
        (status = 200, description = "PDF to EPUB 3.0 completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_to_epub(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_to_epub".to_string()), req).await
}

#[utoipa::path(
    post,
    path = "/v1/automation/watchers",
    tag = "Workflow",
    request_body(content = StartWatcherRequest, description = "Start a hot folder watcher", content_type = "application/json"),
    responses(
        (status = 201, description = "Watcher started", body = StartWatcherResponse),
        (status = 400, description = "Invalid request arguments")
    )
)]
pub async fn start_watcher(
    axum::extract::State(registry): axum::extract::State<WatcherRegistry>,
    axum::extract::Json(req): axum::extract::Json<StartWatcherRequest>,
) -> impl IntoResponse {
    let watcher_id = format!("watcher_{}", uuid::Uuid::new_v4().simple());
    let id = watcher_id.clone();
    let config = WatchConfig {
        directory: req.dir.into(),
        recipe: req.recipe,
        output_dir: req.output_dir.map(Into::into),
        error_dir: req.error_dir.map(Into::into),
        move_original: req.move_original.map(Into::into),
        settle_delay_ms: req.settle_delay_ms.unwrap_or(500),
        once: false,
    };
    match tokio::task::spawn_blocking(move || {
        registry.start_with_naming(id, config, req.name_template, std::sync::Arc::new(|_| {}))
    })
    .await
    {
        Ok(Ok(snapshot)) => (
            StatusCode::CREATED,
            Json(StartWatcherResponse {
                watcher_id,
                status: serde_json::to_value(snapshot.status)
                    .ok()
                    .and_then(|v| v.as_str().map(|s| s.to_string()))
                    .unwrap_or_else(|| "unknown".to_string()),
                dir: snapshot.directory.to_string_lossy().into(),
                recipe: snapshot.recipe_name,
            }),
        )
            .into_response(),
        Ok(Err(e)) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error":e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/v1/automation/watchers",
    tag = "Workflow",
    responses(
        (status = 200, description = "List of active watchers", body = WatcherListResponse)
    )
)]
pub async fn list_watchers(
    axum::extract::State(registry): axum::extract::State<WatcherRegistry>,
) -> impl IntoResponse {
    let watchers = registry
        .list()
        .into_iter()
        .map(|h| WatcherSummary {
            watcher_id: h.id,
            status: serde_json::to_value(h.status)
                .ok()
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_else(|| "unknown".to_string()),
            dir: h.directory.to_string_lossy().into(),
            recipe: h.recipe_name,
            last_processed_file: h.last_processed_file.map(|p| p.to_string_lossy().into()),
            last_processed_at: h.last_processed_at,
            total_processed: h.succeeded + h.failed,
            succeeded: h.succeeded,
            failed: h.failed,
            last_error: h.last_error,
            last_output: h.last_output.map(|p| p.to_string_lossy().into()),
            last_receipt: h.last_receipt.map(|p| p.to_string_lossy().into()),
        })
        .collect();
    (StatusCode::OK, Json(WatcherListResponse { watchers }))
}

#[utoipa::path(
    delete,
    path = "/v1/automation/watchers/{id}",
    tag = "Workflow",
    responses(
        (status = 204, description = "Watcher stopped"),
        (status = 404, description = "Watcher not found")
    )
)]
pub async fn stop_watcher(
    axum::extract::Path(id): axum::extract::Path<String>,
    axum::extract::State(registry): axum::extract::State<WatcherRegistry>,
) -> impl IntoResponse {
    match tokio::task::spawn_blocking(move || registry.remove(&id)).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT,
        Ok(Err(_)) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[utoipa::path(
    post,
    path = "/v1/automation/run",
    tag = "Workflow",
    responses(
        (status = 200, description = "Recipe run completed", body = RunRecipeOnceResponse),
        (status = 400, description = "Invalid request arguments")
    )
)]
pub async fn run_recipe_once(mut multipart: axum::extract::Multipart) -> impl IntoResponse {
    let mut file_bytes = None;
    let mut recipe_content = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = match field.name() {
            Some(n) => n.to_string(),
            None => continue,
        };
        if name == "file" {
            if let Ok(bytes) = field.bytes().await {
                file_bytes = Some(bytes);
            }
        } else if name == "recipe" {
            if let Ok(data) = field.bytes().await {
                recipe_content = Some(String::from_utf8_lossy(&data).to_string());
            }
        }
    }

    let (bytes, r_content) = match (file_bytes, recipe_content) {
        (Some(f), Some(r)) => (f, r),
        _ => {
            return (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(serde_json::json!({"error": "Missing file or recipe"})),
            )
                .into_response();
        }
    };

    let workflow =
        if r_content.starts_with('{')
            || r_content.contains("op =")
            || r_content.contains("version =")
        {
            match parse_workflow(&r_content) {
                Ok(w) => w,
                Err(e) => {
                    return (
                        axum::http::StatusCode::BAD_REQUEST,
                        axum::Json(serde_json::json!({"error": e.to_string()})),
                    )
                        .into_response();
                }
            }
        } else {
            match get_preset_by_id(&r_content) {
                Some(w) => w,
                None => return (
                    axum::http::StatusCode::BAD_REQUEST,
                    axum::Json(
                        serde_json::json!({"error": format!("Preset not found: {}", r_content)}),
                    ),
                )
                    .into_response(),
            }
        };

    match run_workflow_bytes_detailed(&bytes, &workflow) {
        Ok((out, report)) => {
            let b64 = base64::prelude::BASE64_STANDARD.encode(&out);
            let receipt = serde_json::to_value(report).unwrap();
            (
                axum::http::StatusCode::OK,
                axum::Json(RunRecipeOnceResponse {
                    success: true,
                    output_bytes: b64,
                    receipt,
                }),
            )
                .into_response()
        }
        Err(failure) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(serde_json::json!({"error": failure.cause.to_string()})),
        )
            .into_response(),
    }
}

/// Execute pdf_encrypt operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_encrypt",
    tag = "PDF Operations",
    request_body(content = PdfEncryptJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_encrypt(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_encrypt".to_string()), req).await
}

/// Execute pdf_decrypt operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_decrypt",
    tag = "PDF Operations",
    request_body(content = PdfDecryptJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_decrypt(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_decrypt".to_string()), req).await
}

/// Execute pdf_sanitize operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_sanitize",
    tag = "PDF Operations",
    request_body(content = PdfSanitizeJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_sanitize(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_sanitize".to_string()), req).await
}

/// Execute pdf_redact operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_redact",
    tag = "PDF Operations",
    request_body(content = PdfRedactJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_redact(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_redact".to_string()), req).await
}

/// Execute pdf_read_form operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_read_form",
    tag = "PDF Operations",
    request_body(content = PdfReadFormJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_read_form(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_read_form".to_string()), req).await
}

/// Execute pdf_fill_form operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_fill_form",
    tag = "PDF Operations",
    request_body(content = PdfFillFormJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_fill_form(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_fill_form".to_string()), req).await
}

/// Execute pdf_flatten operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_flatten",
    tag = "PDF Operations",
    request_body(content = PdfFlattenJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_flatten(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_flatten".to_string()), req).await
}

/// Execute pdf_create_form_field operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_create_form_field",
    tag = "PDF Operations",
    request_body(content = PdfCreateFormFieldJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_create_form_field(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_create_form_field".to_string()), req).await
}

/// Execute pdf_bates operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_bates",
    tag = "PDF Operations",
    request_body(content = PdfBatesJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_bates(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_bates".to_string()), req).await
}

/// Execute pdf_merge operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_merge",
    tag = "PDF Operations",
    request_body(content = PdfMergeJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_merge(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_merge".to_string()), req).await
}

/// Execute pdf_split operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_split",
    tag = "PDF Operations",
    request_body(content = PdfSplitJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_split(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_split".to_string()), req).await
}

/// Execute pdf_rotate operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_rotate",
    tag = "PDF Operations",
    request_body(content = PdfRotateJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_rotate(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_rotate".to_string()), req).await
}

/// Execute pdf_crop operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_crop",
    tag = "PDF Operations",
    request_body(content = PdfCropJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_crop(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_crop".to_string()), req).await
}

/// Execute pdf_delete_pages operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_delete_pages",
    tag = "PDF Operations",
    request_body(content = PdfDeletePagesJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_delete_pages(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_delete_pages".to_string()), req).await
}

/// Execute pdf_reorder_pages operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_reorder_pages",
    tag = "PDF Operations",
    request_body(content = PdfReorderPagesJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_reorder_pages(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_reorder_pages".to_string()), req).await
}

/// Execute pdf_extract_pages operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_extract_pages",
    tag = "PDF Operations",
    request_body(content = PdfExtractPagesJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_extract_pages(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_extract_pages".to_string()), req).await
}

/// Execute pdf_to_html operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_to_html",
    tag = "PDF Operations",
    request_body(content = PdfToHtmlJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_to_html(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_to_html".to_string()), req).await
}

/// Execute pdf_to_markdown operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_to_markdown",
    tag = "PDF Operations",
    request_body(content = PdfToMarkdownJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_to_markdown(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_to_markdown".to_string()), req).await
}

/// Execute document_to_markdown operation (alias for pdf_to_markdown)
pub async fn document_to_markdown(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_to_markdown".to_string()), req).await
}

/// Execute pdf_to_json operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_to_json",
    tag = "PDF Operations",
    request_body(content = PdfToJsonJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_to_json(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_to_json".to_string()), req).await
}

/// Execute json_to_pdf operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/json_to_pdf",
    tag = "PDF Operations",
    request_body(content = JsonToPdfJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn json_to_pdf(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("json_to_pdf".to_string()), req).await
}

/// Execute pdf_to_pdf_a operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_to_pdf_a",
    tag = "PDF Operations",
    request_body(content = PdfToPdfAJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_to_pdf_a(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_to_pdf_a".to_string()), req).await
}

/// Execute pdf_linearize operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_linearize",
    tag = "PDF Operations",
    request_body(content = PdfLinearizeJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_linearize(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_linearize".to_string()), req).await
}

/// Execute pdf_repair operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_repair",
    tag = "PDF Operations",
    request_body(content = PdfRepairJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_repair(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_repair".to_string()), req).await
}

/// Execute pdf_extract_text operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_extract_text",
    tag = "PDF Operations",
    request_body(content = PdfExtractTextJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_extract_text(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_extract_text".to_string()), req).await
}

/// Execute pdf_ocr operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_ocr",
    tag = "PDF Operations",
    request_body(content = PdfOcrJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_ocr(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_ocr".to_string()), req).await
}

/// Execute pdf_extract_tables operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_extract_tables",
    tag = "PDF Operations",
    request_body(content = PdfExtractTablesJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_extract_tables(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_extract_tables".to_string()), req).await
}

/// Execute document_pii_scan operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/document_pii_scan",
    tag = "PDF Operations",
    request_body(content = DocumentPiiScanJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn document_pii_scan(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("document_pii_scan".to_string()), req).await
}

/// Execute pdf_bookmarks operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_bookmarks",
    tag = "PDF Operations",
    request_body(content = PdfBookmarksJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_bookmarks(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_bookmarks".to_string()), req).await
}

/// Execute pdf_header_footer operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_header_footer",
    tag = "PDF Operations",
    request_body(content = PdfHeaderFooterJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_header_footer(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_header_footer".to_string()), req).await
}

/// Execute pdf_classify_type operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_classify_type",
    tag = "PDF Operations",
    request_body(content = PdfClassifyTypeJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_classify_type(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_classify_type".to_string()), req).await
}

/// Execute pdf_compare operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_compare",
    tag = "PDF Operations",
    request_body(content = PdfCompareJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_compare(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_compare".to_string()), req).await
}

/// Execute pdf_hash operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_hash",
    tag = "PDF Operations",
    request_body(content = PdfHashJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_hash(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_hash".to_string()), req).await
}

/// Execute pdf_validate operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_validate",
    tag = "PDF Operations",
    request_body(content = PdfValidateJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_validate(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_validate".to_string()), req).await
}

/// Execute pdf_render operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_render",
    tag = "PDF Operations",
    request_body(content = PdfRenderJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_render(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_render".to_string()), req).await
}

/// Execute pdf_rag_chunks operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/pdf_rag_chunks",
    tag = "PDF Operations",
    request_body(content = PdfRagChunksJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_rag_chunks(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_rag_chunks".to_string()), req).await
}

/// Execute pdf_chunk operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/chunk",
    tag = "PDF Operations",
    request_body(content = PdfChunkJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ChunkResultSchema),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn pdf_chunk_endpoint(req: axum::extract::Request) -> impl IntoResponse {
    let content_type = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if content_type.starts_with("application/json") {
        let body_bytes = match axum::body::to_bytes(req.into_body(), get_max_body_limit()).await {
            Ok(b) => b,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "success": false,
                        "error": format!("Failed to read request body: {}", e)
                    })),
                )
                    .into_response();
            }
        };

        let payload: PdfChunkJsonRequest = match serde_json::from_slice(&body_bytes) {
            Ok(p) => p,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "success": false,
                        "error": format!("Invalid JSON payload: {}", e)
                    })),
                )
                    .into_response();
            }
        };

        let target_tokens = payload.target_tokens.unwrap_or(500);
        let overlap_tokens = payload.overlap_tokens.unwrap_or(50);
        let strip_boilerplate = payload.strip_boilerplate.unwrap_or(true);
        let break_on_headings = payload.break_on_headings.unwrap_or(true);

        let options = paperpilot_pdf::operations::pdf_chunk::ChunkOptions {
            target_tokens,
            overlap_tokens,
            strip_boilerplate,
            break_on_headings,
            include_bbox: false,
        };

        let doc_source =
            match paperpilot_core::document_source::DocumentSource::open(&payload.input, None) {
                Ok(ds) => ds,
                Err(e) => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({
                            "success": false,
                            "error": format!("Failed to open document: {}", e)
                        })),
                    )
                        .into_response();
                }
            };

        let result = match paperpilot_pdf::operations::pdf_chunk::PdfChunkOperation::chunk_source(
            &doc_source,
            options,
        ) {
            Ok(r) => r,
            Err(e) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({
                        "success": false,
                        "error": format!("Chunking failed: {}", e)
                    })),
                )
                    .into_response();
            }
        };

        if let Some(ref out_path) = payload.output {
            let out_p = std::path::Path::new(out_path);
            if let Some(parent) = out_p.parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }
            if let Ok(json_str) = serde_json::to_string_pretty(&result) {
                let _ = std::fs::write(out_p, json_str);
            }
        }

        (StatusCode::OK, Json(result)).into_response()
    } else {
        handle_tool(Path("pdf_chunk".to_string()), req)
            .await
            .into_response()
    }
}

/// Execute workspace_search operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/workspace_search",
    tag = "PDF Operations",
    request_body(content = WorkspaceSearchJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn workspace_search(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("workspace_search".to_string()), req).await
}

/// Execute semantic_search operation
#[utoipa::path(
    post,
    path = "/api/v1/pdf/semantic_search",
    tag = "PDF Operations",
    request_body(content = SemanticSearchJsonRequest, description = "JSON configuration or multipart form"),
    responses(
        (status = 200, description = "Execution successful", body = ApiResponse),
        (status = 400, description = "Invalid input arguments", body = ApiResponse),
        (status = 500, description = "Engine execution errors", body = ApiResponse)
    )
)]
pub async fn semantic_search(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("semantic_search".to_string()), req).await
}
/// Extract Keywords & Patterns [Scan document for custom keywords and regex patterns with match contexts [Input: .pdf | Output: .json]] [Input: .pdf | Output: .json]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/extract-patterns",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Extract Keywords & Patterns completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_extract_patterns(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_extract_patterns".to_string()), req).await
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DoctorCheckResultSchema {
    #[schema(example = "Temp Directory: /tmp (writable & ephemeral cleanup verified)")]
    pub name: String,
    #[schema(example = true)]
    pub passed: bool,
    #[schema(example = "Temp directory is writable and files can be cleanly deleted.")]
    pub message: String,
    #[schema(nullable)]
    pub suggestion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DoctorReportSchema {
    #[schema(example = "1794345649")]
    pub timestamp: String,
    #[schema(example = "Healthy")]
    pub status: String,
    pub checks: Vec<DoctorCheckResultSchema>,
}

/// Run system diagnostics and offline dependency checks
#[utoipa::path(
    get,
    path = "/api/v1/doctor",
    tag = "Health",
    responses(
        (status = 200, description = "System diagnostics report", body = DoctorReportSchema)
    )
)]
pub async fn doctor() -> impl IntoResponse {
    let report = paperpilot_core::diagnostics::run_diagnostics();
    (StatusCode::OK, Json(report))
}
/// Convert PDF to Animated GIF [Convert multi-page PDF documents into animated looping GIF previews] [Input: .pdf | Output: .gif]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/to-gif",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Convert PDF to Animated GIF completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_to_gif(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_to_gif".to_string()), req).await
}
/// Generate Showcase GIF [Generate animated showcase demo GIF comparing before and after transformations] [Input: .pdf | Output: .gif]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/showcase-gif",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Generate Showcase GIF completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn showcase_gif(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("showcase_gif".to_string()), req).await
}
/// Combine Images into Animated GIF [Stitch a sequence of images into a single animated looping GIF] [Input: .png | Output: .gif]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/images-to-gif",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Combine Images into Animated GIF completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn images_to_gif(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("images_to_gif".to_string()), req).await
}
/// Optimize Image for Vision LLMs [Downscale and optimize images for LLM vision token economy and clarity] [Input: .image | Output: .image]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/img-optimize-for-llm",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Optimize Image for Vision LLMs completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn img_optimize_for_llm(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("img_optimize_for_llm".to_string()), req).await
}
/// Deskew Document Image [Detect text angle and straighten tilted scanned document images] [Input: .image | Output: .image]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/img-deskew",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Deskew Document Image completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn img_deskew(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("img_deskew".to_string()), req).await
}
/// Convert Image Format [Convert images between PNG, JPEG, WebP, TIFF, and AVIF formats] [Input: .image | Output: .image]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/img-convert",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Convert Image Format completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn img_convert(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("img_convert".to_string()), req).await
}
/// Auto-Crop Image to Content [Detect document boundaries and auto-crop background margins from scanned images] [Input: .image | Output: .image]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/img-crop-to-content",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Auto-Crop Image to Content completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn img_crop_to_content(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("img_crop_to_content".to_string()), req).await
}
/// Redact Sensitive Image Regions [Apply permanent, irreversible pixel-level redaction over sensitive image regions] [Input: .image | Output: .image]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/img-redact",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Redact Sensitive Image Regions completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn img_redact(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("img_redact".to_string()), req).await
}
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PdfEditTextJsonRequest {
    #[schema(example = "tests/e2e_fixtures/real/single_page.pdf")]
    pub input: String,
    #[schema(example = "tests/e2e_fixtures/out/penta_e2e/pdf_edit_text_out.pdf")]
    pub output: Option<String>,
    #[schema(example = "Helo")]
    pub find: String,
    #[schema(example = "Hello")]
    pub replace: String,
    #[schema(example = 1)]
    pub page: Option<u32>,
    #[schema(example = 1)]
    pub occurrence: Option<u32>,
    #[schema(example = true)]
    pub match_case: Option<bool>,
}

/// Edit PDF Text [Find and replace text typos in-place inside PDF content streams] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/edit-text",
    tag = "PDF Operations",
    request_body(content = PdfEditTextJsonRequest, description = "JSON configuration", content_type = "application/json"),
    responses(
        (status = 200, description = "Edit PDF Text completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_edit_text(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_edit_text".to_string()), req).await
}
/// OCR Image [Extract text directly from PNG/JPEG images using local OCR] [Input: .image | Output: .text]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/ocr-image",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "OCR Image completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn ocr_image(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("ocr-image".to_string()), req).await
}
/// Document to Tree [Build a deterministic hierarchical bookmark and heading tree index with page ranges and token estimates for vectorless RAG.] [Input: .PDF | Output: .JSON]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/to-tree",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Document to Tree completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn to_tree(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("to_tree".to_string()), req).await
}
/// Structural PDF Diff [Compare two PDFs structurally at the page and line level] [Input: .pdf | Output: .json]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/diff",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "Structural PDF Diff completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_diff(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_diff".to_string()), req).await
}
/// PDF/UA Accessibility Linter [Audit a PDF against PDF/UA-1 (ISO 14289-1) accessibility requirements] [Input: .pdf | Output: .json]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/ua-lint",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "PDF/UA Accessibility Linter completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_ua_lint(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_ua_lint".to_string()), req).await
}
/// PDF Steganographic Fingerprint [Embed or extract an invisible HMAC-SHA256 recipient fingerprint in a PDF] [Input: .pdf | Output: .pdf]
#[utoipa::path(
    post,
    path = "/api/v1/pdf/fingerprint",
    tag = "PDF Operations",
    responses(
        (status = 200, description = "PDF Steganographic Fingerprint completed", body = ApiResponse),
        (status = 400, description = "Invalid request arguments"),
        (status = 500, description = "Execution error")
    )
)]
pub async fn pdf_fingerprint(req: axum::extract::Request) -> impl IntoResponse {
    handle_tool(Path("pdf_fingerprint".to_string()), req).await
}
