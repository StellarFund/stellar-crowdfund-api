# Stellar Crowdfund API + Docs

A combined repository for the StellarFund platform's backend and documentation:

- **[`api/`](./api)** — a Rust/Axum REST API that indexes StellarFund crowdfunding campaign
  activity from the Stellar network by polling [Horizon](https://developers.stellar.org/docs/data/horizon)
  and decoding Soroban contract events. Maintained exclusively by the core team.
- **[`docs/`](./docs)** — a Next.js 14 documentation site covering the entire StellarFund
  platform: contracts, the REST API, the web app, and integration guides. Open to
  contributors — see [CONTRIBUTING.md](./CONTRIBUTING.md).

Part of the [StellarFund](https://github.com/StellarFund) GitHub organization.

## Repository layout

```
stellar-crowdfund-api/
├── api/    # Rust REST API — maintainer-only, see api/Cargo.toml
├── docs/   # Next.js documentation site — contributors work here
├── CONTRIBUTING.md
└── README.md
```

## `api/` — REST API

Rust + [Axum](https://github.com/tokio-rs/axum) + Tokio. Exposes read-only endpoints over
campaign, backer, milestone, and platform-wide data assembled by an in-process indexer that
polls Horizon every 10 seconds for transactions touching the registry contract and any
campaign contracts it has deployed.

### Endpoints

| Method | Path | Description |
|---|---|---|
| `GET` | `/campaigns` | All campaigns, with status, amount raised, and backer count |
| `GET` | `/campaigns/:id` | Full campaign detail, including milestones |
| `GET` | `/campaigns/:id/milestones` | A campaign's milestone schedule and status |
| `GET` | `/campaigns/:id/contributions` | Every contribution made to a campaign |
| `GET` | `/backers/:address` | Every campaign an address has backed |
| `GET` | `/stats` | Platform-wide totals |

Full request/response documentation: [`docs/app/docs/api`](./docs/app/docs/api), published
at `/docs/api/overview` on the docs site.

### Running locally

```bash
cd api
cp .env.example .env   # set REGISTRY_CONTRACT_ID at minimum
cargo run
```

Environment variables (see [`api/.env.example`](./api/.env.example)):

| Variable | Default | Description |
|---|---|---|
| `HORIZON_URL` | `https://horizon-testnet.stellar.org` | Horizon instance to poll |
| `REGISTRY_CONTRACT_ID` | *(none — required)* | The deployed registry contract address to watch |
| `POLL_INTERVAL_SECS` | `10` | How often the indexer polls Horizon |
| `BIND_ADDR` | `0.0.0.0:8080` | Address the HTTP server binds to |

```bash
cargo test      # (add tests under api/src as coverage grows)
cargo clippy --all-targets
cargo fmt
```

## Stellar integration

### Network

The indexer talks to Horizon only (no direct Soroban RPC calls — event data
comes from `result_meta_xdr` on each transaction, decoded with `stellar-xdr`).

| | Testnet | Mainnet |
|---|---|---|
| `HORIZON_URL` | `https://horizon-testnet.stellar.org` (default) | `https://horizon.stellar.org` |
| Status | Contracts deployed (see below) | Not yet deployed |

### How event decoding works

[`api/src/indexer/mod.rs`](./api/src/indexer/mod.rs) polls
`GET {HORIZON_URL}/transactions?cursor=...&order=asc` every
`POLL_INTERVAL_SECS`, and for each successful transaction:

1. Decodes `result_meta_xdr` with `stellar_xdr::curr::TransactionMeta::from_xdr_base64`.
2. Pulls `Vec<ContractEvent>` out of the `V3` variant's `soroban_meta`.
3. For each event whose `contract_id` (strkey-encoded via `stellar-strkey`)
   is in the indexer's watch set, decodes the event's topics/data
   (`ScVal` → JSON) with a generic `scval_to_json` converter, and dispatches
   on the first topic as an event name (`"campaign_created"`,
   `"contribution"`, `"milestone_approved"`, ...).

### ⚠️ Known integration gap vs. the deployed contracts

**This indexer's event schema was designed before the
[`stellar-crowdfund-contracts`](https://github.com/StellarFund/stellar-crowdfund-contracts)
repo's real architecture existed, and the two don't match.** Setting
`REGISTRY_CONTRACT_ID` to the real deployed
[`registry`](https://github.com/StellarFund/stellar-crowdfund-contracts#deployed-contracts-testnet)
contract ID today will run without errors but **index nothing**, because:

- The indexer assumes a factory pattern — a registry that deploys one new
  contract per campaign, discovered from a `campaign_created` event and
  added to the watch set at runtime. The real contracts are **four fixed,
  singleton contracts** (`campaign`, `escrow`, `milestone`, `registry`),
  all of whose addresses are already known upfront from
  [DEPLOYMENTS.md](https://github.com/StellarFund/stellar-crowdfund-contracts/blob/main/DEPLOYMENTS.md) —
  nothing needs to be "discovered."
- The indexer listens for long, descriptive topic names
  (`campaign_created`, `contribution`, `milestone_approved`, `refund`).
  The real contracts publish short `symbol_short!` topics instead — e.g.
  `create`, `raised`, `funded` on `campaign`; `register`, `contrib`,
  `release`, `refundbk` on `escrow`; `submit`, `approve`, `released` on
  `milestone`; `register`, `stats`, `complete` on `registry`. Full table:
  [contracts repo README § On-chain events](https://github.com/StellarFund/stellar-crowdfund-contracts#on-chain-events).
- Campaigns are keyed by a `u64` (`CampaignRecord.id` would need to become
  a number, not the free-form `String` this indexer currently uses), and
  a single logical campaign's events are split across all four fixed
  contract addresses rather than one per-campaign contract.

Fixing this means: watch all four fixed contract IDs (new config, one var
per contract instead of a single `REGISTRY_CONTRACT_ID`), remap
`apply_event`'s topic matching to the real short symbols per contract, and
switch campaign identity to `u64`. See the
[contracts repo's "off-chain orchestrator" note](https://github.com/StellarFund/stellar-crowdfund-contracts#the-off-chain-orchestrator-gap)
too — this indexer is also the natural home for the *write* side of that
gap (calling admin-gated sync functions like `escrow.register_campaign`
after `campaign.create_campaign`), which doesn't exist anywhere yet.

Until this is reconciled, treat every endpoint's example response in the
[API reference](./docs/app/docs/api) as illustrative of the *shape*, not as
data you'll actually see back from a `REGISTRY_CONTRACT_ID` pointed at the
real testnet deployment.

## Sister repos

- Contracts: [StellarFund/stellar-crowdfund-contracts](https://github.com/StellarFund/stellar-crowdfund-contracts)
- Web app: [StellarFund/stellar-crowdfund-web](https://github.com/StellarFund/stellar-crowdfund-web)

## `docs/` — Documentation site

Next.js 14 (App Router) + TypeScript + Tailwind CSS + MDX.

```bash
cd docs
npm install
npm run dev      # http://localhost:3000
npm run build
npm run typecheck
```

Content lives in `docs/app/docs/**/page.mdx`; shared components (`ApiEndpoint`,
`CalloutBox`, `CodeBlock`, `DocHeader`, `Sidebar`) live in `docs/components`. Add a page to
the sidebar by adding it to `docs/lib/nav.ts`.

## Contributing

Contributors work exclusively in `docs/` — see [CONTRIBUTING.md](./CONTRIBUTING.md) for the
full policy and a walkthrough of adding a doc page.

## License

See [LICENSE](./LICENSE).
