use anyhow::Result;
use dotenvy::dotenv;
use std::env;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_commitment_config::CommitmentConfig;
use turbine_3_assignment::spl_token::create_token_flow;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    let rpc_client = RpcClient::new_with_commitment(
        env::var("RPC_URL")?.to_string(),
        CommitmentConfig::confirmed()
    );
    create_token_flow(&rpc_client).await.unwrap();

    Ok(())
}
