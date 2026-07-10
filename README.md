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
stellar-crowdfund-api-docs/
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
