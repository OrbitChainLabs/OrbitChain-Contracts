//! Typed contract events for the legacy OrbitChain core contract.

use soroban_sdk::{contractevent, Address, String, Symbol};

/// Emitted when a new campaign is created.
#[contractevent(topics = ["CampaignCreated"], data_format = "single-value")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CampaignCreated {
    #[topic]
    pub creator: Address,
    pub count: u64,
}

/// Emitted when a donation is received.
#[contractevent(topics = ["DonationReceived"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DonationReceived {
    #[topic]
    pub donor: Address,
    #[topic]
    pub campaign_id: u64,
    pub amount: i128,
    pub asset: Symbol,
    pub memo: String,
}

/// Emitted when a withdrawal is requested.
#[contractevent(topics = ["WithdrawalRequested"], data_format = "vec")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WithdrawalRequested {
    #[topic]
    pub creator: Address,
    #[topic]
    pub campaign_id: u64,
    pub recipient: Address,
    pub amount: i128,
}

/// Emitted when a withdrawal request is approved by the admin.
#[contractevent(topics = ["WithdrawalApproved"], data_format = "single-value")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WithdrawalApproved {
    #[topic]
    pub admin: Address,
    #[topic]
    pub campaign_id: u64,
    pub amount: i128,
}

/// Emitted when an approved withdrawal transaction is submitted.
#[contractevent(topics = ["TransactionSubmitted"], data_format = "single-value")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransactionSubmitted {
    #[topic]
    pub admin: Address,
    #[topic]
    pub campaign_id: u64,
    pub amount: i128,
}
