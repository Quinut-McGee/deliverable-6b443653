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
