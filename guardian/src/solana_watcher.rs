use anchor_client::{Client, Program};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{commitment_config::CommitmentConfig, pubkey::Pubkey, signature::Keypair};
use std::str::FromStr;
use anyhow::Result;
use fhe_swap::state::swap_escrow::SwapEscrow;

pub struct SolanaWatcher {
    pub client: RpcClient,
    pub program: Program,
    pub program_id: Pubkey,
    pub guardian_keypair: Keypair,
}

impl SolanaWatcher {
    pub fn new(
        rpc_url: &str,
        program_id: &str,
        keypair_path: &str,
    ) -> Result<Self> {
        let client = RpcClient::new_with_commitment(
            rpc_url.to_string(),
            CommitmentConfig::confirmed(),
        );

        let program_id = Pubkey::from_str(program_id)?;
        let guardian_keypair = Keypair::from_bytes(&std::fs::read(keypair_path)?)?;

        let payer = guardian_keypair.insecure_clone();
        let anchor_client = Client::new_with_options(
            rpc_url.to_string(),
            payer,
            CommitmentConfig::confirmed(),
        );
        let program = anchor_client.program(program_id)?;

        Ok(Self {
            client,
            program,
            program_id,
            guardian_keypair,
        })
    }

    pub async fn poll_active_swaps(&self) -> Result<Vec<(Pubkey, SwapEscrow)>> {
        let filter = vec![
            solana_client::rpc_filter::RpcFilterType::Memcmp(
                solana_client::rpc_filter::Memcmp {
                    offset: 0,
                    bytes: solana_client::rpc_filter::MemcmpEncodedBytes::Bytes(vec![0]), // status = Locked
                    encoding: None,
                }
            ),
        ];

        let accounts = self.client.get_program_accounts_with_config(
            &self.program_id,
            solana_client::rpc_config::RpcProgramAccountsConfig {
                filters: Some(filter),
                account_config: solana_client::rpc_config::RpcAccountInfoConfig {
                    encoding: Some(solana_account_decoder::UiAccountEncoding::Base64),
                    commitment: Some(CommitmentConfig::confirmed()),
                    ..Default::default()
                },
                ..Default::default()
            }
        )?;

        let mut swaps = Vec::new();
        for (pubkey, account) in accounts {
            if let Ok(data) = SwapEscrow::try_deserialize(&mut &account.data[..]) {
                swaps.push((pubkey, data));
            }
        }

        Ok(swaps)
    }
}