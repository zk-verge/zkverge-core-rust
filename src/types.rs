/**
 * Core types and interfaces for ZKVerge
 */

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChainId {
    #[serde(rename = "1")]
    Ethereum = 1,
    #[serde(rename = "42161")]
    Arbitrum = 42161,
    #[serde(rename = "137")]
    Polygon = 137,
    #[serde(rename = "8453")]
    Base = 8453,
    #[serde(rename = "56")]
    Bsc = 56,
    #[serde(rename = "999")]
    Solana = 999, // Primary chain for ZKVG token
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaymentStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "routing")]
    Routing,
    #[serde(rename = "settled")]
    Settled,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatchStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "proving")]
    Proving,
    #[serde(rename = "verified")]
    Verified,
    #[serde(rename = "settled")]
    Settled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainConfig {
    pub chain_id: ChainId,
    pub name: String,
    pub rpc_url: String,
    pub is_evm: bool,
    pub native_currency: NativeCurrency,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeCurrency {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRoute {
    pub chain_id: ChainId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intermediate_address: Option<String>,
    pub encrypted_payload: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zk_proof: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StealthPayment {
    pub id: String,
    pub sender: String,
    pub recipient: String,
    pub amount: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_address: Option<String>,
    pub routes: Vec<PaymentRoute>,
    pub timestamp: u64,
    pub status: PaymentStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZKReceipt {
    pub receipt_id: String,
    pub payment_id: String,
    pub proof: String,
    pub public_inputs: Vec<String>,
    pub timestamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<ReceiptMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_flags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zk_id_binding: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VergeVaultEntry {
    pub id: String,
    pub encrypted_hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipfs_cid: Option<String>,
    pub timestamp: u64,
    pub payment_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_keys: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchSettlement {
    pub batch_id: String,
    pub transactions: Vec<StealthPayment>,
    pub zk_proof: String,
    pub public_inputs: Vec<String>,
    pub timestamp: u64,
    pub status: BatchStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct X402Payment {
    pub version: String,
    pub payment_id: String,
    pub from: String,
    pub to: String,
    pub amount: String,
    pub token: String,
    pub chain_id: ChainId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_hops: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefer_low_fees: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_privacy: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_chains: Option<Vec<ChainId>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZKProof {
    pub proof: String,
    pub public_signals: Vec<String>,
    pub circuit_id: String,
}

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ZKVergeError {
    #[error("Invalid chain ID: {0:?}")]
    InvalidChainId(ChainId),

    #[error("Payment routing failed: {0}")]
    RoutingError(String),

    #[error("Receipt generation failed: {0}")]
    ReceiptError(String),

    #[error("Vault operation failed: {0}")]
    VaultError(String),

    #[error("Batch processing failed: {0}")]
    BatchError(String),

    #[error("X402 validation failed: {0}")]
    X402ValidationError(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Encryption error: {0}")]
    EncryptionError(String),

    #[error("Network error: {0}")]
    NetworkError(String),
}

