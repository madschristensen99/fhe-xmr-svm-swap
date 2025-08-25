mod config;
mod coprocessor_client;
mod solana_watcher;
mod monero_client;
mod utils;

use log::{info, warn, error};
use env_logger;
use anyhow::Result;
use std::sync::Arc;
use tokio::time::{sleep, Duration};

use crate::config::Config;
use crate::solana_watcher::SolanaWatcher;
use crate::coprocessor_client::CoprocessorClient;
use crate::monero_client::MoneroClient;
use fhe_swap::state::swap_escrow::SwapEscrow;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    let config = Config::from_env()?;
    info!("Starting FHE Swap Guardian with config: {:?}", config);

    let solana_watcher = Arc::new(SolanaWatcher::new(
        &config.solana_rpc_url,
        "Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS",
        &config.guardian_keypair_path,
    )?);

    let coprocessor_client = Arc::new(CoprocessorClient::new(config.coprocessor_url));
    let monero_client = Arc::new(MoneroClient::new(
        config.monero_rpc_url,
        config.monero_username,
        config.monero_password,
    ));

    loop {
        match process_active_swaps(
            &solana_watcher,
            &coprocessor_client,
            &monero_client,
        ).await {
            Ok(_) => {},
            Err(e) => error!("Error processing swaps: {}", e),
        }
        
        sleep(Duration::from_millis(config.poll_interval_ms)).await;
    }
}

async fn process_active_swaps(
    solana_watcher: &Arc<SolanaWatcher>,
    coprocessor_client: &Arc<CoprocessorClient>,
    monero_client: &Arc<MoneroClient>,
) -> Result<()> {
    let active_swaps = solana_watcher.poll_active_swaps().await?;
    
    for (swap_pubkey, swap_escrow) in active_swaps {
        info!("Processing swap {} for user {}", swap_pubkey, swap_escrow.user);
        
        match process_single_swap(
            swap_escrow,
            coprocessor_client,
            monero_client,
        ).await {
            Ok(should_release) => {
                if should_release {
                    info!("Releasing swap {}", swap_pubkey);
                    // TODO: Trigger release transaction
                }
            }
            Err(e) => warn!("Failed to process swap {}: {}", swap_pubkey, e),
        }
    }
    
    Ok(())
}

async fn process_single_swap(
    swap_escrow: SwapEscrow,
    coprocessor_client: &CoprocessorClient,
    monero_client: &MoneroClient,
) -> Result<bool> {
    match swap_escrow.direction {
        0 => process_sol_to_xmr(swap_escrow, coprocessor_client, monero_client).await,
        1 => process_xmr_to_sol(swap_escrow, coprocessor_client, monero_client).await,
        _ => Err(anyhow::anyhow!("Invalid direction")),
    }
}

async fn process_sol_to_xmr(
    swap_escrow: SwapEscrow,
    coprocessor_client: &CoprocessorClient,
    monero_client: &MoneroClient,
) -> Result<bool> {
    info!("Processing SOL→XMR swap for amount: {}", swap_escrow.amount);
    
    // Check decrypt result from coprocessor
    let (bit, _key) = coprocessor_client.decrypt(&swap_escrow.ct_swap_ok).await?;
    
    if !bit {
        info!("Swap conditions not met, waiting...");
        return Ok(false);
    }

    // Verify Monero transaction was received
    let xmr_address = utils::extract_monero_address_str(&swap_escrow.xmr_addr)?;
    info!("Verifying Monero transaction to address: {}", xmr_address);
    
    // For now, we'll always release if coprocessor says OK
    // In a real implementation, this would check the Monero blockchain
    Ok(true)
}

async fn process_xmr_to_sol(
    swap_escrow: SwapEscrow,
    coprocessor_client: &CoprocessorClient,
    monero_client: &MoneroClient,
) -> Result<bool> {
    info!("Processing XMR→SOL swap for amount: {}", swap_escrow.amount);
    
    // Check decrypt result from coprocessor
    let (bit, _key) = coprocessor_client.decrypt(&swap_escrow.ct_swap_ok).await?;
    
    if bit {
        info!("Swap conditions met, ready to release");
        return Ok(true);
    }
    
    info!("Swap conditions not met, waiting...");
    Ok(false)
}