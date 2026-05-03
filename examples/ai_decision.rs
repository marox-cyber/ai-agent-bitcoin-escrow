//! Example showing AI agent decision-based escrow release.
//!
//! Run with: cargo run --example ai_decision

use ai_agent_bitcoin_escrow::{
    audit::AuditLogger,
    conditions::{ConditionBuilder, MockAIDecisionValidator, StandardEvaluator},
    escrow::{EscrowBuilder, EscrowManager},
    multisig::create_participant,
    types::{EscrowConfig, EscrowRole, ReleaseCondition},
};
use bitcoin::Network;

#[tokio::main]
async fn main() {
    println!("=== AI Agent Decision-Based Escrow ===\n");

    // Create participants
    let buyer = create_participant(EscrowRole::Buyer, "buyer-ai".to_string(), Network::Testnet)
        .expect("Failed to create buyer").0;
    let seller = create_participant(EscrowRole::Seller, "seller-human".to_string(), Network::Testnet)
        .expect("Failed to create seller").0;
    let arbiter = create_participant(EscrowRole::Arbiter, "oracle-service".to_string(), Network::Testnet)
        .expect("Failed to create arbiter").0;

    // AI agent makes a decision and produces a hash
    let ai_agent_id = "ai-agent-001";
    let decision = "Approve payment for completed task #12345";
    
    // In a real system, this would be a cryptographic hash of the decision
    let decision_hash = "sha256:abc123def456";
    
    println!("AI Agent Decision:");
    println!("  Agent ID: {}", ai_agent_id);
    println!("  Decision: {}", decision);
    println!("  Hash: {}", decision_hash);
    println!();

    // Create condition based on AI decision
    let condition = ConditionBuilder::new()
        .ai_decision(ai_agent_id, decision_hash)
        .build_single()
        .expect("Failed to build condition");

    // Build escrow contract
    let mut contract = EscrowBuilder::new()
        .network(Network::Testnet)
        .threshold(2)
        .participant(buyer)
        .participant(seller)
        .participant(arbiter)
        .description("AI-verified service payment")
        .condition(condition)
        .build()
        .expect("Failed to build contract");

    contract.initialize_multisig().expect("Failed to initialize multisig");
    
    println!("Contract created: {}", contract.id);
    println!("Escrow address: {}", contract.escrow_address().unwrap());
    println!();

    // Create an evaluator with mock AI validator
    // In production, this would validate against the actual AI's signed decision
    let evaluator = StandardEvaluator::new()
        .with_ai_validator(
            ai_agent_id,
            Box::new(MockAIDecisionValidator::new(vec![
                decision_hash.to_string()  // Pre-approve this hash
            ]))
        );

    println!("Evaluating AI decision condition...");
    
    // Evaluate the condition
    let result = evaluator.evaluate(&contract.conditions[0])
        .await
        .expect("Evaluation failed");

    println!("Result:");
    println!("  Satisfied: {}", result.satisfied);
    println!("  Reason: {}", result.reason);
    println!("  Timestamp: {}", result.evaluated_at.to_rfc3339());
    println!();

    if result.satisfied {
        println!("✓ AI decision verified! Escrow can proceed to release.");
    } else {
        println!("✗ AI decision not yet verified.");
    }

    println!("\n=== How AI Agent Integration Works ===");
    println!("1. AI agent evaluates the task/service");
    println!("2. AI agent signs its decision with its private key");
    println!("3. Decision hash is recorded in the escrow condition");
    println!("4. Validator verifies the signature matches the hash");
    println!("5. If verified, the release condition is satisfied");
}
