# NFT Royalty System

## Project Title
**NFT Royalty System - Automated Creator Compensation on Stellar Blockchain**

## Project Description
The NFT Royalty System is a smart contract built on the Stellar blockchain using Soroban SDK that enables the creation and management of Non-Fungible Tokens (NFTs) with built-in automatic royalty payments. This system ensures that original creators receive fair compensation whenever their NFTs are sold on secondary markets. 

The contract allows creators to mint NFTs with customizable royalty percentages (up to 10%) and automatically calculates and tracks royalty payments during every secondary sale transaction. This eliminates the need for manual royalty distribution and provides transparency for all parties involved in the NFT ecosystem.

## Project Vision
Our vision is to empower digital artists, creators, and innovators by ensuring they continue to benefit from their work long after the initial sale. The NFT Royalty System aims to:

- **Democratize Creator Compensation**: Provide a fair and transparent mechanism where creators automatically receive royalties from secondary sales
- **Build Trust in Digital Ownership**: Create a reliable, blockchain-based system that guarantees royalty payments without intermediaries
- **Foster Creative Economy**: Enable creators to focus on their craft while the blockchain handles payment distribution
- **Establish Industry Standards**: Set a precedent for ethical NFT trading practices on the Stellar network
- **Promote Long-term Value**: Align the interests of creators and collectors by ensuring ongoing creator participation in market success

## Key Features

### 1. **NFT Minting with Royalty Configuration**
   - Creators can mint NFTs with customizable royalty percentages (0-10%)
   - Each NFT includes creator address, metadata URI, and ownership tracking
   - Unique token IDs for each minted NFT
   - Validation to prevent excessive royalty percentages

### 2. **Automatic Royalty Calculation**
   - Smart contract automatically calculates royalty amounts using basis points (1% = 100 basis points)
   - Transparent calculation visible on-chain
   - No manual intervention required for royalty distribution

### 3. **Secondary Sale Transfer Function**
   - Secure ownership transfer mechanism with authentication
   - Automatic royalty payment tracking during each transfer
   - Prevention of invalid transfers (e.g., transferring to current owner)
   - Comprehensive logging of all transactions

### 4. **NFT Query Functions**
   - View complete NFT details including creator, owner, and royalty information
   - Track total number of NFTs minted on the platform
   - Transparent access to all NFT metadata

### 5. **Security & Authentication**
   - Address authentication using Soroban's `require_auth()`
   - Immutable creator address ensures original creators always receive royalties
   - TTL (Time To Live) management for persistent storage

## Future Scope

### Phase 1: Enhanced Features
- **Batch Minting**: Allow creators to mint multiple NFTs in a single transaction
- **Royalty Splits**: Enable multiple beneficiaries to share royalty payments (e.g., collaborations)
- **Dynamic Royalties**: Implement time-based or volume-based royalty adjustments
- **NFT Collections**: Support for creating and managing NFT collections with shared attributes

### Phase 2: Marketplace Integration
- **Built-in Marketplace**: Develop a decentralized marketplace directly integrated with the smart contract
- **Auction Mechanisms**: Add support for Dutch auctions, English auctions, and sealed-bid auctions
- **Offer System**: Allow collectors to make offers on NFTs not currently listed for sale
- **Price Discovery**: Implement price history tracking and analytics

### Phase 3: Advanced Functionality
- **Fractional Ownership**: Enable multiple parties to own portions of high-value NFTs
- **NFT Lending/Renting**: Allow temporary transfer of NFT utility without ownership change
- **Governance Rights**: Implement voting mechanisms for NFT holders
- **Cross-chain Bridges**: Enable NFT transfers and royalty tracking across different blockchains

### Phase 4: Creator Tools & Analytics
- **Creator Dashboard**: Provide analytics on NFT performance, sales history, and royalty earnings
- **Rarity Calculator**: Automatic rarity scoring for NFTs within collections
- **Metadata Standards**: Support for multiple metadata standards (IPFS, Arweave, etc.)
- **Verification System**: Creator verification and authentication system

### Phase 5: Ecosystem Expansion
- **Gaming Integration**: Adapt the contract for in-game asset trading with royalties
- **Music & Media NFTs**: Specialized support for audio and video NFT royalties
- **Real-world Asset Tokenization**: Extend functionality to tokenized physical assets
- **DAO Integration**: Community governance for platform parameters and upgrades

### Technical Improvements
- **Gas Optimization**: Continuous optimization for lower transaction costs
- **Scalability Enhancements**: Layer-2 solutions for high-volume trading
- **Security Audits**: Regular third-party security audits and bug bounty programs
- **Mobile SDK**: Native mobile application support for easier integration

---

## Getting Started

### Prerequisites
- Rust and Cargo installed
- Soroban CLI tools
- Stellar account for testing

### Installation
```bash
# Clone the repository
git clone <repository-url>

# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Deploy to Stellar testnet
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/nft_royalty.wasm
```

### Usage Example
```bash
# Mint a new NFT with 5% royalty
soroban contract invoke --id <CONTRACT_ID> --fn mint_nft \
  --arg <CREATOR_ADDRESS> --arg 500 --arg "ipfs://metadata-uri"

# Transfer NFT with automatic royalty
soroban contract invoke --id <CONTRACT_ID> --fn transfer_with_royalty \
  --arg 1 --arg <NEW_OWNER_ADDRESS> --arg 1000000
```

## Contributing
We welcome contributions! Please see our contributing guidelines for more information.

## License
This project is licensed under the MIT License.

## Contact
For questions, suggestions, or collaborations, please reach out to our development team.

## Contract Details
CB67OKNRRBYVBN3MEH526YV7GC33EBF6DDIUD62OP6YT2AL2VCHJITXH
![alt text](image.png)

---

**Built with ❤️ on Stellar using Soroban SDK**