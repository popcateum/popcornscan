# PopcornScan

[English](README.md) · 한국어

PopcornScan은 Popcateum과 그 밖의 이더리움 합의 계층 호환 네트워크를 위한 비콘체인 탐색기입니다. 슬롯 진행과 에포크 확정 여부를 확인하고 블록, 검증인, 예치 내역을 조회할 수 있습니다. Rust 인덱서가 노드의 Beacon REST API에서 데이터를 읽어 PostgreSQL에 저장합니다. SvelteKit 웹 앱은 [BeaconScan](https://beaconscan.com/)을 참고한 영문 인터페이스를 제공합니다.

## Docker로 실행

Docker Compose가 설치된 환경에서 저장소 루트에서 실행합니다.

```sh
docker compose up --build -d
```

[탐색기](http://localhost:3002)와 [API 상태](http://localhost:8082/api/health)를 열 수 있습니다. 저장소를 처음 내려받아 실행하면 고정된 데모 데이터가 표시됩니다. 루트에 `.env` 파일이 있으면 Compose가 해당 설정을 사용합니다.

### 실제 비콘 노드 연결

Compose를 시작하기 전에 `.env`에 연결 정보를 지정합니다. 아래는 Docker Desktop에서 호스트의 33500 포트로 Beacon REST API를 제공하는 Popcateum 메인넷 노드에 연결하는 예입니다.

```dotenv
COMPOSE_PROJECT_NAME=popcornscan-mainnet
BEACON_API_URL=http://host.docker.internal:33500
NETWORK_NAME="Popcateum Mainnet"
CURRENCY_SYMBOL=POP
INDEXER_BACKFILL_SLOTS=1024
```

체인마다 별도의 Compose 프로젝트 이름을 지정하면 각 체인의 데이터가 전용 DB 볼륨에 저장됩니다. 데모에도 별도 이름을 사용합니다. 로컬 리허설 체인의 프로젝트 이름은 `popcornscan-popcateum`, 호스트의 비콘 포트는 `13500`, 네트워크 표시명은 `Popcateum Local`입니다. 두 탐색기를 동시에 실행할 때는 웹 포트와 API 포트도 각각 다르게 지정합니다.

### 인덱싱 확인

```sh
curl -fsS http://localhost:8082/api/health
curl -fsS 'http://localhost:8082/api/blocks?limit=1'
```

라이브 모드에서 `first_slot`과 `current_slot`은 DB에 저장된 슬롯 범위를 나타냅니다. 탐색기가 노드를 따라잡았는지 확인하려면 `current_slot`을 비콘 노드의 `/eth/v1/node/syncing` 응답에 있는 `data.head_slot`과 비교합니다. 같은 응답의 `sync_distance`는 노드 자체의 동기화 지연을 나타냅니다. 제네시스 전에는 블록 목록이 비어 있고 인덱서가 자동으로 재시도합니다.

종료 명령은 `docker compose down`입니다. PostgreSQL 볼륨은 유지되며 다음 실행 시 저장된 슬롯부터 수집을 이어갑니다.

### 환경 설정

Compose는 환경 변수 또는 저장소 루트의 `.env`에서 설정을 읽습니다. 예시는 [.env.example](.env.example)에 있습니다.

| 변수 | 기본값 | 용도 |
| --- | --- | --- |
| `BEACON_API_URL` | 빈 값 | API 컨테이너에서 접근할 수 있는 Beacon REST 기본 주소. 비워 두면 데모 모드로 실행합니다. |
| `NETWORK_NAME` / `CURRENCY_SYMBOL` | `Ethereum Mainnet` / `ETH` | 초기 네트워크 표시명과 통화 기호. |
| `INDEXER_BACKFILL_SLOTS` | `128` | 새 라이브 DB에서 최신 슬롯부터 얼마나 거슬러 올라가 수집할지 지정합니다. |
| `WEB_PORT` / `API_PORT` | `3002` / `8082` | 호스트 루프백 인터페이스에 바인딩할 웹·API 포트. |
| `WEB_ORIGIN` | `http://localhost:<WEB_PORT>` | 웹 서비스의 공개 origin. 리버스 프록시 뒤에서 서비스할 때는 공개 HTTPS origin을 지정합니다. |
| `MCP_ALLOWED_ORIGINS` | 빈 값 | MCP 호출을 허용할 추가 브라우저 origin 목록. 쉼표로 구분합니다. |
| `POSTGRES_PASSWORD` | `local-popcornscan` | 내부 DB 비밀번호. URL에 안전한 문자를 사용합니다. |

공개 운영 시 기본 Compose 파일과 Cloudflare 파일 사이에 `compose.production.yaml`을 추가합니다. 최초 실행 전에 `POSTGRES_PASSWORD`에 고유한 관리자 비밀번호를 설정합니다. 초기화 작업이 API·인덱서·마이그레이션 계정의 비밀번호를 각각 생성하고, 인덱서는 별도 서비스로 실행됩니다. 새 DB에서 제네시스부터 수집하려면 첫 실행 전에 `INDEXER_BACKFILL_SLOTS`를 현재 헤드 슬롯보다 크게 설정합니다.

### Cloudflare Access로 관리 콘솔 보호

Cloudflare에서 공개 호스트의 `/admin` 경로에 자체 호스팅 Access 앱을 만들고, 허용 정책에 관리자 이메일 주소를 지정합니다. 이메일 일회용 코드 등 로그인 수단을 활성화합니다. 원격 관리 Tunnel에서 이 호스트를 `http://web:3000`으로 연결하고 마지막 규칙을 `http_status:404`로 설정합니다.

서버의 비공개 `.env`에 `COMPOSE_FILE=compose.yaml:compose.production.yaml:compose.cloudflare.yaml`(Linux/macOS), HTTPS 공개 주소 `WEB_ORIGIN`, 팀 도메인 `CF_ACCESS_TEAM_DOMAIN`, 앱 대상 값 `CF_ACCESS_AUD`, 터널 연결 자격 증명 `CLOUDFLARE_TUNNEL_TOKEN`을 지정합니다. `docker compose up --build -d`로 실행한 뒤 프록시가 활성화된 DNS CNAME을 `<tunnel-id>.cfargotunnel.com`에 연결합니다. 관리자는 Access 인증 후 기존 PopcornScan 계정으로 로그인합니다. 웹 서버는 관리자 요청의 Access 토큰 서명을 확인합니다. 탐색기는 공개되며 MCP는 Bearer 토큰으로 인증합니다.

## 탐색기 데이터

| 화면 | 조회할 수 있는 내용 |
| --- | --- |
| 대시보드와 통계 | 최근 수집한 슬롯·에포크와 확정 슬롯·에포크, 검증인 수, 투표 지분, 24시간 참여율, 과거 측정값, 잔액 기준 상위 검증인. |
| 블록과 에포크 | 블록 제안·누락 슬롯, 관측된 포크, 블록·상태 루트, 제안자, 어테스테이션, 실행 블록 번호·해시·트랜잭션 수. |
| 예정 슬롯 | 제네시스 시각과 슬롯 주기로 계산한 예정 시각. 인덱싱이 뒤처지면 표시를 보류합니다. 이 화면에서는 제안자 배정을 제공하지 않습니다. |
| 검증인 | 공개키, 현재·유효 잔액, 활성·대기·종료 상태, 슬래싱 여부, 제안한 블록. |
| 예치 | 수집한 정식 비콘 블록에 포함된 예치와 실행 계층 예치 요청, 금액, 출금 자격 증명. 조회 범위는 해당 블록에 수록된 내역입니다. |
| 검색 | 슬롯·에포크 번호, 검증인 인덱스, 블록 루트, 검증인 공개키의 정확 일치 검색. 같은 숫자가 여러 유형과 일치하면 각각 표시합니다. |

인덱서는 블록의 부모 루트를 따라가며 누락 슬롯을 확인합니다. 체인 재구성을 관측하면 정식 체인을 갱신하고 교체된 블록도 루트로 조회할 수 있게 보존합니다. 실패한 배치는 다시 시도합니다. 에포크별 집계는 실제 수집 범위를 기준으로 합니다.

마지막 검증인 스냅샷 이후 체인의 확정 상태가 1시간 이상 전진하면 새 스냅샷을 수집합니다. 검증인 전체를 읽은 뒤 한꺼번에 반영합니다. 참여율과 투표 지분은 Lighthouse의 validator inclusion API 또는 Prysm의 validator participation API에서 읽습니다. 노드가 측정값을 제공하지 않으면 해당 항목은 비워 둡니다. [Beacon API 명세](https://ethereum.github.io/beacon-APIs/) · [Lighthouse 참여 지표 API](https://lighthouse-book.sigmaprime.io/api_validator_inclusion.html)

## 관리 콘솔과 에이전트

탐색기 하단에서 [관리 콘솔](http://localhost:3002/admin)을 엽니다. 첫 소유자 계정을 만들려면 호스트에서 다음 명령을 실행하고, 30분 안에 일회용 설정 링크를 열어 로그인 이름과 비밀번호를 지정합니다.

```sh
docker compose exec -T api popcornscan-api admin bootstrap
```

| 콘솔 메뉴 | 할 수 있는 일 |
| --- | --- |
| Branding | 사이트 제목, 네트워크 표시명, 통화 기호, 로고, 네트워크 아이콘, 파비콘을 미리 보고 게시하거나 이전 버전으로 복원합니다. |
| Network & RPC | 수집한 슬롯, 체인 식별자, 적용된 주소를 확인합니다. Beacon REST 주소를 별칭으로 등록하고 연결을 테스트한 뒤 라이브 DB에 적용합니다. |
| Agent connections | 연결별 권한·만료일·일일 변경 한도를 지정합니다. Bearer 토큰 발급·폐기, 연결 일시 중지·재개, OAuth 클라이언트 등록을 지원합니다. |
| Change proposals, Activity log, Administrators | 에이전트 제안을 검토해 승인·거절하고, 작업 기록을 조회하거나 계정과 역할을 관리합니다. |

`default` RPC는 `BEACON_API_URL`을 사용합니다. 전환 전에 인덱서가 새 노드의 제네시스와 슬롯 주기를 기존 체인과 대조하고, 새 노드가 저장된 슬롯까지 동기화됐는지 확인합니다. 약 5초 간격으로 설정 변경을 확인하며 슬롯·검증인·참여율 수집기를 함께 전환합니다. 실제 적용된 주소는 **Network & RPC**에서 확인할 수 있습니다.

에이전트는 소유자가 활성화한 연결의 Bearer 토큰을 사용하거나, 등록된 콜백으로 OAuth(PKCE S256) 인증을 거쳐 [Streamable HTTP MCP 엔드포인트](http://localhost:3002/mcp)에 연결합니다. 수행할 작업에 맞춰 권한을 지정합니다.

| 권한 | 허용하는 작업 |
| --- | --- |
| `monitor:read` | 상태와 운영 지표 조회. |
| `settings:read` | 설정 조회. |
| `settings:test` | 등록된 RPC 연결 테스트. |
| `settings:propose` | 특정 설정 버전에 대한 변경 제안. 소유자가 검토하고 승인하면 반영됩니다. |

## HTTP API

아래 경로는 모두 `/api` 접두사와 `GET` 메서드를 사용합니다. 블록·에포크·검증인·예치 목록은 `q` 검색과 `order=asc` 또는 `order=desc` 정렬을 지원합니다. 페이지 응답에는 `items`, `total`, `page`, `limit`이 포함됩니다. 페이지는 1부터 시작하며 페이지당 기본 25개, 최대 100개를 반환합니다.

| 경로 | 조회 내용 |
| --- | --- |
| `/health`, `/overview` | 저장된 체인 상태와 대시보드 데이터. |
| `/blocks`, `/blocks/{slot-or-root}` | `status`(proposed, skipped, forked), `epoch`, `proposer` 필터. 슬롯 번호로 정식 슬롯을, 루트로 정식·포크 블록을 조회합니다. |
| `/epochs`, `/epochs/{epoch}` | 에포크 목록과 상세. |
| `/validators`, `/validators/{index-or-pubkey}` | 검증인 목록과 상세. `status`로 필터링하거나 `sort=balance`로 잔액순 정렬을 합니다. |
| `/deposits` | `kind`, `slot`, `pubkey` 필터. `chart=1`을 추가하면 최근 일별 건수도 반환합니다. |
| `/statistics`, `/scheduled` | 과거 참여율·투표 지분 측정값 또는 예정 슬롯과 체인 시계 상태. |
| `/search?q=…` | 검색 결과의 유형, 식별자, 표시명. |
| `/branding`, `/branding/assets/{digest}` | 게시된 브랜드 설정과 해시별 WebP 이미지. |

## 로컬 개발

빌드 환경은 Node.js 24, Rust 1.97, PostgreSQL 16입니다. 아래 명령 블록은 각각 저장소 루트에서 실행합니다.

**프론트엔드.** 개발 서버는 기본적으로 `http://127.0.0.1:8082`에서 데이터를 읽습니다. 다른 API를 사용하려면 `API_BASE_URL`을 지정합니다. 빌드된 앱을 직접 서비스할 때는 브랜딩 이미지를 한 요청에 업로드할 수 있도록 `frontend/`에서 `BODY_SIZE_LIMIT=1M npm start`로 실행합니다.

```sh
cd frontend
npm ci
npm run check
npm run build
npm run dev
```

**백엔드.** `DATABASE_URL`을 설정한 뒤 `backend/`에서 `cargo run --locked`로 API를 시작합니다. 시작 시 SQLx 마이그레이션을 적용합니다. 기본 포트는 8080이고 `PORT`로 변경할 수 있습니다.

```sh
cd backend
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

라이브 인덱서 통합 테스트에는 일회용 데이터베이스를 만들 수 있는 PostgreSQL 테스트 계정이 필요합니다.

```sh
cd backend
DATABASE_URL=postgresql://user:password@localhost/postgres \
  cargo test --locked live_indexer -- --ignored
```
