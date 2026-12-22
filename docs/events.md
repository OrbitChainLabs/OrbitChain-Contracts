# Contract Event Schemas

All campaign events are declared with the Soroban `#[contractevent]` macro and
published through the typed helpers in `campaign/src/events.rs`. The macro
generates the topic schema and payload layout from each event struct; fixed
prefix topics are appended before any `#[topic]` fields, and the payload is
serialized according to the event's declared `data_format`.

- `vec` — payload fields are serialized in declaration order as a `Vec`.
- `single-value` — the single payload field is serialized directly (`VOID` for
  events with no payload fields).

All events are filterable through Stellar Horizon's event streaming API.

---

## `campaign_initialized`

Emitted once when the campaign contract is successfully initialized by
`initialize`.

**Topics:** `["campaign", "initialized"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `creator` | `Address` | Campaign creator's Stellar address |
| `goal_amount` | `i128` | Total funding target in base units |
| `end_time` | `u64` | UNIX timestamp after which donations are rejected |
| `asset_count` | `u32` | Number of accepted assets |
| `milestone_count` | `u32` | Number of milestones registered |
| `created_at_ledger` | `u32` | Ledger sequence number of initialization |

---

## `donation_received`

Emitted after every successful donation, once storage has been updated.

**Topics:** `["donation_received", contract_address]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `donor` | `Address` | Donor's Stellar address |
| `amount` | `i128` | Donated amount in base units |
| `asset_code` | `String` | Asset code (e.g. `"XLM"`, `"USDC"`) |
| `raised_total` | `i128` | Cumulative raised amount after this donation |
| `timestamp` | `u64` | Ledger timestamp of the donation |

---

## `milestone_unlocked`

Emitted once per milestone when its target is first reached. Not re-emitted if the milestone is already unlocked.

**Topics:** `["milestone_unlocked", contract_address]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `milestone_index` | `u32` | Zero-based milestone index |
| `target_amount` | `i128` | Funding threshold that triggered the unlock |
| `raised_total` | `i128` | Cumulative raised amount at time of unlock |

---

## `milestone_released`

Emitted after each successful token transfer during milestone release.
When a multi-asset release transfers tokens from multiple assets, a separate event
is emitted per asset.

**Topics:** `["milestone_released", contract_address]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `milestone_index` | `u32` | Zero-based milestone index |
| `amount` | `i128` | Amount transferred in this asset's base units |
| `asset_code` | `String` | Asset code (e.g. `"XLM"`, `"USDC"`) |
| `recipient` | `Address` | Address that received the funds |
| `timestamp` | `u64` | Ledger timestamp of the release |

---

## `ms_skip` / `no_issuer`

Emitted when a multi-asset milestone release skips an accepted asset that has no
issuer contract address.

