//! Typed contract events for the OrbitChain campaign contract.
//!
//! Every event is declared with `#[contractevent]` so the topic schema and
//! payload layout are generated from the struct definition and exposed in the
//! contract spec. The helper functions below keep call sites concise while
//! publishing the typed event structs.

use soroban_sdk::{contractevent, contracttype, Address, BytesN, Env, String};

use crate::types::{AssetInfo, CampaignStatus};

/// Emitted once when the campaign is successfully initialized.
#[contractevent(topics = ["campaign", "initialized"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CampaignInitialized {
    pub creator: Address,
    pub goal_amount: i128,
    pub end_time: u64,
    pub asset_count: u32,
    pub milestone_count: u32,
    pub created_at_ledger: u32,
}

/// Emitted after every successful donation.
#[contractevent(topics = ["donation_received"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DonationReceived {
    #[topic]
    pub contract_address: Address,
    pub donor: Address,
    pub amount: i128,
    pub asset_code: String,
    pub raised_total: i128,
    pub timestamp: u64,
}

/// Emitted once per milestone when its target is first reached.
#[contractevent(topics = ["milestone_unlocked"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneUnlocked {
    #[topic]
    pub contract_address: Address,
    pub milestone_index: u32,
    pub target_amount: i128,
    pub raised_total: i128,
}

/// Emitted when the campaign deadline is extended by the creator.
#[contractevent(topics = ["campaign", "deadline_extended"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeadlineExtended {
    pub creator: Address,
    pub old_deadline: u64,
    pub new_deadline: u64,
}

/// Emitted when the campaign is cancelled by the creator.
#[contractevent(
    topics = ["campaign", "campaign_cancelled"],
    data_format = "single-value"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CampaignCancelled {
    pub creator: Address,
}

/// Emitted when the campaign ends.
#[contractevent(
    topics = ["campaign", "campaign_ended"],
    data_format = "single-value"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CampaignEnded;

/// Emitted when milestone funds are released to the recipient.
#[contractevent(topics = ["milestone_released"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneReleased {
    #[topic]
    pub contract_address: Address,
    pub milestone_index: u32,
    pub amount: i128,
    pub asset_code: String,
    pub recipient: Address,
    pub timestamp: u64,
}

/// Issue #246 – Emitted when the contract is upgraded by the admin.
#[contractevent(topics = ["campaign", "contract_upgraded"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractUpgraded {
    pub admin: Address,
    pub new_wasm_hash: BytesN<32>,
    pub timestamp: u64,
}

/// Issue #246 – Emitted when the contract is frozen by the admin.
#[contractevent(topics = ["campaign", "contract_frozen"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractFrozen {
    pub admin: Address,
    pub timestamp: u64,
}

/// Issue #246 – Emitted when the contract is unfrozen by the admin.
#[contractevent(topics = ["campaign", "contract_unfrozen"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractUnfrozen {
    pub admin: Address,
    pub timestamp: u64,
}

/// Issue #90 – Emitted when an asset is blocked by the admin.
#[contractevent(topics = ["campaign", "asset_blocked"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssetBlocked {
    pub admin: Address,
    pub asset: Address,
    pub timestamp: u64,
}

/// Issue #90 – Emitted when an asset is unblocked by the admin.
#[contractevent(topics = ["campaign", "asset_unblocked"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssetUnblocked {
    pub admin: Address,
    pub asset: Address,
    pub timestamp: u64,
}

/// Emitted when the campaign's raised amount reaches or exceeds the goal.
#[contractevent(
    topics = ["campaign", "campaign_goal_reached"],
    data_format = "single-value"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CampaignGoalReached {
    pub raised_amount: i128,
}

/// Emitted once per asset when a donor's pro-rata refund is transferred.
#[contractevent(topics = ["campaign", "asset_refund"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssetRefund {
    pub donor: Address,
    pub asset_address: Address,
    pub refund_amount: i128,
}

/// Emitted when a donor successfully claims a refund.
#[contractevent(topics = ["campaign", "refund_claimed"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefundClaimed {
    pub donor: Address,
    pub total_donated: i128,
}

/// Emitted when an asset without an issuer is skipped during a release.
#[contractevent(topics = ["ms_skip", "no_issuer"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneSkippedNoIssuer {
    pub milestone_index: u32,
    pub asset_code: String,
}

/// Emitted by `initialize`.
pub fn campaign_initialized(
    env: &Env,
    creator: &Address,
    goal_amount: i128,
    end_time: u64,
    asset_count: u32,
    milestone_count: u32,
    created_at_ledger: u32,
) {
    CampaignInitialized {
        creator: creator.clone(),
        goal_amount,
        end_time,
        asset_count,
        milestone_count,
        created_at_ledger,
    }
    .publish(env);
}

/// Emitted when a donation is received by the campaign.
pub fn donation_received(
    env: &Env,
    donor: &Address,
    amount: i128,
    asset_code: String,
    raised_total: i128,
    timestamp: u64,
) {
    DonationReceived {
        contract_address: env.current_contract_address(),
        donor: donor.clone(),
        amount,
        asset_code,
        raised_total,
        timestamp,
    }
    .publish(env);
}

