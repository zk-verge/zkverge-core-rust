/**
 * ZKVerge Core SDK
 * Main entry point for ZK-Powered Payment Privacy Hub
 */

pub mod chains;
pub mod receipt;
pub mod router;
pub mod sync;
pub mod types;
pub mod vault;
pub mod x402;

// Re-export main components
pub use chains::{get_chain_configs, get_chain_config, get_chain_config_by_name, CHAIN_CONFIGS};
pub use receipt::ZKReceiptEngine;
pub use router::ZKPaymentRouter;
pub use sync::{BatchConfig, VergeSyncLayer, ThroughputMetrics};
pub use types::*;
pub use vault::{VaultConfig, VergeVault};
pub use x402::X402Standard;

/// Main ZKVerge SDK configuration
#[derive(Debug, Clone)]
pub struct ZKVergeConfig {
    pub chains: Option<Vec<ChainConfig>>,
    pub vault_config: Option<VaultConfig>,
    pub batch_config: Option<BatchConfig>,
}

/// Main ZKVerge SDK class
/// Provides unified interface to all ZKVerge components
pub struct ZKVerge {
    pub router: ZKPaymentRouter,
    pub receipt_engine: ZKReceiptEngine,
    pub vault: VergeVault,
    pub sync_layer: VergeSyncLayer,
}

impl ZKVerge {
    /// Initialize ZKVerge with configuration
    pub fn new(config: Option<ZKVergeConfig>) -> Result<Self, ZKVergeError> {
        let chains = config
            .as_ref()
            .and_then(|c| c.chains.as_ref())
            .cloned()
            .unwrap_or_else(|| chains::get_chain_configs());

        let router = ZKPaymentRouter::new(chains);
        let receipt_engine = ZKReceiptEngine::new();
        let vault = VergeVault::new(config.as_ref().and_then(|c| c.vault_config.clone()));
        let sync_layer = VergeSyncLayer::new(config.as_ref().and_then(|c| c.batch_config.clone()));

        Ok(Self {
            router,
            receipt_engine,
            vault,
            sync_layer,
        })
    }

    /// Initialize ZKVerge with default configurations
    pub fn create(config: Option<ZKVergeConfig>) -> Result<Self, ZKVergeError> {
        Self::new(config)
    }
}

