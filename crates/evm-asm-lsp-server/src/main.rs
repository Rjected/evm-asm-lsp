//! EVM Assembly Language Server
//! 
//! A Language Server Protocol implementation for EVM Assembly (geas syntax).

use evm_asm_lsp::EvmAsmLanguageServer;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() {
    // Initialize logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_writer(std::io::stderr) // Write logs to stderr
        .finish();

    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set default subscriber");

    // Run the language server
    EvmAsmLanguageServer::run().await;
}
