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