**Topics:** `["ms_skip", "no_issuer"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `milestone_index` | `u32` | Zero-based milestone index being released |
| `asset_code` | `String` | Asset code that was skipped |

---

## `campaign_ended`

Emitted when the campaign transitions to the `Ended` state (deadline passed or concluded normally).

**Topics:** `["campaign", "campaign_ended"]`

**Data (`single-value`):** `()` (no additional data / `VOID`)

---

## `campaign_cancelled`

Emitted when the campaign creator cancels the campaign.

**Topics:** `["campaign", "campaign_cancelled"]`

**Data (`single-value`):**

| Field | Type | Description |
|---|---|---|
| `creator` | `Address` | Campaign creator's Stellar address |

---

## `refund_claimed`

Emitted when a donor successfully claims a refund.

**Topics:** `["campaign", "refund_claimed"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `donor` | `Address` | Donor's Stellar address |
| `total_donated` | `i128` | Total amount donated by this donor |

---

## `asset_refund`

Emitted once per asset when a donor's pro-rata refund is transferred for that asset.
Multiple events may be emitted within a single `claim_refund` call when the donor
contributed more than one asset type.

**Topics:** `["campaign", "asset_refund"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `donor` | `Address` | Donor's Stellar address |
| `asset_address` | `Address` | Contract address of the refunded asset |
| `refund_amount` | `i128` | Amount refunded in the asset's base units |

---

## `campaign_goal_reached`

Emitted when the campaign's raised amount reaches or exceeds the goal.

**Topics:** `["campaign", "campaign_goal_reached"]`

**Data (`single-value`):** `i128` — cumulative raised amount at the time the goal was reached.

---

## `deadline_extended`

Emitted when the campaign creator extends the campaign deadline.

**Topics:** `["campaign", "deadline_extended"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `creator` | `Address` | Campaign creator's Stellar address |
| `old_deadline` | `u64` | Previous deadline UNIX timestamp |
| `new_deadline` | `u64` | New deadline UNIX timestamp |

---

## `contract_upgraded`

Emitted when the contract WASM hash is upgraded by the admin.

**Topics:** `["campaign", "contract_upgraded"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `admin` | `Address` | Admin (creator) address |
| `new_wasm_hash` | `BytesN<32>` | New WASM hash being deployed |
| `timestamp` | `u64` | Ledger timestamp of the upgrade |

---

## `contract_frozen`

Emitted when the contract is frozen by the admin, blocking all mutating operations.

**Topics:** `["campaign", "contract_frozen"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `admin` | `Address` | Admin (creator) address |
| `timestamp` | `u64` | Ledger timestamp of the freeze |

---

## `contract_unfrozen`

Emitted when the contract is unfrozen by the admin, re-enabling mutating operations.

**Topics:** `["campaign", "contract_unfrozen"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `admin` | `Address` | Admin (creator) address |
| `timestamp` | `u64` | Ledger timestamp of the unfreeze |

---

## `asset_blocked`

Emitted when the admin blocks donations for a specific asset.

**Topics:** `["campaign", "asset_blocked"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `admin` | `Address` | Admin (creator) address |
| `asset` | `Address` | Token contract address that was blocked |
| `timestamp` | `u64` | Ledger timestamp of the block |

---

## `asset_unblocked`

Emitted when the admin re-enables donations for a specific asset.

**Topics:** `["campaign", "asset_unblocked"]`

**Data (`vec`):**

| Field | Type | Description |
|---|---|---|
| `admin` | `Address` | Admin (creator) address |
| `asset` | `Address` | Token contract address that was unblocked |
| `timestamp` | `u64` | Ledger timestamp of the unblock |

---

## Legacy core contract events (`crates/contracts/core`)

The legacy reference contract also declares its events with `#[contractevent]`
in `crates/contracts/core/src/events.rs`:

| Event | Topics | Data (`data_format`) |
|---|---|---|
| `CampaignCreated` | `["CampaignCreated", creator]` | `count: u64` (`single-value`) |
| `DonationReceived` | `["DonationReceived", donor, campaign_id]` | `[amount: i128, asset: Symbol, memo: String]` (`vec`) |
| `WithdrawalRequested` | `["WithdrawalRequested", creator, campaign_id]` | `[recipient: Address, amount: i128]` (`vec`) |
| `WithdrawalApproved` | `["WithdrawalApproved", admin, campaign_id]` | `amount: i128` (`single-value`) |
| `TransactionSubmitted` | `["TransactionSubmitted", admin, campaign_id]` | `amount: i128` (`single-value`) |

---

## Naming Convention

- Event schemas are declared as Rust structs with `#[contractevent]`.
- Fixed prefix topics are `["campaign", event_name]` for lifecycle events, or
  `[event_name]` followed by an explicit `#[topic]` field for domain events
  (for example the contract address).
- Topic names are `snake_case` for campaign events; the legacy core contract
  retains its historical `PascalCase` topic names.
- All amounts are in base units (stroops for XLM, smallest unit for other assets).
- All timestamps are UNIX seconds from the Soroban ledger (`env.ledger().timestamp()`).
