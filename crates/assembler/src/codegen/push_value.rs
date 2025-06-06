//! Support for encoding large push values (up to 32 bytes)

use crate::error::{AssemblerError, AssemblerResult};

/// A value that can be pushed, supporting up to 32 bytes (256 bits)
#[derive(Debug, Clone, PartialEq)]
pub enum PushValue {
    /// Small value that fits in u64 (up to 8 bytes)
    Small(u64),
    /// Large value that requires more than 8 bytes
    Large(Vec<u8>),
}

impl PushValue {
    /// Parse a number string (decimal or hex) into a PushValue
    pub fn from_str(s: &str) -> AssemblerResult<Self> {
        if s.starts_with("0x") || s.starts_with("0X") {
            let hex_str = &s[2..];

            // Try to parse as u64 first for efficiency
            if let Ok(val) = u64::from_str_radix(hex_str, 16) {
                return Ok(PushValue::Small(val));
            }

            // For larger values, parse as hex bytes
            let hex_str = if hex_str.len() % 2 == 1 {
                // Pad with leading zero if odd length
                format!("0{}", hex_str)
            } else {
                hex_str.to_string()
            };

            let bytes = hex::decode(&hex_str).map_err(|_| {
                AssemblerError::ExpressionEvalError(format!("Invalid hex number: {}", s))
            })?;

            if bytes.len() > 32 {
                return Err(AssemblerError::ExpressionEvalError(format!(
                    "Value {} is too large (max 32 bytes)",
                    s
                )));
            }

            Ok(PushValue::Large(bytes))
        } else {
            // Decimal numbers
            if let Ok(val) = s.parse::<u64>() {
                Ok(PushValue::Small(val))
            } else {
                // Try parsing as u128 for larger decimal numbers
                if let Ok(val) = s.parse::<u128>() {
                    let bytes = val.to_be_bytes().to_vec();
                    // Remove leading zeros
                    let start = bytes
                        .iter()
                        .position(|&b| b != 0)
                        .unwrap_or(bytes.len() - 1);
                    Ok(PushValue::Large(bytes[start..].to_vec()))
                } else {
                    Err(AssemblerError::ExpressionEvalError(format!(
                        "Invalid number: {}",
                        s
                    )))
                }
            }
        }
    }

    /// Convert to big-endian bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            PushValue::Small(val) => {
                let bytes = val.to_be_bytes();
                // Find first non-zero byte
                let start = bytes.iter().position(|&b| b != 0).unwrap_or(7);
                bytes[start..].to_vec()
            }
            PushValue::Large(bytes) => bytes.clone(),
        }
    }

    /// Get the minimum number of bytes needed to represent this value
    pub fn byte_size(&self) -> usize {
        match self {
            PushValue::Small(0) => 1,
            PushValue::Small(val) => ((64 - val.leading_zeros()).div_ceil(8)) as usize,
            PushValue::Large(bytes) => bytes.len(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_values() {
        let val = PushValue::from_str("255").unwrap();
        assert_eq!(val, PushValue::Small(255));
        assert_eq!(val.byte_size(), 1);

        let val = PushValue::from_str("0xFF").unwrap();
        assert_eq!(val, PushValue::Small(255));

        let val = PushValue::from_str("0x1234").unwrap();
        assert_eq!(val, PushValue::Small(0x1234));
        assert_eq!(val.byte_size(), 2);
    }

    #[test]
    fn test_large_hex_values() {
        // 14-byte hex value
        let val = PushValue::from_str("0x4e6f7420617574686f72697a6564").unwrap();
        assert!(matches!(val, PushValue::Large(_)));
        assert_eq!(val.byte_size(), 14);

        // 32-byte max value
        let val = PushValue::from_str(
            "0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        )
        .unwrap();
        assert!(matches!(val, PushValue::Large(_)));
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
