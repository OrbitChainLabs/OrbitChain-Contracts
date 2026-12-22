// <<< AUTO-GENERATED FROM CONTRACT — DO NOT EDIT >>>
# Generated Event Topic Registry

This file mirrors the `#[contractevent]` declarations in the Rust sources. The
hand-written schema reference lives in `docs/events.md`.

## Campaign contract (`campaign/src/events.rs`)

| Event struct | Topics | Data format | Data fields |
|---|---|---|---|
| `CampaignInitialized` | `["campaign", "initialized"]` | `vec` | `creator`, `goal_amount`, `end_time`, `asset_count`, `milestone_count`, `created_at_ledger` |
| `DonationReceived` | `["donation_received", contract_address]` | `vec` | `donor`, `amount`, `asset_code`, `raised_total`, `timestamp` |
| `MilestoneUnlocked` | `["milestone_unlocked", contract_address]` | `vec` | `milestone_index`, `target_amount`, `raised_total` |
| `MilestoneReleased` | `["milestone_released", contract_address]` | `vec` | `milestone_index`, `amount`, `asset_code`, `recipient`, `timestamp` |
| `MilestoneSkippedNoIssuer` | `["ms_skip", "no_issuer"]` | `vec` | `milestone_index`, `asset_code` |
| `DeadlineExtended` | `["campaign", "deadline_extended"]` | `vec` | `creator`, `old_deadline`, `new_deadline` |
| `CampaignCancelled` | `["campaign", "campaign_cancelled"]` | `single-value` | `creator` |
| `CampaignEnded` | `["campaign", "campaign_ended"]` | `single-value` | none (`VOID`) |
| `CampaignGoalReached` | `["campaign", "campaign_goal_reached"]` | `single-value` | `raised_amount` |
| `AssetRefund` | `["campaign", "asset_refund"]` | `vec` | `donor`, `asset_address`, `refund_amount` |
| `RefundClaimed` | `["campaign", "refund_claimed"]` | `vec` | `donor`, `total_donated` |
| `ContractUpgraded` | `["campaign", "contract_upgraded"]` | `vec` | `admin`, `new_wasm_hash`, `timestamp` |
| `ContractFrozen` | `["campaign", "contract_frozen"]` | `vec` | `admin`, `timestamp` |
| `ContractUnfrozen` | `["campaign", "contract_unfrozen"]` | `vec` | `admin`, `timestamp` |
| `AssetBlocked` | `["campaign", "asset_blocked"]` | `vec` | `admin`, `asset`, `timestamp` |
| `AssetUnblocked` | `["campaign", "asset_unblocked"]` | `vec` | `admin`, `asset`, `timestamp` |

## Legacy core contract (`crates/contracts/core/src/events.rs`)

| Event struct | Topics | Data format | Data fields |
|---|---|---|---|
| `CampaignCreated` | `["CampaignCreated", creator]` | `single-value` | `count` |
| `DonationReceived` | `["DonationReceived", donor, campaign_id]` | `vec` | `amount`, `asset`, `memo` |
| `WithdrawalRequested` | `["WithdrawalRequested", creator, campaign_id]` | `vec` | `recipient`, `amount` |
| `WithdrawalApproved` | `["WithdrawalApproved", admin, campaign_id]` | `single-value` | `amount` |
| `TransactionSubmitted` | `["TransactionSubmitted", admin, campaign_id]` | `single-value` | `amount` |
