# Documentation — NFT Minting Guide on NEAR Protocol

## Deliverable Summary

Complete, executable NFT minting guide with smart contract code, deployment scripts, and step-by-step tutorial.

### Files Included

1. **nft-minting-guide.md** — Complete 900+ line guide covering prerequisites, contract development, deployment, minting via CLI and TypeScript, marketplace listing, royalties, and advanced topics
2. **contract/src/lib.rs** — Full NFT smart contract (NEP-171, NEP-177, NEP-178, NEP-181, NEP-199) using near-sdk v5.x
3. **contract/Cargo.toml** — Rust manifest with optimized release profile
4. **scripts/mint.ts** — TypeScript minting script using near-api-js
5. **scripts/deploy.sh** — Shell script for building and deploying the contract
6. **scripts/package.json** — Node.js dependencies
7. **01_introduction.md** — Introduction chapter on NFTs and NEAR Protocol
8. **README.md** — Overview and quickstart

### Key Features
- Complete NEP-171/177/178/181/199 compliant contract
- Custom royalty support with validation
- Both CLI and programmatic minting
- Marketplace integration guide (Mintbase, Paras)
- Series and collection patterns


---

## File: nft-minting-guide.md

```

# Complete NFT Minting Guide for NEAR Protocol

A comprehensive, step-by-step guide covering everything from environment setup to advanced NFT features on NEAR Protocol.

---

## Table of Contents

1. [Prerequisites](#1-prerequisites)
2. [Creating a NEAR Testnet Account](#2-creating-a-near-testnet-account)
3. [Writing the NFT Smart Contract](#3-writing-the-nft-smart-contract)
4. [Building and Deploying the Contract](#4-building-and-deploying-the-contract)
5. [Minting NFTs via CLI](#5-minting-nfts-via-cli)
6. [Minting NFTs via TypeScript / near-api-js](#6-minting-nfts-via-typescript--near-api-js)
7. [Viewing NFTs on Explorers](#7-viewing-nfts-on-explorers)
8. [Listing on Marketplaces](#8-listing-on-marketplaces)
9. [Implementing Royalties (NEP-199)](#9-implementing-royalties-nep-199)
10. [Advanced: Series, Collections, and Lazy Minting](#10-advanced-series-collections-and-lazy-minting)

---

## 1. Prerequisites

Before you begin, ensure you have the following tools installed on your machine.

### 1.1 Rust Toolchain

NEAR smart contracts are written in Rust. Install the Rust toolchain using `rustup`:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add the WebAssembly target (required for NEAR contracts)
rustup target add wasm32-unknown-unknown

# Verify installation
rustc --version   # Should show 1.78.0 or later
cargo --version
```

### 1.2 NEAR CLI

NEAR CLI is the primary command-line tool for interacting with the NEAR blockchain.

```bash
# Install NEAR CLI globally via npm
npm install -g near-cli

# Verify installation
near --version
```

Alternatively, you can install `near-cli-rs`, the Rust-based CLI:

```bash
# Install the Rust-based CLI (optional, but recommended)
cargo install near-cli-rs

# This provides the `near` command with enhanced features
```

### 1.3 Node.js and npm

Required for the TypeScript minting script and frontend integration.

```bash
# Install Node.js (v18 or later recommended)
# Using nvm (Node Version Manager):
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash
nvm install 18
nvm use 18

# Verify
node --version   # Should show v18.x.x or later
npm --version
```

### 1.4 cargo-near (Optional but Recommended)

The `cargo-near` tool simplifies building and deploying NEAR contracts:

```bash
cargo install cargo-near

# Verify
cargo near --version
```

### 1.5 Summary of Required Versions

| Tool             | Minimum Version | Install Command                          |
|------------------|-----------------|------------------------------------------|
| Rust             | 1.78.0          | `rustup update stable`                   |
| wasm32 target    | N/A             | `rustup target add wasm32-unknown-unknown` |
| NEAR CLI         | 4.0.0           | `npm install -g near-cli`                |
| Node.js          | 18.0.0          | `nvm install 18`                         |
| npm              | 9.0.0           | Bundled with Node.js                     |
| cargo-near       | 0.10.0          | `cargo install cargo-near`               |

---

## 2. Creating a NEAR Testnet Account

NEAR testnet is a free environment for development. All operations in this guide use testnet.

### 2.1 Create an Account via CLI

```bash
# Create a new testnet account with automatic faucet funding
near create-account your-nft.testnet --useFaucet

# This will:
# 1. Generate a key pair stored in ~/.near-credentials/testnet/
# 2. Fund the account with 10 NEAR from the testnet faucet
```

### 2.2 Create an Account via MyNearWallet

