use anyhow::Result;
use dotenvy::dotenv;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_commitment_config::CommitmentConfig;
use spl_token::solana_program::program_pack::Pack;
use spl_token::state::{ Account as TokenAccount, Mint };
use turbine_3_assignment::spl_token::create_token_flow;

#[tokio::test]
async fn test_spl_token_creation_flow() -> Result<()> {
    dotenv().ok();
    let rpc_client = RpcClient::new_with_commitment(
        std::env::var("RPC_URL")?.to_string(),
        CommitmentConfig::confirmed()
    );

    let result = create_token_flow(&rpc_client).await?;
    let mint_account_data = rpc_client.get_account_data(&result.mint).await?;
    let mint_state = Mint::unpack(&mint_account_data)?;

    assert_eq!(mint_state.decimals, 3);
    assert_eq!(mint_state.supply, 10_000);

    let payer_ata_data = rpc_client.get_account_data(&result.payer_ata).await?;
    let payer_token_account = TokenAccount::unpack(&payer_ata_data)?;
    let receiver_ata_data = rpc_client.get_account_data(&result.receiver_ata).await?;
    let receiver_token_account = TokenAccount::unpack(&receiver_ata_data)?;

    assert_eq!(payer_token_account.amount, 8_000);
    assert_eq!(receiver_token_account.amount, 2_000);

    println!("All SPL token tests passed.");
    Ok(())
}
