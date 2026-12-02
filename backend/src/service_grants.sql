GRANT SELECT ON blocks, epochs, validators, deposits, chain_state, indexer_state, forked_blocks,
    block_contents, block_details, epoch_details, validator_details, explorer_blocks, explorer_epochs,
    beacon_endpoints, beacon_runtime, beacon_runtime_status, admin_users, admin_sessions,
    admin_invitations, admin_login_limits, admin_audit, admin_setting_proposals, admin_brand_assets,
    admin_brand_versions, mcp_policy, mcp_connections, mcp_credentials, mcp_consents, mcp_calls, mcp_rate
TO popcornscan_api;
GRANT INSERT ON admin_users, admin_sessions, admin_invitations, admin_login_limits, admin_audit,
    admin_setting_proposals, admin_brand_assets, admin_brand_versions, beacon_endpoints, mcp_connections,
    mcp_credentials, mcp_consents, mcp_calls, mcp_rate TO popcornscan_api;
GRANT UPDATE ON admin_users, admin_login_limits, admin_setting_proposals, beacon_runtime,
    mcp_connections, mcp_consents, mcp_credentials, mcp_policy, mcp_rate TO popcornscan_api;
GRANT UPDATE (status) ON admin_audit TO popcornscan_api;
GRANT DELETE ON admin_invitations, admin_sessions, mcp_consents TO popcornscan_api;

GRANT SELECT ON blocks, epochs, validators, deposits, chain_state, indexer_state, forked_blocks,
    block_contents, deposit_backfill, beacon_endpoints, beacon_runtime, beacon_runtime_status
TO popcornscan_indexer;
GRANT INSERT ON indexer_state, blocks, epochs, validators, deposits, forked_blocks, block_contents,
    deposit_backfill, beacon_runtime_status TO popcornscan_indexer;
GRANT UPDATE ON blocks, epochs, validators, chain_state, deposit_backfill, beacon_runtime_status
TO popcornscan_indexer;
GRANT DELETE ON blocks, forked_blocks, deposits, deposit_backfill TO popcornscan_indexer;
