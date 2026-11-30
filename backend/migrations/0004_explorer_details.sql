-- Root-keyed contents survive a canonical block becoming an observed fork.
CREATE TABLE block_contents (
    block_root text PRIMARY KEY,
    fields jsonb NOT NULL,
    graffiti_text text
);

-- Old live records gain the same fields as new blocks using the existing resumable queue.
INSERT INTO deposit_backfill(slot)
SELECT slot FROM blocks CROSS JOIN chain_state WHERE mode='live' AND status='proposed'
ON CONFLICT DO NOTHING;

ALTER TABLE validators ADD COLUMN activation_eligibility_epoch bigint;
UPDATE chain_state SET validator_snapshot_slot=NULL WHERE mode='live';

CREATE OR REPLACE VIEW validator_details AS
SELECT validator_index AS index, pubkey, status, slashed, balance_gwei, balance_gwei::float8 / 1e9::float8 AS balance,
       effective_balance_gwei::float8 / 1e9::float8 AS effective_balance, activation_epoch,
       exit_epoch, withdrawal_credentials, activation_eligibility_epoch FROM validators;

CREATE VIEW explorer_blocks AS
SELECT b.*, c.graffiti_text, c.fields->>'graffiti' AS graffiti,
    (c.fields->>'deposits')::bigint AS deposits,
    jsonb_array_length(c.fields->'proposer_slashing_records')::bigint AS proposer_slashings,
    jsonb_array_length(c.fields->'attester_slashing_records')::bigint AS attester_slashings,
    jsonb_array_length(c.fields->'voluntary_exit_records')::bigint AS voluntary_exits
FROM (
    SELECT * FROM block_details
    UNION ALL
    SELECT slot, epoch, slot % slots_per_epoch + 1 AS position, 'forked'::text AS status,
        to_timestamp(timestamp) AS timestamp, proposer_index, block_root, parent_root, state_root,
        attestations,execution_block_number,execution_block_hash,transactions
    FROM forked_blocks CROSS JOIN chain_state
) b LEFT JOIN block_contents c USING (block_root);

CREATE INDEX forked_blocks_epoch ON forked_blocks(epoch);
CREATE VIEW explorer_epochs AS
SELECT e.epoch, e.start_slot, e.end_slot, to_timestamp(e.timestamp) AS timestamp,
       e.participation_rate, e.epoch <= s.finalized_epoch AS finalized,
       e.voted_gwei::float8 / 1e9 AS voted_ether, e.eligible_gwei::float8 / 1e9 AS eligible_ether,
       totals.*, (SELECT count(*) FROM forked_blocks f WHERE f.epoch=e.epoch) AS forked_blocks
FROM epochs e CROSS JOIN chain_state s CROSS JOIN LATERAL (
    SELECT count(*) FILTER (WHERE status='proposed') AS proposed_blocks,
           count(*) FILTER (WHERE status='skipped') AS skipped_blocks,
           coalesce(sum(b.attestations),0)::bigint AS attestations,
           CASE WHEN count(*) FILTER (WHERE status='proposed')=count(deposits) THEN coalesce(sum(deposits),0)::bigint END AS deposits,
           CASE WHEN count(*) FILTER (WHERE status='proposed')=count(voluntary_exits) THEN coalesce(sum(voluntary_exits),0)::bigint END AS voluntary_exits,
           CASE WHEN count(*) FILTER (WHERE status='proposed')=count(proposer_slashings) THEN coalesce(sum(proposer_slashings),0)::bigint END AS proposer_slashings,
           CASE WHEN count(*) FILTER (WHERE status='proposed')=count(attester_slashings) THEN coalesce(sum(attester_slashings),0)::bigint END AS attester_slashings
    FROM explorer_blocks b WHERE b.epoch=e.epoch AND b.status<>'forked'
) totals;

CREATE INDEX deposits_pubkey_slot ON deposits(pubkey,slot DESC);