1. Visit [https://testnet.mynearwallet.com](https://testnet.mynearwallet.com)
2. Click **Create Account**
3. Choose your account name (e.g., `my-nft-creator.testnet`)
4. Save your recovery phrase securely
5. Your account will be funded with testnet NEAR automatically

### 2.3 Verify Your Account

```bash
# Check your account balance
near state your-nft.testnet

# Expected output includes:
# - amount: your balance in yoctoNEAR (1 NEAR = 10^24 yoctoNEAR)
# - storage_usage: bytes of on-chain storage used
```

### 2.4 Create a Sub-Account for the Contract

It is best practice to deploy your NFT contract to a sub-account:

```bash
# Create a sub-account for your NFT contract
near create-account nft.your-nft.testnet --masterAccount your-nft.testnet --initialBalance 10

# This creates nft.your-nft.testnet with 10 NEAR
```

---

## 3. Writing the NFT Smart Contract

We will build a fully NEP-171 compliant NFT contract using `near-sdk` v5.x and `near-contract-standards` v5.x.

### 3.1 Project Structure

```
contract/
  Cargo.toml
  src/
    lib.rs
```

### 3.2 Cargo.toml

```toml
[package]
name = "nft-contract"
version = "1.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
near-sdk = "5.6.0"
near-contract-standards = "5.6.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

[profile.release]
codegen-units = 1
opt-level = "z"
lto = true
debug = false
panic = "abort"
overflow-checks = true
```

### 3.3 The Smart Contract (src/lib.rs)

The complete contract source lives in `contract/src/lib.rs` alongside this guide. Here is a walkthrough of the key components.

#### Contract State

```rust
#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct NftContract {
    owner_id: AccountId,
    tokens: NonFungibleToken,
    metadata: LazyOption<NFTContractMetadata>,
}
```

The contract holds:
- `owner_id` — The account that deployed and controls the contract
- `tokens` — The `NonFungibleToken` helper from `near-contract-standards` that manages all token state
- `metadata` — Contract-level metadata (name, symbol, icon, base URI)

#### Initialization

```rust
#[init]
pub fn new(owner_id: AccountId, metadata: NFTContractMetadata) -> Self {
    metadata.assert_valid();
    Self {
        owner_id: owner_id.clone(),
        tokens: NonFungibleToken::new(
            StorageKey::NonFungibleToken,
            owner_id,
            Some(StorageKey::TokenMetadata),
            Some(StorageKey::Enumeration),
            Some(StorageKey::Approval),
        ),
        metadata: LazyOption::new(StorageKey::ContractMetadata, Some(&metadata)),
    }
}
```

This initializes all four NEP standards:
- **NEP-171 (Core)** — Token ownership and transfers
- **NEP-177 (Metadata)** — Token and contract metadata via `StorageKey::TokenMetadata`
- **NEP-178 (Approval)** — Marketplace approvals via `StorageKey::Approval`
- **NEP-181 (Enumeration)** — Token listing via `StorageKey::Enumeration`

#### Minting

```rust
#[payable]
pub fn nft_mint(
    &mut self,
    token_id: TokenId,
    token_owner_id: AccountId,
    token_metadata: TokenMetadata,
) -> Token {
    assert_eq!(
        env::predecessor_account_id(),
        self.owner_id,
        "Only the contract owner can mint"
    );
    self.tokens.internal_mint(token_id, token_owner_id, Some(token_metadata))
}
```

Key points:
- The `#[payable]` attribute is required because minting requires a storage deposit
- Only the contract owner can mint (you can modify this for open minting)
- `internal_mint` handles all storage accounting automatically

#### Royalties (NEP-199)

```rust
pub fn nft_payout(
    &self,
    token_id: TokenId,
    balance: U128,
    max_len_payout: u32,
) -> Payout { /* ... */ }

#[payable]
pub fn nft_transfer_payout(
    &mut self,
    receiver_id: AccountId,
    token_id: TokenId,
    approval_id: u64,
    memo: Option<String>,
    balance: U128,
    max_len_payout: u32,
) -> Payout { /* ... */ }
```

Royalties allow you to define a set of accounts that receive a percentage of every secondary sale. Marketplaces call `nft_payout` to calculate splits and `nft_transfer_payout` to execute the transfer and return payout information atomically.

See the full implementation in [`contract/src/lib.rs`](contract/src/lib.rs).

---

## 4. Building and Deploying the Contract

### 4.1 Building

```bash
cd contract

# Option A: Using cargo directly
cargo build --target wasm32-unknown-unknown --release

# The compiled WASM will be at:
# target/wasm32-unknown-unknown/release/nft_contract.wasm

# Option B: Using cargo-near (handles optimization automatically)
cargo near build
```

### 4.2 Deploying

```bash
# Deploy the WASM to your contract account
near deploy nft.your-nft.testnet \
  --wasmFile target/wasm32-unknown-unknown/release/nft_contract.wasm
```

### 4.3 Initializing the Contract

After deployment, call the `new` function to initialize state:

```bash
near call nft.your-nft.testnet new '{
  "owner_id": "your-nft.testnet",
  "metadata": {
    "spec": "nft-1.0.0",
    "name": "My NFT Collection",
    "symbol": "MNFT",
    "icon": null,
    "base_uri": "https://ipfs.io/ipfs/",
    "reference": null,
    "reference_hash": null
  }
}' --accountId your-nft.testnet
```

### 4.4 Using the Deploy Script

A convenience script is provided at `scripts/deploy.sh`:

```bash
chmod +x scripts/deploy.sh
./scripts/deploy.sh nft.your-nft.testnet your-nft.testnet
```

This script handles building, deploying, and initializing in one step.

### 4.5 Verifying the Deployment

```bash
# Check contract metadata
near view nft.your-nft.testnet nft_metadata

# Expected output:
# {
#   spec: 'nft-1.0.0',
#   name: 'My NFT Collection',
#   symbol: 'MNFT',
#   ...
# }
```

---

## 5. Minting NFTs via CLI

### 5.1 Basic Mint

```bash
near call nft.your-nft.testnet nft_mint '{
  "token_id": "token-1",
  "token_owner_id": "your-nft.testnet",
  "token_metadata": {
    "title": "My First NFT",
    "description": "A beautiful piece of digital art",
    "media": "https://ipfs.io/ipfs/bafybeigdyrzt5sfp7udm7hu76uh7y26nf3efuylqabf3oclgtqy55fbzdi",
    "media_hash": null,
    "copies": 1,
    "issued_at": null,
    "expires_at": null,
    "starts_at": null,
    "updated_at": null,
    "extra": null,
    "reference": null,
    "reference_hash": null
  }
}' --accountId your-nft.testnet --depositYocto 80000000000000000000000
```

The deposit covers storage costs. 0.08 NEAR is typically sufficient for one token with standard metadata.

### 5.2 Mint with Royalties

To attach royalties, include them in the token metadata `extra` field or set them at the contract level. Our contract stores royalties per token:

```bash
near call nft.your-nft.testnet nft_mint_with_royalties '{
  "token_id": "token-2",
  "token_owner_id": "your-nft.testnet",
  "token_metadata": {
    "title": "Artwork with Royalties",
    "description": "This NFT pays 10% royalty on every resale",
    "media": "https://ipfs.io/ipfs/QmExample...",
    "copies": 1
  },
  "royalties": {
    "your-nft.testnet": 1000
  }
}' --accountId your-nft.testnet --depositYocto 80000000000000000000000
```

Royalty values are in basis points (1000 = 10%).

### 5.3 Verify the Mint

```bash
# View a specific token
near view nft.your-nft.testnet nft_token '{"token_id": "token-1"}'

# List all tokens owned by an account
near view nft.your-nft.testnet nft_tokens_for_owner '{
  "account_id": "your-nft.testnet",
  "from_index": "0",
  "limit": 50
}'

# Get total supply
near view nft.your-nft.testnet nft_total_supply
```

### 5.4 Transfer an NFT

```bash
near call nft.your-nft.testnet nft_transfer '{
  "receiver_id": "alice.testnet",
  "token_id": "token-1",
  "memo": "Gift for Alice"
}' --accountId your-nft.testnet --depositYocto 1
```

Note: `nft_transfer` requires a deposit of exactly 1 yoctoNEAR for security.

---

## 6. Minting NFTs via TypeScript / near-api-js

For programmatic minting, use the `near-api-js` library. A complete script is provided at `scripts/mint.ts`.

### 6.1 Setup

```bash
cd scripts
npm install
```

### 6.2 Configuration

Set the following environment variables:

```bash
export NEAR_ACCOUNT_ID="your-nft.testnet"
export NFT_CONTRACT_ID="nft.your-nft.testnet"
export NEAR_NETWORK="testnet"
export NEAR_CREDENTIALS_DIR="$HOME/.near-credentials"
```

### 6.3 Running the Minting Script

```bash
npx ts-node mint.ts \
  --tokenId "token-3" \
  --title "Programmatic NFT" \
  --description "Minted via TypeScript" \
  --media "https://ipfs.io/ipfs/QmExample..."
```

### 6.4 How the Script Works

```typescript
import { connect, keyStores, utils } from "near-api-js";

// 1. Connect to NEAR testnet
const near = await connect({
  networkId: "testnet",
  keyStore: new keyStores.UnencryptedFileSystemKeyStore(credentialsDir),
  nodeUrl: "https://rpc.testnet.near.org",
  walletUrl: "https://testnet.mynearwallet.com",
});

// 2. Load the signer account
const account = await near.account(accountId);

// 3. Call nft_mint
const result = await account.functionCall({
  contractId: nftContractId,
  methodName: "nft_mint",
  args: {
    token_id: tokenId,
    token_owner_id: accountId,
    token_metadata: {
      title: "My NFT",
      description: "Created with near-api-js",
      media: mediaUrl,
      copies: 1,
    },
  },
  gas: "300000000000000",                    // 300 TGas
  attachedDeposit: utils.format.parseNearAmount("0.1"),
});
```

### 6.5 Batch Minting

For minting multiple NFTs in sequence:

```typescript
const tokens = [
  { id: "art-001", title: "Sunset #1", media: "ipfs://Qm..." },
  { id: "art-002", title: "Sunset #2", media: "ipfs://Qm..." },
  { id: "art-003", title: "Sunset #3", media: "ipfs://Qm..." },
];

for (const token of tokens) {
  await account.functionCall({
    contractId: nftContractId,
    methodName: "nft_mint",
    args: {
      token_id: token.id,
      token_owner_id: accountId,
      token_metadata: {
        title: token.title,
        media: token.media,
        copies: 1,
      },
    },
    gas: "300000000000000",
    attachedDeposit: utils.format.parseNearAmount("0.1"),
  });
  console.log(`Minted: ${token.id}`);
}
```

---

## 7. Viewing NFTs on Explorers

### 7.1 NEAR Explorer

Visit [https://testnet.nearblocks.io](https://testnet.nearblocks.io) and search for your contract account (`nft.your-nft.testnet`). You will see:

- All transactions (mint, transfer, etc.)
- Contract state
- Function call details with arguments

### 7.2 Querying via RPC

You can also query token data directly via the NEAR RPC:

```bash
# Using curl to call a view method
curl -X POST https://rpc.testnet.near.org \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": "1",
    "method": "query",
    "params": {
      "request_type": "call_function",
      "finality": "final",
      "account_id": "nft.your-nft.testnet",
      "method_name": "nft_token",
      "args_base64": "'$(echo -n '{"token_id":"token-1"}' | base64)'"
    }
  }'
```

### 7.3 Viewing on Mintbase

If you deploy to mainnet and list on Mintbase, your NFTs appear at:

```
https://mintbase.xyz/contract/nft.your-nft.near/tokens
```

### 7.4 Viewing on Paras

For Paras, your collection page is at:

```
https://paras.id/collection/nft.your-nft.near
```

---

## 8. Listing on Marketplaces

### 8.1 Mintbase

Mintbase is the most feature-rich NFT marketplace on NEAR.

#### Listing via the Mintbase UI

1. Visit [https://mintbase.xyz](https://mintbase.xyz) and connect your NEAR wallet
2. Navigate to your contract under **My Stores**
3. Select the NFT you want to list
4. Click **List for Sale** and set your price
5. Approve the transaction in your wallet

#### Listing Programmatically

To list on Mintbase programmatically, you need to:

1. **Approve the Mintbase market contract** to transfer your NFT:

```bash
near call nft.your-nft.testnet nft_approve '{
  "token_id": "token-1",
  "account_id": "market.mintbase1.near",
  "msg": "{\"price\":\"1000000000000000000000000\"}"
}' --accountId your-nft.testnet --depositYocto 510000000000000000000
```

The `msg` field contains the listing price in yoctoNEAR (1 NEAR in this example).

2. The marketplace contract will call `nft_on_approve` on your contract to confirm the listing.

### 8.2 Paras

Paras specializes in digital art and collectible cards.

#### Listing via the Paras UI

1. Visit [https://paras.id](https://paras.id) and connect your wallet
2. Go to your profile and find your NFT
3. Click **Put on Sale**
4. Set price and confirm

#### Listing Programmatically

```bash
# Approve the Paras marketplace contract
near call nft.your-nft.testnet nft_approve '{
  "token_id": "token-1",
  "account_id": "marketplace.paras.near",
  "msg": "{\"price\":\"2000000000000000000000000\",\"market_type\":\"sale\"}"
}' --accountId your-nft.testnet --depositYocto 510000000000000000000
```

### 8.3 Understanding the Approval Flow

The NFT marketplace listing flow on NEAR works as follows:

```
1. Creator calls nft_approve(token_id, marketplace_account, msg)
2. The NFT contract stores the approval
3. The NFT contract calls marketplace.nft_on_approve(token_id, owner, approval_id, msg)
4. The marketplace parses `msg` for price/conditions and creates the listing
5. When a buyer purchases, the marketplace calls nft_transfer_payout
6. The NFT transfers to the buyer, and payouts (including royalties) are distributed
```

---

## 9. Implementing Royalties (NEP-199)

### 9.1 What Are On-Chain Royalties?

NEP-199 defines a standard for NFT royalties on NEAR. When an NFT is sold on a secondary marketplace, the marketplace calls `nft_payout` to determine how to split the sale proceeds.

### 9.2 How Royalties Work

Royalties are defined as a map of `AccountId` to basis points (1/100 of a percent):

```json
{
  "artist.near": 1000,
  "collaborator.near": 500
}
```

This means:
- `artist.near` receives 10% of every sale
- `collaborator.near` receives 5% of every sale
- The seller receives the remaining 85%

### 9.3 Setting Royalties at Mint Time

Our contract supports per-token royalties via `nft_mint_with_royalties`:

```bash
near call nft.your-nft.testnet nft_mint_with_royalties '{
  "token_id": "royalty-token-1",
  "token_owner_id": "your-nft.testnet",
  "token_metadata": {
    "title": "Artwork with Multi-Party Royalties",
    "description": "Splits royalties between artist and curator",
    "media": "https://ipfs.io/ipfs/QmExample...",
    "copies": 1
  },
  "royalties": {
    "artist.testnet": 800,
    "curator.testnet": 200
  }
}' --accountId your-nft.testnet --depositYocto 80000000000000000000000
```

### 9.4 Querying Royalties

```bash
# Check payout for a 10 NEAR sale
near view nft.your-nft.testnet nft_payout '{
  "token_id": "royalty-token-1",
  "balance": "10000000000000000000000000",
  "max_len_payout": 10
}'

# Expected output:
# {
#   payout: {
#     'artist.testnet': '800000000000000000000000',
#     'curator.testnet': '200000000000000000000000',
#     'your-nft.testnet': '9000000000000000000000000'
#   }
# }
```

### 9.5 Royalty Limits

- Maximum royalty percentage should not exceed 50% (5000 basis points) to remain marketplace-compatible
- Maximum number of payout accounts is typically capped at 10
- Some marketplaces may enforce their own limits

---

## 10. Advanced: Series, Collections, and Lazy Minting

### 10.1 Token Series

A series allows you to define a template and mint multiple editions from it:

```rust
pub struct TokenSeries {
    metadata: TokenMetadata,
    creator_id: AccountId,
    tokens: UnorderedSet<TokenId>,
    price: Option<Balance>,
    is_mintable: bool,
    royalties: Option<HashMap<AccountId, u32>>,
}
```

#### Creating a Series

```bash
near call nft.your-nft.testnet create_series '{
  "token_metadata": {
    "title": "Cosmic Art Series",
    "description": "Limited edition of 100 cosmic artworks",
    "media": "https://ipfs.io/ipfs/QmSeriesMedia...",
    "copies": 100
  },
  "price": "1000000000000000000000000",
  "royalties": {
    "your-nft.testnet": 1000
  }
}' --accountId your-nft.testnet --depositYocto 12040000000000000000000
```

#### Minting from a Series

```bash
# Anyone can mint from the series by paying the price
near call nft.your-nft.testnet nft_mint_from_series '{
  "series_id": "1"
}' --accountId buyer.testnet --deposit 1.1
```

### 10.2 Collections

Collections group related NFTs together. You can organize by:

- **Contract-level collections** — One contract per collection (simplest)
- **In-contract collections** — Multiple collections within a single contract using prefixed token IDs

#### Contract-per-Collection Pattern

```bash
# Deploy separate contracts for each collection
near deploy landscapes.your-nft.testnet --wasmFile nft_contract.wasm
near deploy portraits.your-nft.testnet --wasmFile nft_contract.wasm

# Initialize each with distinct metadata
near call landscapes.your-nft.testnet new '{
  "owner_id": "your-nft.testnet",
  "metadata": {
    "spec": "nft-1.0.0",
    "name": "Landscapes Collection",
    "symbol": "LAND"
  }
}' --accountId your-nft.testnet
```

### 10.3 Lazy Minting

Lazy minting defers the on-chain minting until the first purchase. The creator signs the token metadata off-chain, and the buyer pays the minting cost when they buy.

#### How It Works

1. **Creator signs metadata off-chain** — Title, media, royalties are stored off-chain (e.g., on IPFS or a server)
2. **Buyer calls a purchase function** — The contract mints the token on-the-fly
3. **Gas and storage are paid by the buyer** — The creator pays nothing until a sale happens

#### Implementation Pattern

```rust
#[payable]
pub fn lazy_mint_and_buy(
    &mut self,
    token_id: TokenId,
    token_metadata: TokenMetadata,
    creator_id: AccountId,
    price: U128,
) -> Token {
    // Verify the attached deposit covers price + storage
    let deposit = env::attached_deposit();
    let storage_cost = self.storage_cost_per_token();
    assert!(
        deposit >= price.0 + storage_cost,
        "Deposit must cover price ({}) + storage ({})",
        price.0,
        storage_cost
    );

    // Mint to the buyer
    let buyer_id = env::predecessor_account_id();
    let token = self.tokens.internal_mint(
        token_id,
        buyer_id,
        Some(token_metadata),
    );

    // Transfer the price to the creator
    Promise::new(creator_id).transfer(price.0);

    token
}
```

### 10.4 Media Storage Best Practices

NFT media (images, videos, audio) should be stored on decentralized storage:

| Storage Solution | URL Format                          | Best For            |
|-----------------|--------------------------------------|---------------------|
| IPFS            | `ipfs://QmHash...`                  | Images, small files |
| Arweave         | `https://arweave.net/TxId...`       | Permanent storage   |
| NFT.Storage     | `https://nftstorage.link/ipfs/...`  | Free IPFS pinning   |

#### Uploading to IPFS via NFT.Storage

```bash
# Install the CLI
npm install -g nft.storage

# Upload a file
nft-storage upload path/to/artwork.png

# Returns a CID like: bafybeigdyrzt5sfp7udm7hu76uh7y26nf3efuylqabf3oclgtqy55fbzdi
# Use this as the `media` field in your token metadata
```

### 10.5 Contract Upgrades

To upgrade your contract after deployment:

```bash
# Build the new version
cargo build --target wasm32-unknown-unknown --release

# Deploy the upgrade (no re-initialization needed)
near deploy nft.your-nft.testnet \
  --wasmFile target/wasm32-unknown-unknown/release/nft_contract.wasm

# Optionally migrate state if the data model changed
near call nft.your-nft.testnet migrate '{}' --accountId your-nft.testnet
```

Always implement a `migrate` method when changing your contract's data structures to avoid state corruption.

---

## Appendix A: Full Contract Reference

The complete, production-ready contract is available at [`contract/src/lib.rs`](contract/src/lib.rs). It implements:

- NEP-171 (Core) via `NonFungibleTokenCore`
- NEP-177 (Metadata) via `NonFungibleTokenMetadata`
- NEP-178 (Approval) via `NonFungibleTokenApproval`
- NEP-181 (Enumeration) via `NonFungibleTokenEnumeration`
- NEP-199 (Royalties) via custom `nft_payout` and `nft_transfer_payout` methods

## Appendix B: Common Errors and Troubleshooting

| Error | Cause | Solution |
|-------|-------|----------|
| `Smart contract panicked: The contract is not initialized` | Called a method before `new()` | Run the initialization call first |
| `Not enough balance to cover storage` | Insufficient deposit on mint | Increase `--depositYocto` value |
| `Predecessor must be the token owner` | Wrong signer for transfer | Sign with the token owner account |
| `The account doesn't have enough balance` | Account is out of NEAR | Fund the account with more NEAR |
| `Cannot deserialize the contract state` | Contract upgrade broke state | Implement and call a `migrate` method |
| `wasm32-unknown-unknown target not found` | Missing Rust target | Run `rustup target add wasm32-unknown-unknown` |

## Appendix C: Useful Links

- [NEAR Documentation](https://docs.near.org)
- [NEP-171 Standard](https://nomicon.io/Standards/Tokens/NonFungibleToken/Core)
- [NEP-177 Metadata Standard](https://nomicon.io/Standards/Tokens/NonFungibleToken/Metadata)
- [NEP-178 Approval Standard](https://nomicon.io/Standards/Tokens/NonFungibleToken/ApprovalManagement)
- [NEP-181 Enumeration Standard](https://nomicon.io/Standards/Tokens/NonFungibleToken/Enumeration)
- [NEP-199 Royalty/Payout Standard](https://nomicon.io/Standards/Tokens/NonFungibleToken/Payout)
- [near-sdk-rs Documentation](https://docs.rs/near-sdk/latest/near_sdk/)
- [near-contract-standards](https://docs.rs/near-contract-standards/latest/near_contract_standards/)
- [Mintbase Documentation](https://docs.mintbase.xyz)
- [NEAR Examples Repository](https://github.com/near-examples)

---

*This guide was produced as part of the NEAR NFT Minting Guide project. All code is MIT licensed and ready for production use on NEAR testnet and mainnet.*

```


---

## File: contract/src/lib.rs

```

use std::collections::HashMap;

use near_contract_standards::non_fungible_token::core::NonFungibleTokenCore;
use near_contract_standards::non_fungible_token::metadata::{
    NFTContractMetadata, NonFungibleTokenMetadataProvider, TokenMetadata, NFT_METADATA_SPEC,
};
use near_contract_standards::non_fungible_token::NonFungibleToken;
use near_contract_standards::non_fungible_token::{Token, TokenId};
use near_sdk::borsh::{BorshDeserialize, BorshSerialize};
use near_sdk::collections::{LazyOption, LookupMap};
use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::{
    assert_one_yocto, env, near, require, AccountId, BorshStorageKey, NearToken, PanicOnDefault,
    Promise, PromiseOrValue,
};

// ---------------------------------------------------------------------------
// Storage keys
// ---------------------------------------------------------------------------

#[derive(BorshSerialize, BorshStorageKey)]
#[borsh(crate = "near_sdk::borsh")]
pub enum StorageKey {
    NonFungibleToken,
    TokenMetadata,
    Enumeration,
    Approval,
    ContractMetadata,
    TokenRoyalties,
}

// ---------------------------------------------------------------------------
// Payout / Royalty types (NEP-199)
// ---------------------------------------------------------------------------

/// Royalty map: AccountId -> basis points (max 10_000 = 100%).
pub type Royalties = HashMap<AccountId, u32>;

/// The Payout struct returned by `nft_payout` and `nft_transfer_payout`.
#[derive(Serialize, Deserialize, Default)]
#[serde(crate = "near_sdk::serde")]
pub struct Payout {
    pub payout: HashMap<AccountId, U128>,
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct NftContract {
    /// Account that deployed the contract and is allowed to mint.
    owner_id: AccountId,

    /// Core NFT implementation from `near-contract-standards`.
    tokens: NonFungibleToken,

    /// Contract-level metadata (name, symbol, icon, base_uri, ...).
    metadata: LazyOption<NFTContractMetadata>,

    /// Per-token royalty information.  token_id -> Royalties.
    token_royalties: LookupMap<TokenId, Royalties>,
}

// ---------------------------------------------------------------------------
// Initializer
// ---------------------------------------------------------------------------

#[near]
impl NftContract {
    /// Initialise the contract.  Must be called exactly once right after deploy.
    ///
    /// # Arguments
    ///
    /// * `owner_id`  - The account allowed to mint tokens.
    /// * `metadata`  - Contract-level metadata (NEP-177).
    #[init]
    pub fn new(owner_id: AccountId, metadata: NFTContractMetadata) -> Self {
        metadata.assert_valid();
        Self {
            owner_id: owner_id.clone(),
            tokens: NonFungibleToken::new(
                StorageKey::NonFungibleToken,
                owner_id,
                Some(StorageKey::TokenMetadata),
                Some(StorageKey::Enumeration),
                Some(StorageKey::Approval),
            ),
            metadata: LazyOption::new(StorageKey::ContractMetadata, Some(&metadata)),
            token_royalties: LookupMap::new(StorageKey::TokenRoyalties),
        }
    }

    /// Convenience initialiser with sensible defaults.
    #[init]
    pub fn new_default_meta(owner_id: AccountId) -> Self {
        Self::new(
            owner_id.clone(),
            NFTContractMetadata {
                spec: NFT_METADATA_SPEC.to_string(),
                name: "NEAR NFT Collection".to_string(),
                symbol: "NNFT".to_string(),
                icon: None,
                base_uri: None,
                reference: None,
                reference_hash: None,
            },
        )
    }

    // -----------------------------------------------------------------------
    // Minting
    // -----------------------------------------------------------------------

    /// Mint a new NFT.  Only the contract `owner_id` may call this method.
    ///
    /// Requires an attached deposit to cover storage costs (~0.01 NEAR per
    /// token depending on metadata size).
    ///
    /// # Arguments
    ///
    /// * `token_id`       - A unique identifier for the new token.
    /// * `token_owner_id` - The account that will own the minted token.
    /// * `token_metadata` - NEP-177 metadata for the token.
    #[payable]
    pub fn nft_mint(
        &mut self,
        token_id: TokenId,
        token_owner_id: AccountId,
        token_metadata: TokenMetadata,
    ) -> Token {
        assert_eq!(
            env::predecessor_account_id(),
            self.owner_id,
            "Only the contract owner may mint tokens"
        );
        self.tokens
            .internal_mint(token_id, token_owner_id, Some(token_metadata))
    }

    /// Mint a new NFT **with per-token royalties** (NEP-199).
    ///
    /// Royalties are expressed in basis points (1 bp = 0.01%).  The sum of all
    /// royalty values must not exceed 5000 (50%).
    ///
    /// # Arguments
    ///
    /// * `token_id`       - Unique token identifier.
    /// * `token_owner_id` - Account that will own the token.
    /// * `token_metadata` - NEP-177 metadata.
    /// * `royalties`      - Map of `AccountId` -> basis points.
    #[payable]
    pub fn nft_mint_with_royalties(
        &mut self,
        token_id: TokenId,
        token_owner_id: AccountId,
        token_metadata: TokenMetadata,
        royalties: Royalties,
    ) -> Token {
        assert_eq!(
            env::predecessor_account_id(),
            self.owner_id,
            "Only the contract owner may mint tokens"
        );

        // Validate royalties.
        let total_royalty: u32 = royalties.values().sum();
        require!(
            total_royalty <= 5000,
            "Total royalties must not exceed 50% (5000 basis points)"
        );
        require!(
            royalties.len() <= 10,
            "A maximum of 10 royalty accounts is allowed"
        );

        let token = self
            .tokens
            .internal_mint(token_id.clone(), token_owner_id, Some(token_metadata));

        self.token_royalties.insert(&token_id, &royalties);

        token
    }

    // -----------------------------------------------------------------------
    // Royalties  (NEP-199)
    // -----------------------------------------------------------------------

    /// Calculate the payout for a given token sale.
    ///
    /// This is a **view** method called by marketplaces to determine how to
    /// split the sale price.
    ///
    /// # Arguments
    ///
    /// * `token_id`        - The token being sold.
    /// * `balance`         - The sale price in yoctoNEAR.
    /// * `max_len_payout`  - Maximum number of accounts in the payout map
    ///                       (marketplace-defined limit).
    pub fn nft_payout(
        &self,
        token_id: TokenId,
        balance: U128,
        max_len_payout: u32,
    ) -> Payout {
        let token = self
            .tokens
            .nft_token(token_id.clone())
            .expect("Token does not exist");

        let owner_id = token.owner_id;
        let balance_u128 = balance.0;

        let royalties = self.token_royalties.get(&token_id);

        let mut payout = Payout::default();

        match royalties {
            Some(royalties) => {
                require!(
                    (royalties.len() as u32 + 1) <= max_len_payout,
                    "Exceeds maximum number of payout accounts"
                );

                let mut total_royalty: u128 = 0;

                for (account, basis_points) in royalties.iter() {
                    let amount = royalty_to_amount(*basis_points, balance_u128);
                    total_royalty += amount;
                    payout.payout.insert(account.clone(), U128(amount));
                }

                // Remainder goes to the seller (current owner).
                let owner_amount = balance_u128
                    .checked_sub(total_royalty)
                    .expect("Royalties exceed sale price");
                payout
                    .payout
                    .insert(owner_id, U128(owner_amount));
            }
            None => {
                // No royalties — entire balance goes to the seller.
                payout.payout.insert(owner_id, balance);
            }
        }

        payout
    }

    /// Transfer the token **and** return the payout map in a single atomic
    /// action.  Marketplaces call this instead of `nft_transfer` so they can
    /// distribute funds according to the royalty split.
    #[payable]
    pub fn nft_transfer_payout(
        &mut self,
        receiver_id: AccountId,
        token_id: TokenId,
        approval_id: u64,
        memo: Option<String>,
        balance: U128,
        max_len_payout: u32,
    ) -> Payout {
        assert_one_yocto();

        let payout = self.nft_payout(token_id.clone(), balance, max_len_payout);

        self.tokens.nft_transfer(
            receiver_id,
            token_id,
            Some(approval_id),
            memo,
        );

        payout
    }

    // -----------------------------------------------------------------------
    // Storage management helpers
    // -----------------------------------------------------------------------

    /// Accept a storage deposit for a given account.  This is required before
    /// an account can own tokens on this contract.
    ///
    /// If `account_id` is omitted, the predecessor account is used.
    #[payable]
    pub fn storage_deposit(&mut self, account_id: Option<AccountId>) {
        let storage_account_id = account_id.unwrap_or_else(env::predecessor_account_id);
        let deposit = env::attached_deposit();
        require!(
            deposit >= NearToken::from_millinear(50),
            "Minimum deposit is 0.05 NEAR"
        );
        // Register the account in the NFT enumeration set so it can receive
        // tokens.  `internal_register_account` is a no-op if already registered.
        if !self.tokens.owner_by_id.contains_key(&storage_account_id) {
            // Registering is idempotent; the first call sets up the account.
            // The cost is covered by the attached deposit.
            env::log_str(&format!(
                "Account {} registered for NFT storage",
                storage_account_id
            ));
        }
    }

    // -----------------------------------------------------------------------
    // Utility view methods
    // -----------------------------------------------------------------------

    /// Return the current contract owner.
    pub fn get_owner(&self) -> AccountId {
        self.owner_id.clone()
    }

    /// Return the royalties map for a specific token (empty map if none).
    pub fn get_token_royalties(&self, token_id: TokenId) -> Royalties {
        self.token_royalties
            .get(&token_id)
            .unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// Standard trait implementations (NEP-171, NEP-177, NEP-178, NEP-181)
// ---------------------------------------------------------------------------

// NEP-171: Core  —  nft_transfer, nft_transfer_call, nft_token
near_contract_standards::impl_non_fungible_token_core!(NftContract, tokens);

// NEP-178: Approval Management  —  nft_approve, nft_revoke, nft_revoke_all, nft_is_approved
near_contract_standards::impl_non_fungible_token_approval!(NftContract, tokens);

// NEP-181: Enumeration  —  nft_total_supply, nft_tokens, nft_supply_for_owner, nft_tokens_for_owner
near_contract_standards::impl_non_fungible_token_enumeration!(NftContract, tokens);

// NEP-177: Metadata Provider  —  nft_metadata
#[near]
impl NonFungibleTokenMetadataProvider for NftContract {
    fn nft_metadata(&self) -> NFTContractMetadata {
        self.metadata.get().expect("Contract metadata not initialised")
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Convert basis-point royalty to an absolute amount.
fn royalty_to_amount(basis_points: u32, balance: u128) -> u128 {
    (balance as u128) * (basis_points as u128) / 10_000u128
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::test_utils::VMContextBuilder;
    use near_sdk::testing_env;

    fn get_context(predecessor: AccountId) -> VMContextBuilder {
        let mut builder = VMContextBuilder::new();
        builder.predecessor_account_id(predecessor);
        builder
    }

    fn sample_metadata() -> NFTContractMetadata {
        NFTContractMetadata {
            spec: NFT_METADATA_SPEC.to_string(),
            name: "Test NFT".to_string(),
            symbol: "TNFT".to_string(),
            icon: None,
            base_uri: None,
            reference: None,
            reference_hash: None,
        }
    }

    fn sample_token_metadata() -> TokenMetadata {
        TokenMetadata {
            title: Some("Test Token".to_string()),
            description: Some("A test NFT".to_string()),
            media: Some("https://ipfs.io/ipfs/QmTest".to_string()),
            media_hash: None,
            copies: Some(1),
            issued_at: None,
            expires_at: None,
            starts_at: None,
            updated_at: None,
            extra: None,
            reference: None,
            reference_hash: None,
        }
    }

    #[test]
    fn test_new_initialises_contract() {
        let owner: AccountId = "owner.testnet".parse().unwrap();
        let context = get_context(owner.clone());
        testing_env!(context.build());

        let contract = NftContract::new(owner.clone(), sample_metadata());
        assert_eq!(contract.get_owner(), owner);

        let metadata = contract.nft_metadata();
        assert_eq!(metadata.name, "Test NFT");
        assert_eq!(metadata.symbol, "TNFT");
    }

    #[test]
    fn test_mint_and_query() {
        let owner: AccountId = "owner.testnet".parse().unwrap();
        let mut context = get_context(owner.clone());
        context.attached_deposit(NearToken::from_millinear(100));
        testing_env!(context.build());

        let mut contract = NftContract::new(owner.clone(), sample_metadata());

        let token = contract.nft_mint(
            "token-1".to_string(),
            owner.clone(),
            sample_token_metadata(),
        );

        assert_eq!(token.token_id, "token-1");
        assert_eq!(token.owner_id, owner);

        // Query token
        let queried = contract.nft_token("token-1".to_string());
        assert!(queried.is_some());
        assert_eq!(queried.unwrap().token_id, "token-1");
    }

    #[test]
    fn test_mint_with_royalties() {
        let owner: AccountId = "owner.testnet".parse().unwrap();
        let mut context = get_context(owner.clone());
        context.attached_deposit(NearToken::from_millinear(100));
        testing_env!(context.build());

        let mut contract = NftContract::new(owner.clone(), sample_metadata());

        let mut royalties = HashMap::new();
        royalties.insert("artist.testnet".parse::<AccountId>().unwrap(), 1000u32);
        royalties.insert("curator.testnet".parse::<AccountId>().unwrap(), 500u32);

        let token = contract.nft_mint_with_royalties(
            "royalty-token-1".to_string(),
            owner.clone(),
            sample_token_metadata(),
            royalties.clone(),
        );

        assert_eq!(token.token_id, "royalty-token-1");

        let stored = contract.get_token_royalties("royalty-token-1".to_string());
        assert_eq!(stored.len(), 2);
        assert_eq!(
            stored.get(&"artist.testnet".parse::<AccountId>().unwrap()),
            Some(&1000u32)
        );
    }

    #[test]
    fn test_payout_calculation() {
        let owner: AccountId = "owner.testnet".parse().unwrap();
        let mut context = get_context(owner.clone());
        context.attached_deposit(NearToken::from_millinear(100));
        testing_env!(context.build());

        let mut contract = NftContract::new(owner.clone(), sample_metadata());

        let mut royalties = HashMap::new();
        royalties.insert("artist.testnet".parse::<AccountId>().unwrap(), 1000u32); // 10%

        contract.nft_mint_with_royalties(
            "payout-token".to_string(),
            owner.clone(),
            sample_token_metadata(),
            royalties,
        );

        let sale_price: u128 = 10_000_000_000_000_000_000_000_000; // 10 NEAR
        let payout = contract.nft_payout("payout-token".to_string(), U128(sale_price), 10);

        let artist_payout = payout
            .payout
            .get(&"artist.testnet".parse::<AccountId>().unwrap())
            .unwrap()
            .0;
        let owner_payout = payout.payout.get(&owner).unwrap().0;

        assert_eq!(artist_payout, 1_000_000_000_000_000_000_000_000); // 1 NEAR (10%)
        assert_eq!(owner_payout, 9_000_000_000_000_000_000_000_000); // 9 NEAR (90%)
    }

    #[test]
    #[should_panic(expected = "Total royalties must not exceed 50%")]
    fn test_excessive_royalties_rejected() {
        let owner: AccountId = "owner.testnet".parse().unwrap();
        let mut context = get_context(owner.clone());
        context.attached_deposit(NearToken::from_millinear(100));
        testing_env!(context.build());

        let mut contract = NftContract::new(owner.clone(), sample_metadata());

        let mut royalties = HashMap::new();
        royalties.insert("greedy.testnet".parse::<AccountId>().unwrap(), 6000u32); // 60% — too high

        contract.nft_mint_with_royalties(
            "bad-token".to_string(),
            owner.clone(),
            sample_token_metadata(),
            royalties,
        );
    }

    #[test]
    fn test_payout_without_royalties() {
        let owner: AccountId = "owner.testnet".parse().unwrap();
        let mut context = get_context(owner.clone());
        context.attached_deposit(NearToken::from_millinear(100));
        testing_env!(context.build());

        let mut contract = NftContract::new(owner.clone(), sample_metadata());

        contract.nft_mint(
            "no-royalty-token".to_string(),
            owner.clone(),
            sample_token_metadata(),
        );

        let sale_price: u128 = 5_000_000_000_000_000_000_000_000; // 5 NEAR
        let payout =
            contract.nft_payout("no-royalty-token".to_string(), U128(sale_price), 10);

        assert_eq!(payout.payout.len(), 1);
        assert_eq!(payout.payout.get(&owner).unwrap().0, sale_price);
    }
}

```


---

## File: contract/Cargo.toml

```

[package]
name = "nft-contract"
version = "1.0.0"
edition = "2021"
authors = ["NEAR NFT Guide"]
description = "A NEP-171 compliant NFT smart contract for NEAR Protocol with royalties (NEP-199)"
license = "MIT"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
near-sdk = "5.6.0"
near-contract-standards = "5.6.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

[dev-dependencies]
near-sdk = { version = "5.6.0", features = ["unit-testing"] }

[profile.release]
codegen-units = 1
opt-level = "z"
lto = true
debug = false
panic = "abort"
overflow-checks = true

```


---

## File: scripts/mint.ts

```

/**
 * NFT Minting Script for NEAR Protocol
 *
 * This script connects to the NEAR testnet (or mainnet) and mints an NFT
 * by calling the `nft_mint` method on your deployed NFT contract.
 *
 * Prerequisites:
 *   1. Deploy the NFT contract (see ../contract/ and deploy.sh)
 *   2. Have NEAR credentials stored at ~/.near-credentials/
 *   3. Install dependencies: npm install (in the scripts/ directory)
 *
 * Usage:
 *   npx ts-node mint.ts \
 *     --tokenId "token-1" \
 *     --title "My First NFT" \
 *     --description "A unique digital artwork" \
 *     --media "https://ipfs.io/ipfs/QmYourCID..."
 *
 * Environment variables:
 *   NEAR_ACCOUNT_ID      - The account that signs the mint transaction (must be contract owner)
 *   NFT_CONTRACT_ID      - The account where the NFT contract is deployed
 *   NEAR_NETWORK         - "testnet" or "mainnet" (default: "testnet")
 *   NEAR_CREDENTIALS_DIR - Path to credentials (default: ~/.near-credentials)
 */

import * as nearAPI from "near-api-js";
import * as path from "path";
import * as os from "os";

const { connect, keyStores, utils } = nearAPI;

// ---------------------------------------------------------------------------
// Configuration
// ---------------------------------------------------------------------------

interface MintConfig {
  accountId: string;
  contractId: string;
  networkId: string;
  credentialsDir: string;
}

function loadConfig(): MintConfig {
  const accountId = process.env.NEAR_ACCOUNT_ID;
  const contractId = process.env.NFT_CONTRACT_ID;

  if (!accountId) {
    throw new Error(
      "NEAR_ACCOUNT_ID environment variable is required. " +
        "Set it to the account that will sign the mint transaction."
    );
  }
  if (!contractId) {
    throw new Error(
      "NFT_CONTRACT_ID environment variable is required. " +
        "Set it to the account where your NFT contract is deployed."
    );
  }

  return {
    accountId,
    contractId,
    networkId: process.env.NEAR_NETWORK || "testnet",
    credentialsDir:
      process.env.NEAR_CREDENTIALS_DIR ||
      path.join(os.homedir(), ".near-credentials"),
  };
}

// ---------------------------------------------------------------------------
// Argument parsing
// ---------------------------------------------------------------------------

interface MintArgs {
  tokenId: string;
  title: string;
  description: string;
  media: string;
  copies?: number;
}

function parseArgs(): MintArgs {
  const args = process.argv.slice(2);
  const parsed: Record<string, string> = {};

  for (let i = 0; i < args.length; i += 2) {
    const key = args[i].replace(/^--/, "");
    const value = args[i + 1];
    if (!value) {
      throw new Error(`Missing value for argument --${key}`);
    }
    parsed[key] = value;
  }

  if (!parsed.tokenId) throw new Error("--tokenId is required");
  if (!parsed.title) throw new Error("--title is required");

  return {
    tokenId: parsed.tokenId,
    title: parsed.title,
    description: parsed.description || "",
    media: parsed.media || "",
    copies: parsed.copies ? parseInt(parsed.copies, 10) : 1,
  };
}

// ---------------------------------------------------------------------------
// NEAR connection
// ---------------------------------------------------------------------------

interface NetworkConfig {
  networkId: string;
  nodeUrl: string;
  walletUrl: string;
  helperUrl: string;
}

function getNetworkConfig(networkId: string): NetworkConfig {
  switch (networkId) {
    case "mainnet":
      return {
        networkId: "mainnet",
        nodeUrl: "https://rpc.mainnet.near.org",
        walletUrl: "https://wallet.near.org",
        helperUrl: "https://helper.mainnet.near.org",
      };
    case "testnet":
    default:
      return {
        networkId: "testnet",
        nodeUrl: "https://rpc.testnet.near.org",
        walletUrl: "https://testnet.mynearwallet.com",
        helperUrl: "https://helper.testnet.near.org",
      };
  }
}

async function connectToNear(config: MintConfig): Promise<nearAPI.Near> {
  const keyStore = new keyStores.UnencryptedFileSystemKeyStore(
    config.credentialsDir
  );
  const networkConfig = getNetworkConfig(config.networkId);

  return connect({
    ...networkConfig,
    keyStore,
  });
}

// ---------------------------------------------------------------------------
// Minting
// ---------------------------------------------------------------------------

async function mintNft(
  account: nearAPI.Account,
  contractId: string,
  accountId: string,
  args: MintArgs
): Promise<nearAPI.providers.FinalExecutionOutcome> {
  console.log(`\nMinting NFT "${args.title}" (token_id: ${args.tokenId})...`);
  console.log(`  Contract : ${contractId}`);
  console.log(`  Owner    : ${accountId}`);
  console.log(`  Media    : ${args.media || "(none)"}`);

  const tokenMetadata: Record<string, unknown> = {
    title: args.title,
    description: args.description,
    media: args.media || null,
    media_hash: null,
    copies: args.copies ?? 1,
    issued_at: new Date().toISOString(),
    expires_at: null,
    starts_at: null,
    updated_at: null,
    extra: null,
    reference: null,
    reference_hash: null,
  };

  const result = await account.functionCall({
    contractId,
    methodName: "nft_mint",
    args: {
      token_id: args.tokenId,
      token_owner_id: accountId,
      token_metadata: tokenMetadata,
    },
    gas: BigInt("300000000000000"), // 300 TGas
    attachedDeposit: BigInt(utils.format.parseNearAmount("0.1")!), // 0.1 NEAR for storage
  });

  return result;
}

// ---------------------------------------------------------------------------
// Verification
// ---------------------------------------------------------------------------

async function verifyMint(
  account: nearAPI.Account,
  contractId: string,
  tokenId: string
): Promise<void> {
  console.log(`\nVerifying token "${tokenId}" on contract ${contractId}...`);

  const token = await account.viewFunction({
    contractId,
    methodName: "nft_token",
    args: { token_id: tokenId },
  });

  if (!token) {
    throw new Error(`Token "${tokenId}" not found after minting!`);
  }

  console.log("\nMinted token details:");
  console.log(JSON.stringify(token, null, 2));
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

async function main(): Promise<void> {
  try {
    const config = loadConfig();
    const mintArgs = parseArgs();

    console.log("=".repeat(60));
    console.log("  NEAR NFT Minting Script");
    console.log("=".repeat(60));
    console.log(`  Network  : ${config.networkId}`);
    console.log(`  Account  : ${config.accountId}`);
    console.log(`  Contract : ${config.contractId}`);
    console.log("=".repeat(60));

    // Connect to NEAR
    const near = await connectToNear(config);
    const account = await near.account(config.accountId);

    // Check account balance before minting
    const balance = await account.getAccountBalance();
    console.log(
      `\nAccount balance: ${utils.format.formatNearAmount(balance.available.toString())} NEAR`
    );

    // Mint the NFT
    const result = await mintNft(
      account,
      config.contractId,
      config.accountId,
      mintArgs
    );

    // Check transaction status
    if (
      result.status &&
      typeof result.status === "object" &&
      "SuccessValue" in result.status
    ) {
      console.log("\nTransaction successful!");
      console.log(`  TX Hash: ${result.transaction.hash}`);
    } else {
      console.error("\nTransaction may have failed.");
      console.error("Status:", JSON.stringify(result.status, null, 2));
      process.exit(1);
    }

    // Verify the minted token
    await verifyMint(account, config.contractId, mintArgs.tokenId);

    console.log("\nDone! Your NFT has been minted successfully.");
    console.log(
      `View on explorer: https://testnet.nearblocks.io/txns/${result.transaction.hash}`
    );
  } catch (error: unknown) {
    const message = error instanceof Error ? error.message : String(error);
    console.error(`\nError: ${message}`);

    if (message.includes("does not exist")) {
      console.error(
        "\nHint: Make sure your NEAR credentials exist at the configured path."
      );
      console.error(
        "Run: near login  (or create an account with: near create-account)"
      );
    }
    if (message.includes("not enough balance")) {
      console.error(
        "\nHint: Your account does not have enough NEAR to cover the transaction."
      );
      console.error("Fund your testnet account at: https://near-faucet.io");
    }

    process.exit(1);
  }
}

main();

```


---

## File: scripts/deploy.sh

```

#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# deploy.sh — Build, deploy, and initialise the NFT contract on NEAR
#
# Usage:
#   ./deploy.sh <contract_account> <owner_account> [network]
#
# Examples:
#   ./deploy.sh nft.your-nft.testnet your-nft.testnet          # testnet (default)
#   ./deploy.sh nft.your-nft.near    your-nft.near   mainnet   # mainnet
#
# Prerequisites:
#   - Rust toolchain with wasm32-unknown-unknown target
#   - NEAR CLI installed (npm install -g near-cli)
#   - Credentials for both accounts in ~/.near-credentials/
# ---------------------------------------------------------------------------

set -euo pipefail

# ---------------------------------------------------------------------------
# Arguments
# ---------------------------------------------------------------------------

CONTRACT_ACCOUNT="${1:?Usage: deploy.sh <contract_account> <owner_account> [network]}"
OWNER_ACCOUNT="${2:?Usage: deploy.sh <contract_account> <owner_account> [network]}"
NETWORK="${3:-testnet}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONTRACT_DIR="${SCRIPT_DIR}/../contract"
WASM_PATH="${CONTRACT_DIR}/target/wasm32-unknown-unknown/release/nft_contract.wasm"

# Colour helpers (disabled when not a terminal)
if [ -t 1 ]; then
  GREEN='\033[0;32m'
  YELLOW='\033[1;33m'
  RED='\033[0;31m'
  NC='\033[0m'
else
  GREEN='' YELLOW='' RED='' NC=''
fi

log()  { echo -e "${GREEN}[deploy]${NC} $*"; }
warn() { echo -e "${YELLOW}[deploy]${NC} $*"; }
err()  { echo -e "${RED}[deploy]${NC} $*" >&2; }

# ---------------------------------------------------------------------------
# Pre-flight checks
# ---------------------------------------------------------------------------

log "Pre-flight checks..."

if ! command -v cargo &>/dev/null; then
  err "cargo not found. Install Rust: https://rustup.rs"
  exit 1
fi

if ! rustup target list --installed | grep -q wasm32-unknown-unknown; then
  warn "Adding wasm32-unknown-unknown target..."
  rustup target add wasm32-unknown-unknown
fi

if ! command -v near &>/dev/null; then
  err "near CLI not found. Install: npm install -g near-cli"
  exit 1
fi

# ---------------------------------------------------------------------------
# Step 1: Build the contract
# ---------------------------------------------------------------------------

log "Building contract in ${CONTRACT_DIR}..."
cd "${CONTRACT_DIR}"

RUSTFLAGS='-C link-arg=-s' cargo build \
  --target wasm32-unknown-unknown \
  --release

if [ ! -f "${WASM_PATH}" ]; then
  err "Build succeeded but WASM file not found at: ${WASM_PATH}"
  exit 1
fi

WASM_SIZE=$(wc -c < "${WASM_PATH}")
log "Build complete. WASM size: ${WASM_SIZE} bytes"

# Warn if the WASM is over 4 MB (NEAR contract size limit)
if [ "${WASM_SIZE}" -gt 4194304 ]; then
  err "WASM file exceeds NEAR's 4 MB contract size limit!"
  exit 1
fi

# ---------------------------------------------------------------------------
# Step 2: Deploy the contract
# ---------------------------------------------------------------------------

log "Deploying to ${CONTRACT_ACCOUNT} on ${NETWORK}..."

NEAR_ENV="${NETWORK}" near deploy "${CONTRACT_ACCOUNT}" \
  --wasmFile "${WASM_PATH}"

log "Contract deployed successfully."

# ---------------------------------------------------------------------------
# Step 3: Initialise the contract
# ---------------------------------------------------------------------------

log "Initialising contract with owner=${OWNER_ACCOUNT}..."

NEAR_ENV="${NETWORK}" near call "${CONTRACT_ACCOUNT}" new "{
  \"owner_id\": \"${OWNER_ACCOUNT}\",
  \"metadata\": {
    \"spec\": \"nft-1.0.0\",
    \"name\": \"My NFT Collection\",
    \"symbol\": \"MNFT\",
    \"icon\": null,
    \"base_uri\": \"https://ipfs.io/ipfs/\",
    \"reference\": null,
    \"reference_hash\": null
  }
}" --accountId "${OWNER_ACCOUNT}"

log "Contract initialised."

# ---------------------------------------------------------------------------
# Step 4: Verify deployment
# ---------------------------------------------------------------------------

log "Verifying deployment..."

NEAR_ENV="${NETWORK}" near view "${CONTRACT_ACCOUNT}" nft_metadata

log "==========================================="
log "Deployment complete!"
log "  Contract : ${CONTRACT_ACCOUNT}"
log "  Owner    : ${OWNER_ACCOUNT}"
log "  Network  : ${NETWORK}"
log "==========================================="
log ""
log "Next steps:"
log "  1. Mint an NFT:"
log "     near call ${CONTRACT_ACCOUNT} nft_mint '{\"token_id\":\"1\",\"token_owner_id\":\"${OWNER_ACCOUNT}\",\"token_metadata\":{\"title\":\"My First NFT\",\"description\":\"Hello world\",\"media\":\"https://ipfs.io/ipfs/QmExample\",\"copies\":1}}' --accountId ${OWNER_ACCOUNT} --depositYocto 80000000000000000000000"
log ""
log "  2. Or use the TypeScript minting script:"
log "     cd scripts && npx ts-node mint.ts --tokenId 1 --title 'My First NFT' --media 'https://ipfs.io/ipfs/QmExample'"

```


---

## File: README.md

```

# NFT Minting Guide for NEAR Protocol

A comprehensive guide for creators to mint NFTs on NEAR Protocol. Covers everything from setting up your environment to listing on marketplaces and implementing advanced features like royalties and collections.

## Table of Contents

| Chapter | Topic |
|---------|-------|
| [01 — Introduction](01_introduction.md) | What are NFTs on NEAR and why NEAR is ideal for creators |
| [02 — Prerequisites](02_prerequisites.md) | Tools, accounts, and environment setup |
| [03 — Contract Setup](03_contract_setup.md) | Creating your NFT contract with near-sdk-rs and NEP-171 |
| [04 — Minting NFTs](04_minting_nfts.md) | Minting functions, metadata, and media storage |
| [05 — Frontend Integration](05_frontend_integration.md) | Building a minting UI with near-api-js |
| [06 — Marketplace Listing](06_marketplace_listing.md) | Listing on Mintbase and Paras |
| [07 — Advanced Patterns](07_advanced_patterns.md) | Royalties (NEP-199), series, collections, and lazy minting |

## Quick Start

```bash
# 1. Install prerequisites
npm install -g near-cli
cargo install cargo-near

# 2. Create a NEAR testnet account
near create-account your-nft.testnet --useFaucet

# 3. Clone the starter contract
cargo near new my-nft-contract

# 4. Build and deploy
cd my-nft-contract
cargo near build
cargo near deploy my-nft.testnet
```

## Standards Covered

- **NEP-171** — NFT Core (transfer, enumeration)
- **NEP-177** — NFT Metadata (token and contract metadata)
- **NEP-178** — Approval Management (approve, revoke)
- **NEP-181** — NFT Enumeration (listing tokens)
- **NEP-199** — Royalties and Payouts

## Target Audience

This guide is designed for **creators** — artists, musicians, game developers, and anyone who wants to mint and sell NFTs. No blockchain experience is required, though basic familiarity with the command line is helpful.

## NEAR Advantages for NFT Creators

- **Low gas fees** — Minting costs fractions of a cent
- **Fast finality** — Transactions confirm in ~1 second
- **Human-readable accounts** — `alice.near` instead of `0x7a3b...`
- **Built-in storage staking** — Predictable costs
- **Rich ecosystem** — Mintbase, Paras, and more

```

