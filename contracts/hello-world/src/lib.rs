#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Structure to store campaign details
#[contracttype]
#[derive(Clone)]
pub struct Campaign {
    pub campaign_id: u64,
    pub creator: Address,
    pub title: String,
    pub description: String,
    pub goal_amount: u64,
    pub raised_amount: u64,
    pub milestone_count: u64,
    pub released_milestones: u64,
    pub is_active: bool,
    pub created_at: u64,
}

// Structure to track individual contributions
#[contracttype]
#[derive(Clone)]
pub struct Contribution {
    pub contributor: Address,
    pub campaign_id: u64,
    pub amount: u64,
    pub timestamp: u64,
}

// Mapping for campaigns
#[contracttype]
pub enum Campaigns {
    Campaign(u64),
}

// Counter for campaign IDs
const CAMPAIGN_COUNT: Symbol = symbol_short!("C_COUNT");

// Structure to track overall platform statistics
#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_campaigns: u64,
    pub active_campaigns: u64,
    pub total_funds_raised: u64,
}

const PLATFORM_STATS: Symbol = symbol_short!("P_STATS");

#[contract]
pub struct CrowdfundingContract;

#[contractimpl]
impl CrowdfundingContract {
    /// Creates a new crowdfunding campaign
    pub fn create_campaign(
        env: Env,
        creator: Address,
        title: String,
        description: String,
        goal_amount: u64,
        milestone_count: u64,
    ) -> u64 {
        // Verify the creator
        creator.require_auth();

        // Get and increment campaign counter
        let mut campaign_count: u64 = env.storage().instance().get(&CAMPAIGN_COUNT).unwrap_or(0);
        campaign_count += 1;

        let timestamp = env.ledger().timestamp();

        // Create new campaign
        let campaign = Campaign {
            campaign_id: campaign_count,
            creator: creator.clone(),
            title,
            description,
            goal_amount,
            raised_amount: 0,
            milestone_count,
            released_milestones: 0,
            is_active: true,
            created_at: timestamp,
        };

        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_campaigns += 1;
        stats.active_campaigns += 1;

        // Store campaign and stats
        env.storage()
            .instance()
            .set(&Campaigns::Campaign(campaign_count), &campaign);
        env.storage()
            .instance()
            .set(&CAMPAIGN_COUNT, &campaign_count);
        env.storage().instance().set(&PLATFORM_STATS, &stats);

        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Campaign created with ID: {}", campaign_count);
        campaign_count
    }

    /// Allows users to contribute to a campaign
    pub fn contribute(env: Env, contributor: Address, campaign_id: u64, amount: u64) {
        // Verify the contributor
        contributor.require_auth();

        // Get campaign
        let mut campaign = Self::get_campaign(env.clone(), campaign_id);

        // Validate campaign is active
        if !campaign.is_active {
            log!(&env, "Campaign is not active");
            panic!("Campaign is not active");
        }

        // Update campaign raised amount
        campaign.raised_amount += amount;

        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_funds_raised += amount;

        // Store updated data
        env.storage()
            .instance()
            .set(&Campaigns::Campaign(campaign_id), &campaign);
        env.storage().instance().set(&PLATFORM_STATS, &stats);

        env.storage().instance().extend_ttl(5000, 5000);

        log!(
            &env,
            "Contribution of {} received for campaign {}",
            amount,
            campaign_id
        );
    }

    /// Releases funds for the next milestone (creator only)
    pub fn release_milestone(env: Env, creator: Address, campaign_id: u64) {
        // Verify the creator
        creator.require_auth();

        // Get campaign
        let mut campaign = Self::get_campaign(env.clone(), campaign_id);

        // Validate creator
        if campaign.creator != creator {
            log!(&env, "Only campaign creator can release milestones");
            panic!("Unauthorized");
        }

        // Check if there are milestones left to release
        if campaign.released_milestones >= campaign.milestone_count {
            log!(&env, "All milestones already released");
            panic!("All milestones released");
        }

        // Check if goal is reached
        if campaign.raised_amount < campaign.goal_amount {
            log!(&env, "Goal not reached yet");
            panic!("Goal not reached");
        }

        // Release next milestone
        campaign.released_milestones += 1;

        // If all milestones released, mark campaign as inactive
        if campaign.released_milestones >= campaign.milestone_count {
            campaign.is_active = false;

            let mut stats = Self::get_platform_stats(env.clone());
            stats.active_campaigns -= 1;
            env.storage().instance().set(&PLATFORM_STATS, &stats);
        }

        env.storage()
            .instance()
            .set(&Campaigns::Campaign(campaign_id), &campaign);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(
            &env,
            "Milestone {} released for campaign {}",
            campaign.released_milestones,
            campaign_id
        );
    }

    /// View campaign details by ID
    pub fn get_campaign(env: Env, campaign_id: u64) -> Campaign {
        env.storage()
            .instance()
            .get(&Campaigns::Campaign(campaign_id))
            .unwrap_or(Campaign {
                campaign_id: 0,
                creator: Address::from_string(&String::from_str(
                    &env,
                    "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
                )),
                title: String::from_str(&env, "Not_Found"),
                description: String::from_str(&env, "Not_Found"),
                goal_amount: 0,
                raised_amount: 0,
                milestone_count: 0,
                released_milestones: 0,
                is_active: false,
                created_at: 0,
            })
    }

    /// View platform statistics
    pub fn get_platform_stats(env: Env) -> PlatformStats {
        env.storage()
            .instance()
            .get(&PLATFORM_STATS)
            .unwrap_or(PlatformStats {
                total_campaigns: 0,
                active_campaigns: 0,
                total_funds_raised: 0,
            })
    }
}
