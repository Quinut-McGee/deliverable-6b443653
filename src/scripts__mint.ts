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
