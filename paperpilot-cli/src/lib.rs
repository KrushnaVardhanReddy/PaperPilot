pub mod cli;
pub mod commands;
pub mod summary;

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "paperpilot watch")]
pub struct WatchCli {
    /// Directory to monitor for incoming PDF files
    #[arg(short = 'd', long)]
    pub directory: PathBuf,

    /// Path to .ppflow TOML or JSON recipe to execute per file
    #[arg(short = 'r', long)]
    pub recipe: Option<PathBuf>,

    /// Output directory for successfully processed PDFs
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,

    /// Optional output basename template using input, UTC date, hash and index tokens
    #[arg(long)]
    pub name_template: Option<String>,

    /// Directory to move successfully processed originals (optional)
    #[arg(long)]
    pub move_original: Option<PathBuf>,

    /// Directory for failure receipts; failed sources stay in place (default: <dir>/.error)
    #[arg(long)]
    pub error_dir: Option<PathBuf>,

    /// Milliseconds of filesystem inactivity before a file is considered ready
    #[arg(long, default_value_t = 500)]
    pub settle_delay_ms: u64,

    /// Optional webhook URL to POST the completion result and receipt path
    #[arg(long)]
    pub webhook: Option<String>,

    /// Process existing files and exit (useful for one-shot batch and testing)
    #[arg(long)]
    pub once: bool,
}

use cli::Cli;
use log::{error, info};
use reqwest::blocking::Client;
use serde::Serialize;
use std::process;

#[derive(Serialize)]
struct CommandResult {
    success: bool,
    operation: String,
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    batch: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    workflow: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<Vec<String>>,
}

pub fn run() {
    #[cfg(windows)]
    {
        // Windows default thread stack is only 1MB which overflows on large Clap parser hierarchies.
        // We spawn a worker thread with an 8MB stack (standard Linux/macOS stack size).
        let handler = std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(run_impl)
            .expect("Failed to spawn CLI thread with 8MB stack");
        let _ = handler.join();
    }
    #[cfg(not(windows))]
    {
        run_impl();
    }
}

pub fn init_logging(cli_format: Option<&str>, cli_level: Option<&str>) {
    let no_log_env = std::env::var("NO_LOG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let is_zero_trace =
        no_log_env || cli_level == Some("off") || std::env::var("RUST_LOG").as_deref() == Ok("off");

    let log_level = if is_zero_trace {
        "off".to_string()
    } else {
        cli_level
            .map(|s| s.to_string())
            .or_else(|| std::env::var("RUST_LOG").ok())
            .unwrap_or_else(|| "info".to_string())
    };

    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(&log_level));

    if is_zero_trace {
        let _ = tracing_subscriber::fmt()
            .with_writer(std::io::sink)
            .with_env_filter(env_filter)
            .try_init();
        return;
    }

    let log_format = cli_format
        .map(|s| s.to_string())
        .or_else(|| std::env::var("LOG_FORMAT").ok())
        .unwrap_or_else(|| "text".to_string())
        .to_lowercase();

    match log_format.as_str() {
        "json" => {
            let _ = tracing_subscriber::fmt()
                .json()
                .with_writer(std::io::stderr)
                .with_env_filter(env_filter)
                .try_init();
        }
        "compact" => {
            let _ = tracing_subscriber::fmt()
                .compact()
                .with_writer(std::io::stderr)
                .with_env_filter(env_filter)
                .try_init();
        }
        "pretty" => {
            let _ = tracing_subscriber::fmt()
                .pretty()
                .with_writer(std::io::stderr)
                .with_env_filter(env_filter)
                .try_init();
        }
        _ => {
            let _ = tracing_subscriber::fmt()
                .with_writer(std::io::stderr)
                .with_env_filter(env_filter)
                .try_init();
        }
    }
}

