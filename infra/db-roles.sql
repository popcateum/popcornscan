\set ECHO none
\set SHOW_CONTEXT never
\getenv api_password API_PASSWORD
\getenv indexer_password INDEXER_PASSWORD
\getenv migrator_password MIGRATOR_PASSWORD
BEGIN;
SET LOCAL search_path = pg_catalog;
SET LOCAL log_statement = 'none';
SET LOCAL log_min_error_statement = 'panic';
SET LOCAL password_encryption = 'scram-sha-256';
SELECT pg_advisory_xact_lock(437411021);
SELECT format('CREATE ROLE %I', role_name)
FROM unnest(ARRAY['popcornscan_api','popcornscan_indexer','popcornscan_migrator']) AS role_name
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = role_name)
\gexec
DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_auth_members m JOIN pg_roles r ON r.oid=m.member
               WHERE r.rolname IN ('popcornscan_api','popcornscan_indexer','popcornscan_migrator')) THEN
        RAISE EXCEPTION 'Unexpected role membership for a PopcatScan service account';
    END IF;
END
$$;
ALTER ROLE popcornscan_api LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'api_password';
ALTER ROLE popcornscan_indexer LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'indexer_password';
ALTER ROLE popcornscan_migrator LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'migrator_password';
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO popcornscan_api, popcornscan_indexer;
GRANT USAGE, CREATE ON SCHEMA public TO popcornscan_migrator;

-- Adopt only objects from the pre-role-separation migrations in this database.
SELECT format('ALTER %s public.%I OWNER TO popcornscan_migrator',
              CASE relkind WHEN 'v' THEN 'VIEW' ELSE 'TABLE' END, relname)
FROM pg_class
WHERE relnamespace='public'::regnamespace AND relowner=current_user::regrole
  AND relkind IN ('r','v') AND relname IN (
    '_sqlx_migrations', 'admin_audit', 'admin_brand_assets', 'admin_brand_versions',
    'admin_invitations', 'admin_login_limits', 'admin_sessions', 'admin_setting_proposals',
    'admin_users', 'beacon_endpoints', 'beacon_runtime', 'beacon_runtime_status', 'block_contents',
    'block_details', 'blocks', 'chain_state', 'deposit_backfill', 'deposits', 'epoch_details',
    'epochs', 'explorer_blocks', 'explorer_epochs', 'forked_blocks', 'indexer_state', 'mcp_calls',
    'mcp_connections', 'mcp_consents', 'mcp_credentials', 'mcp_policy', 'mcp_rate',
    'validator_details', 'validators')
\gexec
COMMIT;
