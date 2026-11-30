CREATE TABLE admin_brand_assets (
    digest text PRIMARY KEY CHECK (digest ~ '^[0-9a-f]{64}$'),
    image bytea NOT NULL CHECK (octet_length(image) BETWEEN 1 AND 131072)
);
CREATE TABLE admin_brand_versions (
    revision bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    header_title text,
    display_name text,
    currency_symbol text,
    site_logo text REFERENCES admin_brand_assets,
    chain_logo text REFERENCES admin_brand_assets,
    favicon text REFERENCES admin_brand_assets,
    actor text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO admin_brand_versions(actor) VALUES ('installation');

-- URLs are private to the API and collector. Proposals and status contain aliases only.
CREATE TABLE beacon_endpoints (
    alias text PRIMARY KEY CHECK (alias ~ '^[a-z][a-z0-9_-]{0,47}$' AND alias <> 'default'),
    url text NOT NULL
);
CREATE TABLE beacon_runtime (
    id integer PRIMARY KEY CHECK (id=1),
    revision bigint NOT NULL DEFAULT 1,
    rpc text NOT NULL DEFAULT 'default'
);
INSERT INTO beacon_runtime(id) VALUES (1);
CREATE TABLE beacon_runtime_status (
    id integer PRIMARY KEY CHECK (id=1),
    revision bigint NOT NULL,
    rpc text,
    error text,
    applied_at timestamptz,
    seen_at timestamptz NOT NULL DEFAULT now()
);