fn run_impl() {
    let mut args: Vec<String> = std::env::args().collect();
    let is_log_level_off = args
        .iter()
        .position(|a| a == "--log-level")
        .and_then(|idx| args.get(idx + 1))
        .map_or(false, |l| l == "off");

    let is_watch = args.len() > 1 && args[1] == "watch" || args.len() > 3 && args[3] == "watch";
    if is_watch {
        init_logging(None, if is_log_level_off { Some("off") } else { None });
        args.retain(|a| a != "watch" && a != "--log-level" && a != "off");
        let mut new_args = vec![args[0].clone()];
        new_args.extend_from_slice(&args[1..]);
        let watch_cli = WatchCli::parse_from(new_args);

        let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
        if let Err(e) = rt.block_on(paperpilot_pdf::operations::watch::handle_watch_with_naming(
            watch_cli.directory,
            watch_cli.output,
            watch_cli.recipe,
            watch_cli.webhook,
            watch_cli.settle_delay_ms,
            watch_cli.move_original,
            watch_cli.error_dir,
            watch_cli.once,
            None,
            watch_cli.name_template,
        )) {
            let no_log_env = std::env::var("NO_LOG")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false);
            let is_zero_trace =
                no_log_env || is_log_level_off || std::env::var("RUST_LOG").as_deref() == Ok("off");
            if !is_zero_trace {
                tracing::error!(error = %e, "Watch loop failed");
            }
            std::process::exit(1);
        }
        std::process::exit(0);
    }

    let is_ui = args.len() > 1 && (args[1] == "ui" || args[1] == "gui");
    if is_ui {
        let exe_path = std::env::current_exe().unwrap_or_default();
        let exe_dir = exe_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        let candidates = [
            exe_dir.join("PaperPilot"),
            exe_dir.join("PaperPilot.AppImage"),
            exe_dir.join("PaperPilot.exe"),
            exe_dir.join("desktop"),
            exe_dir.join("desktop.exe"),
        ];
        for candidate in &candidates {
            if candidate.exists() {
                println!("Launching PaperPilot Desktop GUI: {:?}", candidate);
                let mut cmd = std::process::Command::new(candidate);
                match cmd.spawn() {
                    Ok(_) => std::process::exit(0),
                    Err(e) => {
                        eprintln!("Failed to launch {:?}: {}", candidate, e);
                        std::process::exit(1);
                    }
                }
            }
        }
        eprintln!(
            "PaperPilot Desktop GUI executable not found in {:?}",
            exe_dir
        );
        eprintln!(
            "To launch desktop UI in development mode, run: 'cd apps/desktop && pnpm tauri dev'"
        );
        std::process::exit(1);
    }

    let cli = Cli::parse();
    commands::set_force_mmap(cli.mmap);
    init_logging(cli.log_format.as_deref(), cli.log_level.as_deref());

    let _ = env_logger::try_init();

    let mut workflow = None;
    let (result, batch) = match &cli.command {
        cli::Commands::Workflow { .. } | cli::Commands::Run { .. } => {
            let (result, report) = commands::workflow::execute(&cli.command, cli.json);
            workflow = report;
            (result, None)
        }
        #[cfg(feature = "pdf")]
        cli::Commands::FillBatch(args) => match commands::fill_batch::run(args) {
            Ok(receipt) => (
                receipt.outcome(),
                Some(serde_json::to_value(receipt).unwrap()),
            ),
            Err(error) => (Err(error), None),
        },
        _ => (commands::execute_command(&cli.command), None),
    };

    let op_name = cli.command.operation_name();

    tracing::debug!(subcommand = %op_name, "Dispatching CLI subcommand");

    let (tool_summary, tool_details) = if result.is_ok() && (cli.summary || cli.detail) {
        let (s, d) = summary::build_tool_summary_and_details(
            &cli.command,
            &op_name,
            batch.is_some(),
            workflow.is_some(),
        );
        (Some(s), Some(d))
    } else {
        (None, None)
    };

    let build_summary = |_success: bool, err: Option<&str>| -> Option<String> {
        if !cli.summary {
            return None;
        }
        Some(match err {
            Some(e) => format!("{} failed: {}", op_name, e),
            None => tool_summary
                .clone()
                .unwrap_or_else(|| format!("{} succeeded", op_name)),
        })
    };

    let build_details = |success: bool, err: Option<&str>| -> Option<Vec<String>> {
        if !cli.detail {
            return None;
        }
        if success {
            if let Some(d) = &tool_details {
                return Some(d.clone());
            }
        }
        let mut items = vec![
            format!("operation={}", op_name),
            format!("success={}", success),
        ];
        if let Some(e) = err {
            items.push(format!("error={}", e));
        }
        if batch.is_some() {
            items.push("mode=batch".to_string());
        }
        if workflow.is_some() {
            items.push("mode=workflow".to_string());
        }
        Some(items)
    };

    let payload = match result {
        Ok(_) => CommandResult {
            success: true,
            operation: op_name.clone(),
            error: None,
            batch: batch.clone(),
            workflow: workflow.clone(),
            summary: build_summary(true, None),
            details: build_details(true, None),
        },
        Err(e) => {
            let err_msg = e.to_string();
            tracing::error!(subcommand = %op_name, error = %err_msg, "CLI execution failed");
            CommandResult {
                success: false,
                operation: op_name.clone(),
                error: Some(err_msg.clone()),
                batch: batch.clone(),
                workflow: workflow.clone(),
                summary: build_summary(false, Some(&err_msg)),
                details: build_details(false, Some(&err_msg)),
            }
        }
    };

    if cli.json {
        let json_output = serde_json::to_string(&payload).unwrap();
        println!("{}", json_output);
    } else {
        if let Some(batch) = &payload.batch {
            eprintln!(
                "Batch: {} succeeded, {} failed. Receipt: {}",
                batch["succeeded"],
                batch["failed"],
                batch["receipt_path"].as_str().unwrap_or("")
            );
        }
        if let Some(summary) = &payload.summary {
            println!("Summary: {}", summary);
        }
        if let Some(details) = &payload.details {
            for item in details {
                println!("Detail: {}", item);
            }
        }
        match &payload.error {
            Some(err) => error!("Operation failed: {}", err),
            None => info!("Operation completed successfully."),
        }
    }

    if let Some(webhook_url) = cli.webhook {
        let should_fire = if cli.webhook_on_success && cli.webhook_on_failure {
            true // If both are set, logic usually dictates firing on both, or it's contradictory. Let's fire always if no filters, or if both are on.
        } else if cli.webhook_on_success {
            payload.success
        } else if cli.webhook_on_failure {
            !payload.success
        } else {
            true // No filters specified, fire always
        };

        if should_fire {
            let is_loopback = webhook_url.contains("://127.0.0.1")
                || webhook_url.contains("://localhost")
                || webhook_url.contains("://[::1]");
            let client = if is_loopback {
                Client::builder()
                    .no_proxy()
                    .build()
                    .unwrap_or_else(|_| Client::new())
            } else {
                Client::new()
            };
            let mut request = client.post(&webhook_url).json(&payload);

            if let Some(secret) = cli.webhook_secret {
                use hmac::{Hmac, Mac};
                use sha2::Sha256;
                type HmacSha256 = Hmac<Sha256>;

                let payload_bytes = serde_json::to_vec(&payload).unwrap();
                let mut mac = <HmacSha256 as hmac::KeyInit>::new_from_slice(secret.as_bytes())
                    .expect("HMAC can take key of any size");
                mac.update(&payload_bytes);
                let result = mac.finalize();
                let signature = hex::encode(result.into_bytes());
                request = request.header("x-paperpilot-signature", signature);
            }

            match request.send() {
                Ok(res) if res.status().is_success() => {
                    info!("Successfully posted to webhook: {}", webhook_url);
                }
                Ok(res) => {
                    error!(
                        "Webhook returned error status: {} - {}",
                        res.status(),
                        webhook_url
                    );
                }
                Err(e) => {
                    error!("Failed to post to webhook: {} - {}", e, webhook_url);
                }
            }
        }
    }

    if !payload.success {
        process::exit(1);
    }
}
