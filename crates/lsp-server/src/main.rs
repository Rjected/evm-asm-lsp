//! EVM Assembly Language Server
//!
//! A Language Server Protocol implementation for EVM Assembly (geas syntax).

use lsp::EvmAsmLanguageServer;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() {
    // Initialize logging from RUST_LOG env var or default to INFO
    let level = std::env::var("RUST_LOG")
        .ok()
        .and_then(|s| s.parse::<Level>().ok())
        .unwrap_or(Level::INFO);

    let subscriber = FmtSubscriber::builder()
        .with_max_level(level)
        .with_writer(std::io::stderr) // Write logs to stderr
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("Failed to set default subscriber");

    // Run the language server
    EvmAsmLanguageServer::run().await;
}
