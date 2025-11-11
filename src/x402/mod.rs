/**
 * X402 Payment Standard Implementation
 * Universal payment protocol for multi-chain interoperability
 */

use crate::types::{ChainId, X402Payment, ZKVergeError};
use uuid::Uuid;

pub struct X402Standard {
    version: String,
}

impl X402Standard {
    pub fn new() -> Self {
        Self {
            version: "1.0.0".to_string(),
        }
    }

    /// Creates an X402-compliant payment object
    pub fn create_payment(
        &self,
        from: &str,
        to: &str,
        amount: &str,
        token: &str,
        chain_id: ChainId,
        metadata: Option<serde_json::Value>,
    ) -> X402Payment {
        let payment_id = self.generate_payment_id();

        X402Payment {
            version: self.version.clone(),
            payment_id,
            from: from.to_string(),
            to: to.to_string(),
            amount: amount.to_string(),
            token: token.to_string(),
            chain_id,
            metadata,
        }
    }

    /// Validates an X402 payment object
    pub fn validate_payment(&self, payment: &X402Payment) -> bool {
        if payment.version.is_empty() || payment.payment_id.is_empty() {
            return false;
        }

        if payment.from.is_empty() || payment.to.is_empty() {
            return false;
        }

        if payment.amount.is_empty() || payment.amount.parse::<f64>().is_err() {
            return false;
        }

        if payment.token.is_empty() {
            return false;
        }

        // Validate chain ID is one of the known values
        matches!(
            payment.chain_id,
            ChainId::Ethereum
                | ChainId::Arbitrum
                | ChainId::Polygon
                | ChainId::Base
                | ChainId::Bsc
                | ChainId::Solana
        )
    }

    /// Serializes X402 payment to JSON string
    pub fn serialize(&self, payment: &X402Payment) -> Result<String, ZKVergeError> {
        serde_json::to_string(payment).map_err(Into::into)
    }

    /// Deserializes JSON string to X402 payment
    pub fn deserialize(&self, data: &str) -> Result<X402Payment, ZKVergeError> {
        serde_json::from_str(data).map_err(Into::into)
    }

    /// Generates a unique payment ID
    fn generate_payment_id(&self) -> String {
        let timestamp = chrono::Utc::now().timestamp_millis();
        let uuid = Uuid::new_v4();
        format!("x402_{}_{}", timestamp, uuid.simple())
    }
}

impl Default for X402Standard {
    fn default() -> Self {
        Self::new()
    }
}

