CREATE TABLE indexer_state (
    id integer PRIMARY KEY CHECK (id = 1),
    genesis_root text NOT NULL,
    first_slot bigint NOT NULL CHECK (first_slot >= 0)
);

CREATE TABLE forked_blocks (LIKE blocks);
ALTER TABLE forked_blocks ADD PRIMARY KEY (block_root);
CREATE INDEX forked_blocks_slot ON forked_blocks (slot DESC);
