use anyhow::Result;
use std::env;
use mpl_core::{
    instructions::CreateV1Builder,
    types::{ FreezeDelegate, Plugin, PluginAuthority, PluginAuthorityPair },
};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{
    pubkey::Pubkey,
    signature::{ read_keypair_file, Keypair, Signature, Signer },
    transaction::Transaction,
};
pub struct NftFlowResult {
    pub asset: Pubkey,
    pub signature: Signature,
}

pub async fn create_nft_flow(rpc_client: &RpcClient) -> Result<NftFlowResult> {
    let wallet_path = env::var("WALLET_PATH")?;
    let payer = read_keypair_file(shellexpand::tilde(&wallet_path).to_string()).unwrap();
    let asset = Keypair::new();

    let nft_uri = env::var("NFT_URI")?;
    let create_asset_ix = CreateV1Builder::new()
        .asset(asset.pubkey())
        .payer(payer.pubkey())
        .name("Turbine NFT".to_string())
        .uri(nft_uri.to_string())
        .plugins(
            vec![PluginAuthorityPair {
                plugin: Plugin::FreezeDelegate(FreezeDelegate {
                    frozen: false,
                }),

                authority: Some(PluginAuthority::Owner),
            }]
        )
        .instruction();
    let recent_blockhash = rpc_client.get_latest_blockhash().await?;

    let transaction = Transaction::new_signed_with_payer(
        &[create_asset_ix],
        Some(&payer.pubkey()),
        &[&payer, &asset],
        recent_blockhash
    );

    let signature = rpc_client.send_and_confirm_transaction(&transaction).await?;

    println!("NFT CREATED SUCCESSFULLY");

    println!("NFT Asset:");
    println!("{}", asset.pubkey());

    println!("Transaction Signature:");
    println!("{}", signature);

    println!("Explorer:");

    println!("https://explorer.solana.com/address/{}?cluster=devnet", asset.pubkey());

    Ok(NftFlowResult {
        asset: asset.pubkey(),
        signature,
    })
}
