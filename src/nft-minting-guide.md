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
