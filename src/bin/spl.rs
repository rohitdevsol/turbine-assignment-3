use anyhow::Result;

use solana_client::nonblocking::rpc_client::RpcClient;

use solana_commitment_config::CommitmentConfig;
use turbine_3_assignment::spl_token::create_token_flow;

#[tokio::main]
async fn main() -> Result<()> {
    let rpc_client = RpcClient::new_with_commitment(
        "https://api.devnet.solana.com".to_string(),
        CommitmentConfig::confirmed()
    );
    create_token_flow(&rpc_client).await.unwrap();

    Ok(())
}
