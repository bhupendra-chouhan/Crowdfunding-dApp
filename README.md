# Crowdfunding dApp

## Project Title
**Decentralized Crowdfunding Platform with Milestone-Based Fund Releases**

## Project Description
A blockchain-based crowdfunding platform built on Stellar using Soroban smart contracts. This decentralized application (dApp) enables project creators to raise funds transparently while providing contributors with security through milestone-based fund releases. The platform ensures that funds are released incrementally as the project achieves predefined milestones, protecting both creators and backers.

The smart contract manages campaign creation, contribution tracking, and automated milestone-based fund distribution. All transactions are recorded on the Stellar blockchain, ensuring transparency, immutability, and trust between project creators and contributors.

## Project Vision
Our vision is to revolutionize crowdfunding by eliminating intermediaries and creating a trustless, transparent ecosystem where:
- **Project creators** can raise funds globally without geographical barriers or excessive platform fees
- **Contributors** have full transparency and control over how their funds are utilized
- **Milestone-based releases** ensure accountability and reduce the risk of project abandonment
- **Smart contracts** automate fund distribution, eliminating manual processes and potential disputes

We aim to democratize access to funding for innovative projects while protecting contributors through blockchain technology and programmable trust mechanisms.

## Key Features

### 1. **Campaign Creation**
- Project creators can launch crowdfunding campaigns with customizable parameters
- Define campaign title, description, funding goal, and number of milestones
- Campaigns are assigned unique IDs for easy tracking and management
- Creator authentication ensures only legitimate users can create campaigns

### 2. **Secure Contributions**
- Contributors can fund campaigns transparently on the blockchain
- All contributions are tracked with contributor addresses and timestamps
- Real-time tracking of raised amounts against funding goals
- Contributor authentication prevents fraudulent transactions

### 3. **Milestone-Based Fund Releases**
- Funds are released incrementally as project milestones are achieved
- Only campaign creators can trigger milestone releases
- Requires funding goal to be met before milestone releases
- Automatic campaign closure after all milestones are released

### 4. **Platform Statistics**
- Track total number of campaigns created on the platform
- Monitor active campaigns currently accepting contributions
- View total funds raised across all campaigns
- Comprehensive analytics for platform transparency

### 5. **Campaign Status Management**
- Active/inactive status tracking for each campaign
- Automatic status updates based on milestone completions
- Prevent contributions to inactive campaigns
- Clear campaign lifecycle management

## Future Scope

### Short-term Enhancements
1. **Refund Mechanism**: Implement automatic refunds if campaigns fail to reach their funding goals within a specified timeframe
2. **Contributor Voting**: Allow contributors to vote on milestone completion before funds are released
3. **Multi-token Support**: Enable campaigns to accept multiple cryptocurrencies and tokens
4. **Campaign Categories**: Add categorization for easier discovery (Technology, Art, Social, etc.)

### Mid-term Developments
1. **NFT Rewards**: Issue NFTs to contributors as proof of support and potential rewards
2. **Reputation System**: Build creator and contributor reputation scores based on campaign history
3. **Escrow Integration**: Implement third-party escrow services for high-value campaigns
4. **Time-locked Milestones**: Add automatic milestone releases based on time intervals
5. **Campaign Updates**: Allow creators to post updates and progress reports on-chain

### Long-term Vision
1. **Cross-chain Compatibility**: Enable crowdfunding across multiple blockchain networks
2. **DAO Governance**: Transition platform governance to a decentralized autonomous organization
3. **AI-powered Fraud Detection**: Implement machine learning to identify suspicious campaigns
4. **Decentralized Identity**: Integrate DID systems for enhanced creator verification
5. **Secondary Market**: Create a marketplace for trading campaign contribution tokens
6. **Mobile Application**: Develop native mobile apps for iOS and Android
7. **Social Features**: Add campaign sharing, commenting, and community building features
8. **Analytics Dashboard**: Provide comprehensive analytics for creators and platform insights

---

### Technical Stack
- **Blockchain**: Stellar Network
- **Smart Contracts**: Soroban SDK (Rust)
- **Storage**: On-chain contract storage with TTL management
- **Authentication**: Address-based authentication and authorization

### Getting Started
```bash
# Build the contract
soroban contract build

# Deploy to testnet
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/crowdfunding.wasm --network testnet

# Invoke contract functions
soroban contract invoke --id <CONTRACT_ID> --network testnet -- create_campaign --creator <ADDRESS> --title "My Project" --description "Description" --goal_amount 10000 --milestone_count 3
```

### Contributing
We welcome contributions from the community! Please feel free to submit issues, feature requests, or pull requests to help improve the platform.

### License
This project is open-source and available under the MIT License.

---

## Contract Details
CARRHICRDRYRRS4TQBUBENAGV72CL6C6QXH4HUBWJSZNE6NGIGYEZSZ2
![alt text](image.png)
