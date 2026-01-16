//! Real-time testing for MEXC adapter execution client
//!
//! This test connects to MEXC exchange and tests the execution client's
//! ability to receive order updates and account updates via WebSocket.

use nautilus_mexc::{
    config::{MexcDataClientConfig, MexcExecClientConfig},
    factories::{MexcDataClientFactory, MexcExecutionClientFactory},
};
use nautilus_common::enums::Environment;
use nautilus_live::node::LiveNode;
use nautilus_model::identifiers::{AccountId, TraderId};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();
    
    // Initialize logging
    nautilus_common::logging::ensure_logging_initialized();

    let environment = Environment::Live;
    let trader_id = TraderId::from("TESTER-001");
    let account_id = AccountId::from("MEXC-001");
    let node_name = "MEXC-EXEC-TESTER".to_string();

    // Configure MEXC data client (needed for instruments)
    let data_config = MexcDataClientConfig {
        api_key: std::env::var("MEXC_API_KEY").ok(),
        api_secret: std::env::var("MEXC_API_SECRET").ok(),
        ..Default::default()
    };

    // Configure MEXC execution client (required for order/account updates)
    let exec_config = MexcExecClientConfig {
        trader_id,
        account_id,
        api_key: std::env::var("MEXC_API_KEY").ok(),
        api_secret: std::env::var("MEXC_API_SECRET").ok(),
        ..Default::default()
    };

    let data_factory = MexcDataClientFactory::new();
    let exec_factory = MexcExecutionClientFactory::new();

    // Build the live node with both data and execution clients
    let mut node = LiveNode::builder(trader_id, environment)?
        .with_name(node_name)
        .add_data_client(None, Box::new(data_factory), Box::new(data_config))?
        .add_exec_client(None, Box::new(exec_factory), Box::new(exec_config))?
        .with_timeout_connection(30)
        .with_delay_post_stop_secs(5)
        .build()?;

    log::info!("MEXC Execution Client node built successfully");
    log::info!("This test will:");
    log::info!("  1. Connect to MEXC WebSocket user data stream");
    log::info!("  2. Automatically subscribe to order updates");
    log::info!("  3. Automatically subscribe to account updates");
    log::info!("  4. Log all received order and account events");
    log::info!("");
    log::info!("Note: This test only listens for updates. It does NOT submit orders.");
    log::info!("To see updates, you need to manually place orders on MEXC exchange.");
    log::info!("Press Ctrl+C to stop");

    // Run the node (this will connect and start receiving execution events)
    node.run().await?;

    Ok(())
}
