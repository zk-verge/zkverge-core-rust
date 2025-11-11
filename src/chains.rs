/**
 * Chain configurations for supported blockchains
 */

use crate::types::{ChainConfig, ChainId, NativeCurrency};

/// Get all chain configurations
pub fn get_chain_configs() -> Vec<ChainConfig> {
    vec![
        ChainConfig {
            chain_id: ChainId::Ethereum,
            name: "Ethereum".to_string(),
            rpc_url: "https://eth.llamarpc.com".to_string(),
            is_evm: true,
            native_currency: NativeCurrency {
                name: "Ether".to_string(),
                symbol: "ETH".to_string(),
                decimals: 18,
            },
        },
        ChainConfig {
            chain_id: ChainId::Arbitrum,
            name: "Arbitrum One".to_string(),
            rpc_url: "https://arb1.arbitrum.io/rpc".to_string(),
            is_evm: true,
            native_currency: NativeCurrency {
                name: "Ether".to_string(),
                symbol: "ETH".to_string(),
                decimals: 18,
            },
        },
        ChainConfig {
            chain_id: ChainId::Polygon,
            name: "Polygon".to_string(),
            rpc_url: "https://polygon-rpc.com".to_string(),
            is_evm: true,
            native_currency: NativeCurrency {
                name: "MATIC".to_string(),
                symbol: "MATIC".to_string(),
                decimals: 18,
            },
        },
        ChainConfig {
            chain_id: ChainId::Base,
            name: "Base".to_string(),
            rpc_url: "https://mainnet.base.org".to_string(),
            is_evm: true,
            native_currency: NativeCurrency {
                name: "Ether".to_string(),
                symbol: "ETH".to_string(),
                decimals: 18,
            },
        },
        ChainConfig {
            chain_id: ChainId::Bsc,
            name: "BNB Smart Chain".to_string(),
            rpc_url: "https://bsc-dataseed.binance.org".to_string(),
            is_evm: true,
            native_currency: NativeCurrency {
                name: "BNB".to_string(),
                symbol: "BNB".to_string(),
                decimals: 18,
            },
        },
        ChainConfig {
            chain_id: ChainId::Solana,
            name: "Solana".to_string(),
            rpc_url: "https://api.mainnet-beta.solana.com".to_string(),
            is_evm: false,
            native_currency: NativeCurrency {
                name: "SOL".to_string(),
                symbol: "SOL".to_string(),
                decimals: 9,
            },
        },
    ]
}

/// Lazy static reference to chain configs for CHAIN_CONFIGS constant
pub static CHAIN_CONFIGS: once_cell::sync::Lazy<Vec<ChainConfig>> =
    once_cell::sync::Lazy::new(get_chain_configs);

/// Get chain configuration by chain ID
pub fn get_chain_config(chain_id: ChainId) -> Option<ChainConfig> {
    CHAIN_CONFIGS.iter().find(|c| c.chain_id == chain_id).cloned()
}

/// Get chain configuration by name
pub fn get_chain_config_by_name(name: &str) -> Option<ChainConfig> {
    CHAIN_CONFIGS
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(name))
        .cloned()
}

