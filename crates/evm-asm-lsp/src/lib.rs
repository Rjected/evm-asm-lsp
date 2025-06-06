//! Language Server Protocol implementation for EVM Assembly

pub mod capabilities;
pub mod document;
pub mod server;

pub use server::EvmAsmLanguageServer;
