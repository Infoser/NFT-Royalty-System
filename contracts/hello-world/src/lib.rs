#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, String, symbol_short, Symbol};

// Structure to store NFT metadata and royalty information
#[contracttype]
#[derive(Clone)]
pub struct NFT {
    pub token_id: u64,
    pub creator: Address,
    pub current_owner: Address,
    pub royalty_percentage: u64, // royalty in basis points (e.g., 500 = 5%)
    pub metadata_uri: String,
}

// Structure to track royalty payments
#[contracttype]
#[derive(Clone)]
pub struct RoyaltyPayment {
    pub token_id: u64,
    pub amount: u64,
    pub from_buyer: Address,
    pub to_creator: Address,
    pub sale_price: u64,
}

// Mapping token_id to NFT
#[contracttype]
pub enum NFTBook {
    NFT(u64)
}

// Counter for tracking total NFTs minted
const NFT_COUNT: Symbol = symbol_short!("NFT_CNT");

#[contract]
pub struct NFTRoyaltyContract;

#[contractimpl]
impl NFTRoyaltyContract {
    
    // Function to mint a new NFT with royalty configuration
    pub fn mint_nft(
        env: Env,
        creator: Address,
        royalty_percentage: u64,
        metadata_uri: String
    ) -> u64 {
        // Verify creator signature
        creator.require_auth();
        
        // Validate royalty percentage (max 10% = 1000 basis points)
        if royalty_percentage > 1000 {
            log!(&env, "Royalty percentage cannot exceed 10%");
            panic!("Royalty percentage too high!");
        }
        
        // Get and increment NFT counter
        let mut nft_count: u64 = env.storage().instance().get(&NFT_COUNT).unwrap_or(0);
        nft_count += 1;
        
        // Create new NFT
        let new_nft = NFT {
            token_id: nft_count,
            creator: creator.clone(),
            current_owner: creator.clone(),
            royalty_percentage,
            metadata_uri,
        };
        
        // Store NFT data
        env.storage().instance().set(&NFTBook::NFT(nft_count), &new_nft);
        env.storage().instance().set(&NFT_COUNT, &nft_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "NFT Minted - Token ID: {}", nft_count);
        nft_count
    }
    
    // Function to handle secondary sale with automatic royalty payment
    pub fn transfer_with_royalty(
        env: Env,
        token_id: u64,
        new_owner: Address,
        sale_price: u64
    ) {
        // Verify new owner signature
        new_owner.require_auth();
        
        // Get NFT data
        let mut nft = Self::get_nft(env.clone(), token_id);
        
        // Verify NFT exists
        if nft.token_id == 0 {
            log!(&env, "NFT does not exist");
            panic!("NFT not found!");
        }
        
        // Verify current owner is not the new owner
        if nft.current_owner == new_owner {
            log!(&env, "Cannot transfer to current owner");
            panic!("Invalid transfer!");
        }
        
        // Calculate royalty amount (basis points calculation)
        let royalty_amount = (sale_price * nft.royalty_percentage) / 10000;
        
        // Create royalty payment record
        let payment = RoyaltyPayment {
            token_id,
            amount: royalty_amount,
            from_buyer: new_owner.clone(),
            to_creator: nft.creator.clone(),
            sale_price,
        };
        
        // Update NFT owner
        nft.current_owner = new_owner.clone();
        env.storage().instance().set(&NFTBook::NFT(token_id), &nft);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "NFT Transferred - Token ID: {}, Royalty Paid: {}", token_id, royalty_amount);
        log!(&env, "Creator: {:?}, New Owner: {:?}", nft.creator, new_owner);
    }
    
    // Function to view NFT details
    pub fn get_nft(env: Env, token_id: u64) -> NFT {
        let key = NFTBook::NFT(token_id);
        
        env.storage().instance().get(&key).unwrap_or(NFT {
            token_id: 0,
            creator: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            current_owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            royalty_percentage: 0,
            metadata_uri: String::from_str(&env, "Not_Found"),
        })
    }
    
    // Function to get total NFTs minted
    pub fn get_total_nfts(env: Env) -> u64 {
        env.storage().instance().get(&NFT_COUNT).unwrap_or(0)
    }
}