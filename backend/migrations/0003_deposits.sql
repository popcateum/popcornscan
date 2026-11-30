CREATE TABLE deposits (
    slot bigint NOT NULL REFERENCES blocks(slot) ON DELETE CASCADE,
    kind text NOT NULL CHECK (kind IN ('beacon','request')),
    position integer NOT NULL CHECK (position > 0),
    pubkey text NOT NULL,
    withdrawal_credentials text NOT NULL,
    amount_gwei bigint NOT NULL CHECK (amount_gwei >= 0),
    request_index bigint,
    PRIMARY KEY (slot,kind,position)
);
CREATE INDEX deposits_kind_slot ON deposits(kind,slot DESC);

-- Index blocks already present when upgrading from a release without deposit capture.
CREATE TABLE deposit_backfill (
    slot bigint PRIMARY KEY REFERENCES blocks(slot) ON DELETE CASCADE,
    retry_after timestamptz NOT NULL DEFAULT now()
);
INSERT INTO deposit_backfill(slot)
SELECT slot FROM blocks CROSS JOIN chain_state WHERE mode='live' AND status='proposed';
