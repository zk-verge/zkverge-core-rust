/**
 * Basic Usage Example for ZKVerge Core SDK
 * 
 * This example demonstrates how to use the main components of ZKVerge
 * to route a stealth payment, generate receipts, and manage vault entries.
 */

use zkverge_core::*;

#[tokio::main]
async fn main() -> Result<(), ZKVergeError> {
    // Initialize ZKVerge with configuration
    let zkverge = ZKVerge::create(Some(ZKVergeConfig {
        chains: None, // Use defaults
        vault_config: Some(VaultConfig {
            ipfs_gateway: Some("https://ipfs.io/ipfs/".to_string()),
            encryption_key: None,
        }),
        batch_config: Some(BatchConfig {
            max_batch_size: Some(100),
            batch_timeout: Some(60000), // 1 minute
        }),
    }))?;

    // Example: Route a stealth payment
    let mut payment = zkverge
        .router
        .route_payment(
            "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb", // Sender address
            "0x8ba1f109551bD432803012645Hac136c22C177", // Recipient address
            "1000000000000000000",                       // 1 ETH in wei
            ChainId::Solana,                             // Source chain (ZKVG is Solana token)
            ChainId::Arbitrum,                           // Destination chain
            Some(RoutingOptions {
                max_hops: Some(3),
                prefer_low_fees: Some(true),
                require_privacy: Some(true),
                allowed_chains: None,
            }),
        )
        .await?;

    // Execute the payment
    zkverge.router.execute_payment(&mut payment).await?;

    // Generate a ZK receipt for compliance
    let receipt = zkverge
        .receipt_engine
        .generate_compliance_receipt(
            &payment,
            "zkid_12345", // zkID
            vec!["FATF".to_string(), "MiCA".to_string(), "AML".to_string()], // Regulatory flags
        )
        .await?;

    // Verify the receipt
    let is_valid = zkverge.receipt_engine.verify_receipt(&receipt).await?;
    println!("Receipt is valid: {}", is_valid);

    // Store receipt in VergeVault
    let vault_entry = zkverge.vault.store_receipt(&receipt).await?;
    println!("Stored receipt in vault: {}", vault_entry.id);

    // Store payment metadata
    let metadata = serde_json::json!({
        "invoiceId": "INV-12345",
        "description": "Payment for services",
        "merchant": "Example Merchant",
    });
    let metadata_entry = zkverge
        .vault
        .store_payment_metadata(&payment, metadata)
        .await?;
    println!("Stored payment metadata in vault: {}", metadata_entry.id);

    // Add payment to batch for settlement
    zkverge.sync_layer.add_to_batch(payment).await?;

    // Get batch metrics
    let metrics = zkverge.sync_layer.get_throughput_metrics();
    println!("Batch metrics: {:?}", metrics);

    // Process batch manually (or wait for auto-processing)
    if metrics.total_transactions >= 10 {
        let batch = zkverge.sync_layer.process_batch().await?;
        println!("Processed batch: {}", batch.batch_id);
    }

    Ok(())
}