/// Emitted when a milestone transitions from Locked to Unlocked.
pub fn milestone_unlocked(
    env: &Env,
    milestone_index: u32,
    target_amount: i128,
    raised_total: i128,
) {
    MilestoneUnlocked {
        contract_address: env.current_contract_address(),
        milestone_index,
        target_amount,
        raised_total,
    }
    .publish(env);
}

/// Emitted when the campaign deadline is extended by the creator.
pub fn deadline_extended(env: &Env, creator: &Address, old_deadline: u64, new_deadline: u64) {
    DeadlineExtended {
        creator: creator.clone(),
        old_deadline,
        new_deadline,
    }
    .publish(env);
}

/// Emitted when the campaign is cancelled by the creator.
pub fn campaign_cancelled(env: &Env, creator: &Address) {
    CampaignCancelled {
        creator: creator.clone(),
    }
    .publish(env);
}

/// Emitted when the campaign ends (deadline passed or ended early).
pub fn campaign_ended(env: &Env) {
    CampaignEnded.publish(env);
}

/// Emitted when milestone funds are released to the recipient.
pub fn milestone_released(
    env: &Env,
    milestone_index: u32,
    amount: i128,
    asset_code: String,
    recipient: &Address,
    timestamp: u64,
) {
    MilestoneReleased {
        contract_address: env.current_contract_address(),
        milestone_index,
        amount,
        asset_code,
        recipient: recipient.clone(),
        timestamp,
    }
    .publish(env);
}

/// Issue #246 – Emitted when the contract is upgraded by the admin.
pub fn contract_upgraded(
    env: &Env,
    admin: &Address,
    new_wasm_hash: BytesN<32>,
    timestamp: u64,
) {
    ContractUpgraded {
        admin: admin.clone(),
        new_wasm_hash,
        timestamp,
    }
    .publish(env);
}

/// Issue #246 – Emitted when the contract is frozen by the admin.
pub fn contract_frozen(env: &Env, admin: &Address, timestamp: u64) {
    ContractFrozen {
        admin: admin.clone(),
        timestamp,
    }
    .publish(env);
}

/// Issue #246 – Emitted when the contract is unfrozen by the admin.
pub fn contract_unfrozen(env: &Env, admin: &Address, timestamp: u64) {
    ContractUnfrozen {
        admin: admin.clone(),
        timestamp,
    }
    .publish(env);
}

/// Issue #90 – Emitted when an asset is blocked by the admin.
pub fn asset_blocked(env: &Env, admin: &Address, asset: &Address, timestamp: u64) {
    AssetBlocked {
        admin: admin.clone(),
        asset: asset.clone(),
        timestamp,
    }
    .publish(env);
}

/// Issue #90 – Emitted when an asset is unblocked by the admin.
pub fn asset_unblocked(env: &Env, admin: &Address, asset: &Address, timestamp: u64) {
    AssetUnblocked {
        admin: admin.clone(),
        asset: asset.clone(),
        timestamp,
    }
    .publish(env);
}

/// Emitted when the campaign's raised amount reaches or exceeds the goal.
pub fn campaign_goal_reached(env: &Env, raised_amount: i128) {
    CampaignGoalReached { raised_amount }.publish(env);
}

/// Emitted once per asset when a donor's pro-rata refund is transferred.
pub fn asset_refund(env: &Env, donor: &Address, asset_address: &Address, refund_amount: i128) {
    AssetRefund {
        donor: donor.clone(),
        asset_address: asset_address.clone(),
        refund_amount,
    }
    .publish(env);
}

/// Emitted when a donor successfully claims a refund.
pub fn refund_claimed(env: &Env, donor: &Address, total_donated: i128) {
    RefundClaimed {
        donor: donor.clone(),
        total_donated,
    }
    .publish(env);
}

/// Emitted when an asset without an issuer is skipped during a release.
pub fn milestone_skipped_no_issuer(env: &Env, milestone_index: u32, asset_code: String) {
    MilestoneSkippedNoIssuer {
        milestone_index,
        asset_code,
    }
    .publish(env);
}

// ─── Legacy payload aliases ──────────────────────────────────────────────────

/// Emitted by `initialize` (legacy alias for the typed payload).
pub type CampaignInitializedEvent = CampaignInitialized;

/// Emitted by `donate` (legacy alias for the typed payload).
pub type DonationReceivedEvent = DonationReceived;

/// Emitted by `release_milestone` and `release_milestone_multi_asset`.
pub type MilestoneReleasedEvent = MilestoneReleased;

/// Emitted by campaign status transitions.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CampaignStatusChangedEvent {
    pub from: CampaignStatus,
    pub to: CampaignStatus,
    pub ledger: u32,
}

/// Emitted when a refund is processed.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefundProcessedEvent {
    pub donor: Address,
    pub amount: i128,
    pub asset: AssetInfo,
    pub ledger: u32,
}
