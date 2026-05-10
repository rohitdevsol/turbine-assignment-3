use anyhow::Result;

use mpl_token_metadata::{
    accounts::Metadata,
    instructions::{ CreateV1, CreateV1InstructionArgs },
    types::{ TokenStandard },
};

use solana_client::nonblocking::rpc_client::RpcClient;

use solana_commitment_config::CommitmentConfig;

use solana_sdk::{
    program_pack::Pack,
    pubkey::Pubkey,
    signature::{ Keypair, Signature, Signer, read_keypair_file },
    transaction::Transaction,
};

use solana_system_interface::instruction::create_account;

use spl_associated_token_account_interface::{
    address::get_associated_token_address,
    instruction::create_associated_token_account,
};

use spl_token_interface::{
    id as token_program_id,
    instruction::{ initialize_mint, mint_to_checked, transfer_checked },
    state::Mint,
};

pub struct TokenFlowResult {
    pub mint: Pubkey,
    pub payer_ata: Pubkey,
    pub receiver_ata: Pubkey,
    pub signature: Signature,
}

pub async fn create_token_flow(rpc_client: &RpcClient) -> Result<TokenFlowResult> {
    // i am the payer so I will load my wallet
    let payer = read_keypair_file(
        shellexpand::tilde("~/.config/solana/id.json").to_string()
    ).unwrap();

    let mint = Keypair::new();
    let receiver = Keypair::new();
    let decimals = 3;

    let mint_rent = rpc_client.get_minimum_balance_for_rent_exemption(Mint::LEN).await.unwrap();
    let payer_ata = get_associated_token_address(&payer.pubkey(), &mint.pubkey());
    let receiver_ata = get_associated_token_address(&receiver.pubkey(), &mint.pubkey());
    let (metadata_pda, _) = Metadata::find_pda(&mint.pubkey());

    let create_metadata_ix = (CreateV1 {
        metadata: metadata_pda,
        master_edition: None,
        mint: (mint.pubkey(), true),
        authority: payer.pubkey(),
        payer: payer.pubkey(),
        update_authority: (payer.pubkey(), true),
        system_program: solana_sdk::system_program::ID,
        sysvar_instructions: solana_sdk::sysvar::instructions::ID,
        spl_token_program: Some(token_program_id()),
    }).instruction(CreateV1InstructionArgs {
        name: "TurbineCoin".to_string(),
        symbol: "Turbine".to_string(),
        uri: "https://raw.githubusercontent.com/rohitdevsol/turbine-assignment-3/refs/heads/master/metadata.json".to_string(),
        seller_fee_basis_points: 0,
        primary_sale_happened: false,
        is_mutable: true,
        token_standard: TokenStandard::Fungible,
        decimals: Some(decimals),
        collection: None,
        uses: None,
        collection_details: None,
        creators: None,
        rule_set: None,
        print_supply: None,
    });

    let create_mint_account_ix = create_account(
        &payer.pubkey(),
        &mint.pubkey(),
        mint_rent,
        Mint::LEN as u64,
        &token_program_id()
    );

    let initialize_mint_ix = initialize_mint(
        &token_program_id(),
        &mint.pubkey(),
        &payer.pubkey(),
        Some(&payer.pubkey()),
        decimals
    )?;

    let create_payer_ata_ix = create_associated_token_account(
        &payer.pubkey(),
        &payer.pubkey(),
        &mint.pubkey(),
        &token_program_id()
    );

    let create_receiver_ata_ix = create_associated_token_account(
        &payer.pubkey(),
        &receiver.pubkey(),
        &mint.pubkey(),
        &token_program_id()
    );

    let mint_supply_ix = mint_to_checked(
        &token_program_id(),
        &mint.pubkey(),
        &payer_ata,
        &payer.pubkey(),
        &[],
        10_000,
        decimals
    )?;

    // transfer two tokens
    let transfer_ix = transfer_checked(
        &token_program_id(),
        &payer_ata,
        &mint.pubkey(),
        &receiver_ata,
        &payer.pubkey(),
        &[],
        2_000,
        decimals
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash().await?;

    let transaction = Transaction::new_signed_with_payer(
        &[
            create_mint_account_ix,
            initialize_mint_ix,
            create_metadata_ix,
            create_payer_ata_ix,
            create_receiver_ata_ix,
            mint_supply_ix,
            transfer_ix,
        ],
        Some(&payer.pubkey()),
        &[&payer, &mint],
        recent_blockhash
    );

    let signature = rpc_client.send_and_confirm_transaction(&transaction).await?;

    println!("\n=== TOKEN CREATED SUCCESSFULLY ===");

    println!("\nTransaction Signature:");
    println!("{}", signature);

    println!("\nExplorer:");

    println!("https://explorer.solana.com/tx/{}?cluster=devnet", signature);

    println!("\nMint:");
    println!("{}", mint.pubkey());

    println!("\nPayer ATA:");
    println!("{}", payer_ata);

    println!("\nReceiver ATA:");
    println!("{}", receiver_ata);

    Ok(TokenFlowResult {
        mint: mint.pubkey(),
        payer_ata,
        receiver_ata,
        signature,
    })
}
