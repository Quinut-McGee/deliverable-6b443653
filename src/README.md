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
