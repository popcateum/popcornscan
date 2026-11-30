use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;

#[derive(FromRow, Serialize)]
pub struct Block {
    pub slot: i64,
    epoch: i64,
    position: i64,
    status: String,
    timestamp: DateTime<Utc>,
    proposer_index: Option<i64>,
    block_root: Option<String>,
    parent_root: Option<String>,
    state_root: Option<String>,
    attestations: Option<i64>,
    execution_block_number: Option<i64>,
    execution_block_hash: Option<String>,
    transactions: Option<i64>,
    graffiti: Option<String>,
    graffiti_text: Option<String>,
    deposits: Option<i64>,
    proposer_slashings: Option<i64>,
    attester_slashings: Option<i64>,
    voluntary_exits: Option<i64>,
}

#[derive(FromRow, Serialize)]
pub struct Epoch {
    epoch: i64,
    start_slot: i64,
    end_slot: i64,
    timestamp: DateTime<Utc>,
    proposed_blocks: i64,
    skipped_blocks: i64,
    participation_rate: Option<f64>,
    finalized: Option<bool>,
    attestations: i64,
    deposits: Option<i64>,
    voluntary_exits: Option<i64>,
    proposer_slashings: Option<i64>,
    attester_slashings: Option<i64>,
    forked_blocks: i64,
    voted_ether: Option<f64>,
    eligible_ether: Option<f64>,
}

#[derive(FromRow, Serialize)]
pub struct Validator {
    index: i64,
    pubkey: String,
    status: String,
    slashed: bool,
    balance: f64,
    effective_balance: f64,
    activation_epoch: Option<i64>,
    activation_eligibility_epoch: Option<i64>,
    exit_epoch: Option<i64>,
    withdrawal_credentials: Option<String>,
}

#[derive(FromRow, Serialize)]
pub struct StateMetrics {
    network: String,
    mode: String,
    current_epoch: Option<i64>,
    finalized_epoch: Option<i64>,
    current_slot: Option<i64>,
    finalized_slot: Option<i64>,
    active_validators: Option<i64>,
    pending_validators: Option<i64>,
    validator_snapshot_slot: Option<i64>,
    slots_per_epoch: i64,
    seconds_per_slot: i64,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(FromRow, Serialize)]
pub struct Participation {
    epoch: i64,
    timestamp: DateTime<Utc>,
    rate: f64,
}

#[derive(Serialize)]
pub struct Overview {
    #[serde(flatten)]
    pub state: StateMetrics,
    pub voted_ether: Option<f64>,
    pub eligible_ether: Option<f64>,
    pub participation_epoch: Option<i64>,
    pub participation: Vec<Participation>,
    pub latest_blocks: Vec<Block>,
    pub leaderboard: Vec<Validator>,
}

#[derive(FromRow, Serialize)]
pub struct Health {
    pub status: String,
    pub finalized_slot: Option<i64>,
    pub genesis_time: Option<i64>,
    pub first_slot: Option<i64>,
    pub updated_at: Option<DateTime<Utc>>,
    pub slots_per_epoch: i64,
    pub seconds_per_slot: i64,
    pub network: String,
    pub mode: String,
    pub current_epoch: Option<i64>,
    pub current_slot: Option<i64>,
}

#[derive(Serialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub limit: i64,
}

#[derive(FromRow, Serialize)]
pub struct SearchHit {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: i64,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
}

#[derive(Serialize)]
pub struct SearchResults {
    pub results: Vec<SearchHit>,
}

#[derive(Serialize, FromRow)]
pub struct BlockDetail {
    #[sqlx(flatten)]
    #[serde(flatten)]
    block: Block,
    #[serde(flatten)]
    extra: serde_json::Value,
}

#[derive(Serialize, FromRow)]
pub struct ValidatorDetail {
    #[sqlx(flatten)]
    #[serde(flatten)]
    validator: Validator,
    deposits_amount: f64,
}

#[derive(Serialize, FromRow)]
pub struct ValidatorCounts {
    total: i64,
    active: i64,
    pending: i64,
    exited: i64,
    slashed: i64,
}

#[derive(Serialize)]
pub struct ValidatorPage {
    #[serde(flatten)]
    pub page: Page<Validator>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<ValidatorCounts>,
}
