//! Data section handling for raw bytecode

use crate::error::AssemblerResult;

/// Represents raw data to be inserted into the bytecode
#[derive(Debug, Clone)]
pub struct DataSection {
    pub data: Vec<u8>,
}

/// Encode raw data directly into bytecode
pub fn encode_data(data: &[u8]) -> AssemblerResult<Vec<u8>> {
    Ok(data.to_vec())
}
