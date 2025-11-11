# ZKVerge Core Rust SDK

ZK-Powered Payment Privacy Hub - Core Rust SDK for stealth, non-traceable multi-chain payments using Zero-Knowledge cryptography and the X402 payment standard.

## Features

- **ZKPayment Router** - Stealth multi-chain transaction routing
- **ZKReceipt Engine** - Zero-knowledge compliance receipts
- **VergeVault** - Secure metadata and proof management
- **VergeSync Layer** - zkRollup-based batch settlement
- **X402 Standard** - Universal payment protocol

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
zkverge-core = { path = "../zkverge-core-rust" }
tokio = { version = "1.35", features = ["full"] }
```

Or from crates.io (when published):

```toml
[dependencies]
zkverge-core = "1.0.0"
tokio = { version = "1.35", features = ["full"] }
```

## Quick Start

```rust
use zkverge_core::*;

#[tokio::main]
async fn main() -> Result<(), ZKVergeError> {
    // Initialize ZKVerge
    let zkverge = ZKVerge::create(Some(ZKVergeConfig {
        chains: None, // Use defaults
        vault_config: Some(VaultConfig {
            ipfs_gateway: Some("https://ipfs.io/ipfs/".to_string()),
            encryption_key: None,
        }),
        batch_config: Some(BatchConfig {
            max_batch_size: Some(100),
            batch_timeout: Some(60000),
        }),
    }))?;

    // Route a stealth payment
    let mut payment = zkverge.router.route_payment(
        "0xSenderAddress",
        "0xRecipientAddress",
        "1000000000",
        ChainId::Solana,
        ChainId::Arbitrum,
        Some(RoutingOptions {
            max_hops: Some(3),
            prefer_low_fees: Some(true),
            require_privacy: Some(true),
            allowed_chains: None,
        }),
    ).await?;

    // Execute the payment
    zkverge.router.execute_payment(&mut payment).await?;

    // Generate a ZK receipt for compliance
    let receipt = zkverge.receipt_engine.generate_compliance_receipt(
        &payment,
        "zkid_12345",
        vec!["FATF".to_string(), "MiCA".to_string(), "AML".to_string()],
    ).await?;

    // Store receipt in VergeVault
    zkverge.vault.store_receipt(&receipt).await?;

    // Add to batch for settlement
    zkverge.sync_layer.add_to_batch(payment).await?;

    Ok(())
}
```

## Examples

Run the basic usage example:

```bash
cargo run --example basic_usage
```

## API Documentation

### ZKVerge

Main SDK class that provides unified interface to all ZKVerge components.

```rust
pub struct ZKVerge {
    pub router: ZKPaymentRouter,
    pub receipt_engine: ZKReceiptEngine,
    pub vault: VergeVault,
    pub sync_layer: VergeSyncLayer,
}
```

### ZKPaymentRouter

Routes payments across multiple chains with stealth capabilities.

```rust
// Route a payment
let payment = router.route_payment(
    from: &str,
    to: &str,
    amount: &str,
    source_chain: ChainId,
    destination_chain: ChainId,
    options: Option<RoutingOptions>,
).await?;

// Execute the payment
router.execute_payment(&mut payment).await?;
```

### ZKReceiptEngine

Generates zero-knowledge receipts for transaction verification.

```rust
// Generate compliance receipt
let receipt = receipt_engine.generate_compliance_receipt(
    &payment,
    "zkid_12345",
    vec!["FATF".to_string(), "AML".to_string()],
).await?;

// Verify receipt
let is_valid = receipt_engine.verify_receipt(&receipt).await?;
```

### VergeVault

Secure metadata and proof management.

```rust
// Store receipt
let entry = vault.store_receipt(&receipt).await?;

// Store payment metadata
let entry = vault.store_payment_metadata(&payment, metadata).await?;

// Retrieve entry
let entry = vault.get_entry(&entry_id);
```

### VergeSyncLayer

zkRollup-based batch settlement.

```rust
// Add payment to batch
sync_layer.add_to_batch(payment).await?;

// Process batch
let batch = sync_layer.process_batch().await?;

// Get metrics
let metrics = sync_layer.get_throughput_metrics();
```

## Supported Chains

- Ethereum (Chain ID: 1)
- Arbitrum (Chain ID: 42161)
- Polygon (Chain ID: 137)
- Base (Chain ID: 8453)
- BNB Smart Chain (Chain ID: 56)
- Solana (Chain ID: 999) - Primary chain for ZKVG token

## Error Handling

All operations return `Result<T, ZKVergeError>`. The error type provides detailed information about what went wrong:

```rust
match result {
    Ok(value) => println!("Success: {:?}", value),
    Err(ZKVergeError::RoutingError(msg)) => println!("Routing failed: {}", msg),
    Err(ZKVergeError::VaultError(msg)) => println!("Vault operation failed: {}", msg),
    // ... other error variants
}
```

## Development

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Documentation

Generate and open documentation:

```bash
cargo doc --open
```

### Linting

```bash
cargo clippy
```

### Formatting

```bash
cargo fmt
```

## Architecture

The SDK is organized into the following modules:

- `types` - Core types and enums
- `chains` - Chain configurations
- `router` - Payment routing logic
- `receipt` - ZK receipt generation and verification
- `vault` - Secure storage for metadata and proofs
- `sync` - Batch settlement layer
- `x402` - X402 payment standard implementation

## Security Considerations

- This is a reference implementation. Production use requires:
  - Proper ZK proof generation and verification
  - Secure encryption for vault entries
  - Blockchain RPC integration for actual transaction execution
  - IPFS integration for decentralized storage

## License

MIT License - see LICENSE file for details

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Links

- [TypeScript Reference Implementation](https://github.com/zk-verge/zk-verge-core)
- [Documentation](https://docs.zkverge.com)

