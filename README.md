# Solana SPL Token & NFT Assignment

This project demonstrates how to create and interact with:

- SPL Fungible Tokens on Solana
- NFTs using MPL Core
- Core plugins in MPL Core

Built using Rust and the Solana ecosystem crates.

---

# Features

## SPL Token

- Create a fungible SPL token
- Initialize mint account
- Create Associated Token Accounts (ATA)
- Mint token supply
- Transfer tokens between accounts
- Attach token metadata

## NFT

- Mint NFT using MPL Core
- Use Freeze Delegate plugin
- Store NFT metadata using Arweave URI

## Testing

- Integration tests for SPL token flow
- Integration tests for NFT creation flow

---

# Project Structure

```text
solana-spl-nft/
├── Cargo.toml
├── Makefile
├── .env
├── src/
│   ├── lib.rs
│   ├── spl_token.rs
│   ├── nft_token.rs
│   └── bin/
│       ├── spl.rs
│       └── nft.rs
│
└── tests/
    ├── spl_test.rs
    └── nft_test.rs
```

---

# Tech Stack

- Rust
- Solana SDK
- SPL Token Program
- MPL Core
- Metaplex Token Metadata
- Tokio Async Runtime

---

# Environment Variables

Create a `.env` file in the root directory.

```env
RPC_URL=https://api.devnet.solana.com

WALLET_PATH=~/.config/solana/id.json

NFT_URI=valid_uri

TOKEN_METADATA_URI=https://raw.githubusercontent.com/yourusername/yourrepo/main/metadata.json
```

---

# Installation

Clone the repository:

```bash
git clone https://github.com/rohitdevsol/turbine-assignment-3
cd turbine-assignment-3
```

Install dependencies:

```bash
cargo build
```

---

# Setup Solana CLI

Set Devnet:

```bash
solana config set --url devnet
```

Airdrop SOL:

```bash
solana airdrop 2
```

Check wallet balance:

```bash
solana balance
```

---

# Running SPL Token Flow

```bash
make run-spl
```

This will:

- Create SPL token mint
- Create token accounts
- Mint supply
- Transfer tokens

---

# Running NFT Flow

```bash
make run-nft
```

This will:

- Mint NFT using MPL Core
- Attach metadata URI
- Use Freeze Delegate plugin

---

# Running Tests

```bash
make test
```

Tests verify:

- Mint creation
- Token balances
- NFT metadata
- Account state

---

# SPL Token Concepts Used

- Mint Account
- Associated Token Accounts (ATA)
- Mint Authority
- Freeze Authority
- Transfer Checked
- Token Metadata

---

# MPL Core Concepts Used

- Asset Creation
- Core Plugins
- Freeze Delegate Plugin
- Metadata URI
- Update Authority

---

# Explorer

Transactions and assets can be viewed on:

- https://explorer.solana.com/?cluster=devnet

---

# Author

Rohit Kumar
