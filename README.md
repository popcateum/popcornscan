# PopcornScan

English · [한국어](README.ko.md)

PopcornScan is a beacon chain explorer for Popcateum and other Ethereum-compatible consensus networks. Use it to follow slots and finality, inspect blocks and validators, and look up deposits. The Rust indexer reads a node’s Beacon REST API and stores the results in PostgreSQL. The SvelteKit web app serves an English-language interface inspired by [BeaconScan](https://beaconscan.com/).

## Run with Docker

Run this command from the repository root with Docker Compose installed.

```sh
docker compose up --build -d
```

Open the [explorer](http://localhost:3002) or the [API health endpoint](http://localhost:8082/api/health). In a fresh checkout, Compose starts with a fixed demo dataset. If a project-root `.env` exists, Compose uses its settings.

### Connect a live beacon node

Set the following in `.env` before starting Compose. This example connects Docker Desktop to a Popcateum mainnet node serving Beacon REST on host port 33500.

```dotenv
COMPOSE_PROJECT_NAME=popcornscan-mainnet
BEACON_API_URL=http://host.docker.internal:33500
NETWORK_NAME="Popcateum Mainnet"
CURRENCY_SYMBOL=POP
INDEXER_BACKFILL_SLOTS=1024
```

Each chain and the demo need their own Compose project name so they get separate database volumes. For the local rehearsal chain, use `popcornscan-popcateum`, host port `13500`, and the display name `Popcateum Local`. To run two explorers at once, give each its own web and API ports.

### Check indexing

```sh
curl -fsS http://localhost:8082/api/health
curl -fsS 'http://localhost:8082/api/blocks?limit=1'
```

In live mode, `first_slot` and `current_slot` show the stored range. To verify the indexer is keeping up, compare `current_slot` with `data.head_slot` from the node’s `/eth/v1/node/syncing`. The node’s `sync_distance` shows how far the node itself is behind. Before genesis, the block list stays empty and the indexer retries automatically.

Stop the stack with `docker compose down`. The PostgreSQL volume persists, and the next start resumes indexing from the stored slot.

### Configuration

Compose reads these settings from the environment or the project-root `.env`. A sample is included in [.env.example](.env.example).

| Variable | Default | Purpose |
| --- | --- | --- |
| `BEACON_API_URL` | Empty | Beacon REST base URL reachable from the API container. An empty value selects demo mode. |
| `NETWORK_NAME` / `CURRENCY_SYMBOL` | `Ethereum Mainnet` / `ETH` | Initial network label and currency symbol. |
| `INDEXER_BACKFILL_SLOTS` | `128` | Number of recent slots to collect when starting a new live database. |
| `WEB_PORT` / `API_PORT` | `3002` / `8082` | Ports bound to the host loopback interface. |
| `WEB_ORIGIN` | `http://localhost:<WEB_PORT>` | Public web origin. Set this to the public HTTPS origin behind a reverse proxy. |
| `MCP_ALLOWED_ORIGINS` | Empty | Comma-separated additional browser origins allowed to use MCP. |
| `POSTGRES_PASSWORD` | `local-popcornscan` | Internal database password. Use URL-safe characters. |

For a public live deployment, include `compose.production.yaml` between the base and Cloudflare files. Set a unique `POSTGRES_PASSWORD` before creating the database. The setup job generates separate API, indexer, and migration passwords. The live indexer runs as its own service. To start at genesis on a fresh database, set `INDEXER_BACKFILL_SLOTS` above the current head slot before the first start.

### Protect the admin console with Cloudflare Access

Create a self-hosted Access application for the public hostname with path `/admin`. Add an Allow policy for the administrator's exact email address and enable a login method such as email one-time PIN. Configure a remotely managed Tunnel to send that hostname to `http://web:3000`, with a final `http_status:404` rule.

In the server's private `.env`, set `COMPOSE_FILE=compose.yaml:compose.production.yaml:compose.cloudflare.yaml` (Linux/macOS), the HTTPS `WEB_ORIGIN`, `CF_ACCESS_TEAM_DOMAIN`, `CF_ACCESS_AUD` and `CLOUDFLARE_TUNNEL_TOKEN`. The last value is the tunnel connector credential. Run `docker compose up --build -d` and point a proxied DNS CNAME at `<tunnel-id>.cfargotunnel.com`. Administrators sign in through Access before using their PopcornScan credentials. The web service verifies the signed Access token on admin requests. The explorer stays public and MCP uses its bearer tokens.

## Explorer data

| View | What you can inspect |
| --- | --- |
| Dashboard and statistics | Latest indexed and finalized slots and epochs, validator counts, voting stake, 24-hour participation, historical measurements and top validators by balance. |
| Blocks and epochs | Proposed and skipped slots, observed forks, block and state roots, proposer, attestations, and execution block number, hash and transaction count. |
| Scheduled slots | Times calculated from genesis and slot duration. The schedule is withheld when indexing falls behind. Proposer assignments are unavailable here. |
| Validators | Public key, balance, effective balance, lifecycle and slashing status, and proposed blocks. |
| Deposits | Deposits and execution-layer deposit requests included in indexed canonical beacon blocks, with amounts and withdrawal credentials. Coverage is limited to those blocks. |
| Search | Exact matches for slot, epoch, validator index, block root or validator public key. A number can match several record types. |

The indexer follows parent roots to confirm skipped slots. After an observed reorganization, it updates the canonical chain and keeps displaced blocks available by root. Failed batches are retried. Epoch totals reflect the indexed range.

The indexer collects a validator snapshot once the finalized state has advanced by at least one hour since the previous snapshot. A snapshot becomes visible after the entire registry has been read. Participation and voting stake use Lighthouse’s validator inclusion API or Prysm’s validator participation API. These fields stay empty when the node does not supply the measurements. See the [Beacon API specification](https://ethereum.github.io/beacon-APIs/) and [Lighthouse inclusion API](https://lighthouse-book.sigmaprime.io/api_validator_inclusion.html).

## Administration and agents

Open the [admin console](http://localhost:3002/admin) from the explorer footer. To create the first owner account, run the following on the host and open the one-time setup link within 30 minutes to choose a login and password.

```sh
docker compose exec -T api popcornscan-api admin bootstrap
```

| Console section | Actions |
| --- | --- |
| Branding | Preview, publish or restore a revision of the site title, network label, currency symbol, logo, network icon and favicon. |
| Network & RPC | Inspect the indexed slot, chain identity and active endpoint. Register a Beacon REST endpoint under an alias, test it and apply it to a live database. |
| Agent connections | Set scopes, expiry and daily change limits. Issue and revoke bearer tokens, pause or resume connections, and register OAuth clients. |
| Change proposals, Activity log, Administrators | Review agent proposals, approve or reject changes, inspect the audit trail, and manage accounts and roles. |

The `default` RPC uses `BEACON_API_URL`. Before switching, the indexer checks the replacement node’s genesis, slot timing and head against the indexed chain. It polls for configuration changes about every five seconds and switches the slot, validator and participation collectors together. Check **Network & RPC** to see which endpoint was applied.

Agents connect to the [Streamable HTTP MCP endpoint](http://localhost:3002/mcp) with an owner-enabled connection and a bearer token, or through a registered OAuth callback using PKCE S256. Grant scopes according to the required operation.

| Scope | Access |
| --- | --- |
| `monitor:read` | Read status and operational metrics. |
| `settings:read` | Read settings. |
| `settings:test` | Test a registered RPC endpoint. |
| `settings:propose` | Propose a change against a settings revision. The owner reviews it before it takes effect. |

## HTTP API

All paths below use the `/api` prefix and the `GET` method. Block, epoch, validator and deposit lists accept `q` and `order=asc` or `order=desc`. Paginated responses include `items`, `total`, `page` and `limit`. Pages start at 1, with 25 items by default and a maximum of 100.

| Path | Result |
| --- | --- |
| `/health`, `/overview` | Stored chain state and dashboard data. |
| `/blocks`, `/blocks/{slot-or-root}` | Filter by `status` (proposed, skipped, forked), `epoch` or `proposer`. Look up a canonical slot by number or a canonical or forked block by root. |
| `/epochs`, `/epochs/{epoch}` | Epoch list and details. |
| `/validators`, `/validators/{index-or-pubkey}` | Validator list and details. Filter by `status` or rank by `sort=balance`. |
| `/deposits` | Filter by `kind`, `slot` or `pubkey`. Add `chart=1` for recent daily counts. |
| `/statistics`, `/scheduled` | Historical participation and stake measurements, or upcoming slots and chain clock status. |
| `/search?q=…` | Matching record types, identifiers and labels. |
| `/branding`, `/branding/assets/{digest}` | Published branding settings and WebP assets by hash. |

## Local development

The build uses Node.js 24, Rust 1.97 and PostgreSQL 16. Run each command block from the repository root.

**Frontend.** The development server reads from `http://127.0.0.1:8082` by default. Set `API_BASE_URL` to use another API. To serve the built app directly, run `BODY_SIZE_LIMIT=1M npm start` from `frontend/` so branding uploads fit in one request.

```sh
cd frontend
npm ci
npm run check
npm run build
npm run dev
```

**Backend.** Set `DATABASE_URL` and run `cargo run --locked` from `backend/` to start the API. Startup applies SQLx migrations. The API listens on port 8080 by default and accepts a `PORT` override.

```sh
cd backend
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

The live indexer integration test uses a PostgreSQL test account that can create disposable databases.

```sh
cd backend
DATABASE_URL=postgresql://user:password@localhost/postgres \
  cargo test --locked live_indexer -- --ignored
```
