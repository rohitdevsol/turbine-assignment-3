use anyhow::Result;
use dotenvy::dotenv;
use mpl_core::accounts::BaseAssetV1;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_commitment_config::CommitmentConfig;
use turbine_3_assignment::nft_token::create_nft_flow;

#[tokio::test]
async fn test_nft_creation_flow() -> Result<()> {
    dotenv().ok();
    let rpc_client = RpcClient::new_with_commitment(
        std::env::var("RPC_URL")?.to_string(),
        CommitmentConfig::confirmed()
    );
    let result = create_nft_flow(&rpc_client).await?;
    let asset_account_data = rpc_client.get_account_data(&result.asset).await?;
    let asset = BaseAssetV1::from_bytes(&asset_account_data)?;

    assert_eq!(asset.name, "Turbine NFT");
    assert_eq!(asset.uri, std::env::var("NFT_URI")?);
    println!("NFT tests passed successfully.");

    Ok(())
}
