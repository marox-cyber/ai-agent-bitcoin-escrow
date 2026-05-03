//! Example showing oracle-based escrow conditions.
//!
//! Run with: cargo run --example oracle_integration

use ai_agent_bitcoin_escrow::{
    audit::AuditLogger,
    conditions::{ConditionBuilder, ConditionEvaluator, MockOracle, StandardEvaluator},
    escrow::{EscrowBuilder, EscrowManager},
    multisig::create_participant,
    oracle::{HTTPOracleConfig, OracleRegistry},
    types::{EscrowConfig, EscrowRole, OracleId},
};
use bitcoin::Network;
use std::collections::HashMap;

#[tokio::main]
async fn main() {
    println!("=== Oracle-Based Escrow Conditions ===\n");

    // Create participants
    let buyer = create_participant(EscrowRole::Buyer, "alice".to_string(), Network::Testnet)
        .expect("Failed to create buyer").0;
    let seller = create_participant(EscrowRole::Seller, "bob".to_string(), Network::Testnet)
        .expect("Failed to create seller").0;
    let arbiter = create_participant(EscrowRole::Arbiter, "escrow-service".to_string(), Network::Testnet)
        .expect("Failed to create arbiter").0;

    // Scenario: Release funds when Bitcoin price reaches $50,000
    println!("Scenario: Price-triggered escrow release");
    println!("  Condition: BTC/USD >= $50,000");
    println!();

    // Create a mock oracle for demonstration
    // In production, this would be a real HTTP oracle like CoinGecko
    let mut oracle_responses = HashMap::new();
    oracle_responses.insert("btc_usd".to_string(), "52000".to_string()); // Price is $52,000

    let mock_oracle = MockOracle::new(oracle_responses);

    // Create oracle-based condition
    let oracle_id = "price_oracle";
    let condition = ConditionBuilder::new()
        .oracle(oracle_id, "btc_usd", "52000")  // Expecting price of $52,000
        .build_single()
        .expect("Failed to build condition");

    // Build escrow
    let mut contract = EscrowBuilder::new()
        .network(Network::Testnet)
        .threshold(2)
        .participant(buyer)
        .participant(seller)
        .participant(arbiter)
        .description("Price-triggered payment")
        .condition(condition)
        .build()
        .expect("Failed to build contract");

    contract.initialize_multisig().expect("Failed to initialize multisig");
    
    println!("Contract: {}", contract.id);
    println!("Address: {}", contract.escrow_address().unwrap());
    println!();

    // Create evaluator with oracle
    let evaluator = StandardEvaluator::new()
        .with_oracle(oracle_id, Box::new(mock_oracle));

    println!("Checking oracle condition...");
    
    // Evaluate
    let result = evaluator.evaluate(&contract.conditions[0])
        .await
        .expect("Evaluation failed");

    println!("Oracle Response:");
    println!("  Satisfied: {}", result.satisfied);
    println!("  Reason: {}", result.reason);
    println!("  Data: {:?}", result.data);
    println!();

    if result.satisfied {
        println!("✓ Oracle condition satisfied! Price target reached.");
    } else {
        println!("✗ Price target not yet reached.");
    }

    // Show HTTP oracle configuration (for real-world usage)
    println!("\n=== Real-World Oracle Configuration ===");
    println!("For production, use an HTTP oracle:");
    
    let http_config = HTTPOracleConfig {
        id: OracleId::new("coingecko_btc"),
        base_url: "https://api.coingecko.com".to_string(),
        api_key: None,
        endpoint_template: "/api/v3/simple/price?ids=bitcoin&vs_currencies=usd".to_string(),
        value_path: "$.bitcoin.usd".to_string(),
        timeout_seconds: 10,
    };
    
    println!("  Base URL: {}", http_config.base_url);
    println!("  Endpoint: {}", http_config.endpoint_template);
    println!("  Value Path: {}", http_config.value_path);
    println!();

    // Example with multiple oracle conditions
    println!("=== Compound Oracle Conditions ===");
    let compound_condition = ConditionBuilder::new()
        .oracle("coingecko", "btc_price", "50000")
        .oracle("binance", "btc_price", "50000")
        .build_all();  // Both oracles must agree

    println!("Compound condition: Require multiple oracle confirmations");
    println!("  - CoinGecko must report BTC >= $50,000");
    println!("  - Binance must report BTC >= $50,000");
    println!("  - Both must agree (AND condition)");
    println!();

    println!("=== Common Oracle Use Cases ===");
    println!("1. Price feeds: BTC/USD, ETH/USD");
    println!("2. Weather data: Temperature, rainfall");
    println!("3. Sports results: Game outcomes");
    println!("4. Flight data: Delays, cancellations");
    println!("5. API responses: Any HTTP-accessible data");
}
