CREATE TABLE mcp_policy (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    enabled boolean NOT NULL DEFAULT true
);
INSERT INTO mcp_policy DEFAULT VALUES;

CREATE TABLE mcp_connections (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL,
    scopes text[] NOT NULL,
    redirect_uri text,
    enabled boolean NOT NULL DEFAULT true,
    version bigint NOT NULL DEFAULT 1,
    daily_limit integer NOT NULL CHECK (daily_limit BETWEEN 0 AND 1000),
    expires_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE mcp_credentials (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id uuid NOT NULL REFERENCES mcp_connections ON DELETE CASCADE,
    version bigint NOT NULL,
    scopes text[] NOT NULL,
    family text NOT NULL,
    access_hash text NOT NULL UNIQUE,
    refresh_hash text UNIQUE,
    resource text NOT NULL,
    expires_at timestamptz NOT NULL,
    refresh_expires_at timestamptz,
    revoked boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX mcp_credentials_family ON mcp_credentials(family);
CREATE INDEX mcp_credentials_connection ON mcp_credentials(connection_id, created_at DESC);

CREATE TABLE mcp_consents (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id uuid NOT NULL REFERENCES mcp_connections ON DELETE CASCADE,
    version bigint NOT NULL,
    redirect_uri text NOT NULL,
    scopes text[] NOT NULL,
    challenge text NOT NULL,
    state text NOT NULL,
    resource text NOT NULL,
    code_hash text UNIQUE,
    status text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','consumed')),
    expires_at timestamptz NOT NULL
);
CREATE INDEX mcp_consents_expiry ON mcp_consents(expires_at);

CREATE TABLE mcp_calls (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    connection_id uuid NOT NULL REFERENCES mcp_connections ON DELETE CASCADE,
    credential_id uuid NOT NULL REFERENCES mcp_credentials,
    tool text NOT NULL,
    request_key text,
    args_hash text,
    status integer NOT NULL,
    result jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE(connection_id, request_key)
);
CREATE INDEX mcp_calls_usage ON mcp_calls(connection_id, created_at DESC);

CREATE TABLE mcp_rate (
    connection_id uuid PRIMARY KEY REFERENCES mcp_connections ON DELETE CASCADE,
    minute timestamptz NOT NULL,
    hits integer NOT NULL,
    last_used_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE admin_users (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    login text NOT NULL UNIQUE,
    role text NOT NULL CHECK (role IN ('owner','reviewer','viewer')),
    enabled boolean NOT NULL DEFAULT true,
    salt bytea NOT NULL,
    password_hash bytea NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE admin_sessions (
    digest bytea PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES admin_users(id),
    expires timestamptz NOT NULL
);
CREATE INDEX ON admin_sessions(user_id);
CREATE TABLE admin_invitations (
    digest bytea PRIMARY KEY, role text NOT NULL CHECK(role IN ('owner','reviewer','viewer')),
    issuer text NOT NULL, expires timestamptz NOT NULL
);
CREATE TABLE admin_login_limits (
    bucket smallint PRIMARY KEY, attempts integer NOT NULL, until_time timestamptz NOT NULL
);
CREATE TABLE admin_audit (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, actor text NOT NULL, operation text NOT NULL,
    subject text NOT NULL DEFAULT '', status text NOT NULL, reason text NOT NULL DEFAULT '',
    occurred_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX ON admin_audit(occurred_at DESC);
CREATE TABLE admin_setting_proposals (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(), actor text NOT NULL,
    request_key text NOT NULL, operation text NOT NULL, arguments jsonb NOT NULL,
    connection_version bigint,
    reason text NOT NULL, status text NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','approved','rejected')),
    created_at timestamptz NOT NULL DEFAULT now(), decided_by text, decision_reason text,
    decided_at timestamptz, UNIQUE(actor,request_key)
);
