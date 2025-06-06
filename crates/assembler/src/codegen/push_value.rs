//! Support for encoding large push values (up to 32 bytes)

use alloy_primitives::U256;

use crate::error::{AssemblerError, AssemblerResult};

/// A value that can be pushed, supporting up to 32 bytes (256 bits)
#[derive(Debug, Clone, PartialEq)]
pub struct PushValue(U256);

impl PushValue {
    /// Parse a number string (decimal or hex) into a PushValue
    pub fn from_str(s: &str) -> AssemblerResult<Self> {
        // U256::from_str handles both decimal and hex (with 0x prefix) automatically
        let value = s
            .parse::<U256>()
            .map_err(|_| AssemblerError::ExpressionEvalError(format!("Invalid number: {}", s)))?;

        Ok(PushValue(value))
    }

    /// Create from u64
    pub fn from_u64(val: u64) -> Self {
        PushValue(U256::from(val))
    }

    /// Convert to big-endian bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        let bytes = self.0.to_be_bytes::<32>();
        // Find first non-zero byte
        let start = bytes.iter().position(|&b| b != 0).unwrap_or(31);
        bytes[start..].to_vec()
    }

    /// Get the minimum number of bytes needed to represent this value
    pub fn byte_size(&self) -> usize {
        if self.0.is_zero() {
            1
        } else {
            // Count leading zero bytes and subtract from 32
            let bytes = self.0.to_be_bytes::<32>();
            let leading_zeros = bytes.iter().take_while(|&&b| b == 0).count();
            32 - leading_zeros
        }
    }

    /// Encode for a specific PUSH opcode
    pub fn encode_for_push(&self, push_size: usize) -> AssemblerResult<Vec<u8>> {
        let bytes = self.to_bytes();
        let needed = if bytes.is_empty() { 1 } else { bytes.len() };

        if needed > push_size {
            return Err(AssemblerError::ExpressionEvalError(format!(
                "Value requires {} bytes but PUSH{} only supports {} bytes",
                needed, push_size, push_size
            )));
        }

        // Pad with leading zeros to match push_size
        let mut result = vec![0u8; push_size - needed];
        result.extend_from_slice(&bytes);
        Ok(result)
    }

    /// Get the optimal PUSH opcode for this value
    pub fn optimal_push_opcode(&self) -> String {
        let size = self.byte_size();
        format!("PUSH{}", size.max(1).min(32))
    }
}

impl From<Vec<u8>> for PushValue {
    fn from(bytes: Vec<u8>) -> Self {
        // Pad to 32 bytes if necessary
        let mut padded = vec![0u8; 32usize.saturating_sub(bytes.len())];
        padded.extend_from_slice(&bytes);

        let array: [u8; 32] = padded.try_into().unwrap_or([0u8; 32]);
        PushValue(U256::from_be_bytes(array))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_values() {
        let val = PushValue::from_str("255").unwrap();
        assert_eq!(val.0, U256::from(255));
        assert_eq!(val.byte_size(), 1);

        let val = PushValue::from_str("0xFF").unwrap();
        assert_eq!(val.0, U256::from(255));

        let val = PushValue::from_str("0x1234").unwrap();
        assert_eq!(val.0, U256::from(0x1234));
        assert_eq!(val.byte_size(), 2);
    }

    #[test]
    fn test_large_hex_values() {
        // 14-byte hex value
        let val = PushValue::from_str("0x4e6f7420617574686f72697a6564").unwrap();
        assert_eq!(val.byte_size(), 14);

        // 32-byte max value
        let val = PushValue::from_str(
            "0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        )
        .unwrap();
        assert_eq!(val.byte_size(), 32);
    }

    #[test]
    fn test_encode_for_push() {
        let val = PushValue::from_str("0xFF").unwrap();
        let encoded = val.encode_for_push(1).unwrap();
        assert_eq!(encoded, vec![0xFF]);

        let encoded = val.encode_for_push(2).unwrap();
        assert_eq!(encoded, vec![0x00, 0xFF]);

        // Should fail for too small push size
        let val = PushValue::from_str("0x1234").unwrap();
        assert!(val.encode_for_push(1).is_err());
    }
}
