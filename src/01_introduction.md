# Chapter 1: Introduction to NFTs on NEAR Protocol

## What Are NFTs?

Non-Fungible Tokens (NFTs) are unique digital assets stored on a blockchain. Unlike fungible tokens (where one token is identical to another), each NFT has a distinct identity and can represent:

- **Digital art** — Illustrations, generative art, photography
- **Music** — Songs, albums, stems, royalty shares
- **Gaming assets** — Characters, items, land parcels
- **Collectibles** — Trading cards, membership passes
- **Real-world assets** — Event tickets, certificates, deeds

On NEAR Protocol, NFTs follow the **NEP-171** standard, which defines how tokens are minted, transferred, and enumerated.

## Why NEAR Protocol for NFTs?

### 1. Extremely Low Costs

Minting an NFT on NEAR costs approximately **0.01 NEAR** (~$0.05 at typical prices) in storage costs, plus negligible gas fees. Compare this to Ethereum where gas fees alone can be $5–$50+.

### 2. One-Second Finality

NEAR transactions reach finality in approximately 1–2 seconds. Your buyers don't wait minutes for confirmations.

### 3. Human-Readable Account Names

Instead of `0x7a3bE5...`, NEAR users have accounts like `alice.near` or `my-nft-store.near`. This makes it easy for creators to brand their contract addresses.

### 4. Sharded and Scalable

NEAR uses a sharded architecture (Nightshade) that scales horizontally. Even during peak demand, transaction costs remain predictable and low.

### 5. Rich NFT Ecosystem

NEAR has established NFT marketplaces and tools:

| Platform | Description |
|----------|-------------|
| [Mintbase](https://mintbase.xyz) | Full-featured NFT marketplace with no-code minting |
| [Paras](https://paras.id) | Digital art marketplace focused on trading cards |
| [Few and Far](https://fewandfar.xyz) | Curated NFT marketplace |

### 6. Built-in Royalties

The NEP-199 standard provides on-chain royalty enforcement. When your NFT resells, you automatically receive your royalty percentage — no middleman required.

## How NFTs Work on NEAR

### The NFT Contract

An NFT on NEAR lives inside a **smart contract** — a program deployed to a specific account on the blockchain. The contract manages:

- **Token registry** — Which tokens exist and who owns them
- **Metadata** — Title, description, media URL for each token
- **Transfers** — Moving tokens between accounts
- **Approvals** — Allowing marketplaces to transfer on your behalf
- **Royalties** — Defining payout splits on secondary sales

### Token Lifecycle

```
Creator deploys contract → Creator calls nft_mint() → Token exists on-chain
                                                           ↓
Buyer purchases on marketplace ← Token listed on marketplace ← Creator lists token
                                                           ↓
                                          Secondary sales trigger royalty payouts
```

### Storage Model

NEAR uses a **storage staking** model. When you mint an NFT, you deposit NEAR to cover the on-chain storage cost. This deposit is refundable if the token is later burned (deleted). Typical storage cost per token is **0.01–0.02 NEAR** depending on metadata size.

## What You'll Build in This Guide

By the end of this guide, you will:

1. **Deploy an NFT smart contract** using Rust and near-sdk
2. **Mint NFTs** with metadata and media files
3. **Build a web frontend** for minting using near-api-js
4. **List your NFTs** on Mintbase and Paras
5. **Implement royalties** so you earn on every resale
6. **Create collections and series** for organized drops

## Prerequisites Overview

You don't need blockchain experience to follow this guide. You should be comfortable with:

- Using a terminal/command line
- Basic file editing
- (For Chapter 3) Basic Rust syntax — we'll explain everything as we go
- (For Chapter 5) Basic JavaScript/React — for the frontend

Let's get started by setting up your development environment in the next chapter.

---

**Next:** [Chapter 2 — Prerequisites](02_prerequisites.md)
