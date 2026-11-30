CREATE TABLE chain_state (
    id integer PRIMARY KEY CHECK (id = 1),
    network text NOT NULL,
    mode text NOT NULL CHECK (mode IN ('demo','live')),
    current_slot bigint,
    finalized_epoch bigint,
    slots_per_epoch bigint NOT NULL DEFAULT 32 CHECK (slots_per_epoch > 0),
    seconds_per_slot bigint NOT NULL DEFAULT 12 CHECK (seconds_per_slot > 0),
    genesis_time bigint,
    active_validators bigint,
    validator_snapshot_slot bigint,
    pending_validators bigint,
    updated_at timestamptz
);

CREATE TABLE epochs (
    epoch bigint PRIMARY KEY,
    start_slot bigint NOT NULL,
    end_slot bigint NOT NULL,
    timestamp bigint NOT NULL,
    participation_rate double precision,
    voted_gwei bigint,
    eligible_gwei bigint
);

CREATE TABLE blocks (
    slot bigint PRIMARY KEY,
    epoch bigint NOT NULL,
    status text NOT NULL CHECK (status IN ('proposed','skipped')),
    timestamp bigint NOT NULL,
    proposer_index bigint,
    block_root text,
    parent_root text,
    state_root text,
    attestations bigint,
    execution_block_number bigint,
    execution_block_hash text,
    transactions bigint
);
CREATE UNIQUE INDEX blocks_root ON blocks (block_root) WHERE block_root IS NOT NULL;
CREATE INDEX blocks_epoch_slot ON blocks (epoch, slot DESC);
CREATE INDEX blocks_proposer_slot ON blocks (proposer_index, slot DESC);
CREATE INDEX blocks_status_slot ON blocks (status, slot DESC);

CREATE TABLE validators (
    validator_index bigint PRIMARY KEY,
    pubkey text UNIQUE NOT NULL,
    status text NOT NULL,
    slashed boolean NOT NULL DEFAULT false,
    balance_gwei bigint NOT NULL,
    effective_balance_gwei bigint NOT NULL,
    activation_epoch bigint,
    exit_epoch bigint,
    withdrawal_credentials text
);
CREATE INDEX validators_balance ON validators (balance_gwei DESC, validator_index);
CREATE INDEX validators_status ON validators (status text_pattern_ops, validator_index);

CREATE VIEW block_details AS
SELECT slot, epoch, (slot % slots_per_epoch + 1) AS position, status,
       to_timestamp(timestamp) AS timestamp, proposer_index, block_root, parent_root,
       state_root, attestations, execution_block_number, execution_block_hash, transactions
FROM blocks CROSS JOIN chain_state;

CREATE VIEW epoch_details AS
SELECT e.epoch, e.start_slot, e.end_slot, to_timestamp(e.timestamp) AS timestamp,
       b.proposed_blocks, b.skipped_blocks, participation_rate, (e.epoch <= finalized_epoch) AS finalized
FROM epochs e CROSS JOIN chain_state
CROSS JOIN LATERAL (
    SELECT count(*) FILTER (WHERE status = 'proposed') AS proposed_blocks,
           count(*) FILTER (WHERE status = 'skipped') AS skipped_blocks
    FROM blocks WHERE blocks.epoch = e.epoch
) b;

CREATE VIEW validator_details AS
SELECT validator_index AS index, pubkey, status, slashed, balance_gwei, balance_gwei::float8 / 1e9::float8 AS balance,
       effective_balance_gwei::float8 / 1e9::float8 AS effective_balance, activation_epoch,
       exit_epoch, withdrawal_credentials
FROM validators;
