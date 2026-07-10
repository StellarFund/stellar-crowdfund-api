# Contributing to Stellar Crowdfund API + Docs

Thanks for helping improve the StellarFund documentation.

## Scope: contributors work in `docs/` only

**This repository contains two independent projects that happen to share a home:**
`api/` (the Rust indexing service) and `docs/` (this Next.js documentation site).

> [!IMPORTANT]
> **Community contributions are accepted for `docs/` only.** The `api/` directory is
> maintained exclusively by the StellarFund core team. Pull requests that touch anything
> under `api/` — including `Cargo.toml`, `Cargo.lock`, or any file under `api/src/` — will
> be closed without merging, regardless of the change's quality or intent.

Why: `api/` runs against live mainnet contracts and holds no funds itself, but a bug in its
event-parsing or indexing logic can misreport campaign state to everyone using it — the web
app, third-party integrations, and this documentation site all trust its output. Changes to
it go through the core team's own review and deployment process, outside of GitHub PRs.

If you believe you've found a bug in the API's *behavior* (not its docs), please open an
issue describing what you observed instead of a PR — see [Reporting API issues](#reporting-api-issues-not-prs)
below.

**If your PR touches only files under `docs/`, plus possibly the root `README.md`, you're
in the right place — read on.**

## What you can work on

Everything under [`docs/app/docs/`](./docs/app/docs) is fair game:

- Fixing typos, broken links, or outdated examples.
- Filling in gaps or expanding thin sections.
- Improving explanations, adding diagrams, or adding code examples in other languages.
- Improving shared doc components in [`docs/components/`](./docs/components) (`ApiEndpoint`,
  `CalloutBox`, `CodeBlock`, `DocHeader`, `Sidebar`) — as long as the change benefits
  documentation rendering and doesn't require API or contract changes.

Check open issues labeled [`docs`](../../issues?q=is%3Aissue+is%3Aopen+label%3Adocs) for
known gaps, or open one yourself before starting significant work so it doesn't overlap
with someone else's.

## Getting set up

```bash
git clone https://github.com/StellarFund/stellar-crowdfund-api.git
cd stellar-crowdfund-api/docs
npm install
npm run dev
```

The site runs at `http://localhost:3000`. You do **not** need to build or run `api/` to
work on documentation — the docs site has no runtime dependency on the API being up.

## Adding or editing a page

1. Doc pages live at `docs/app/docs/<section>/page.mdx` (and `docs/app/docs/<section>/<subsection>/page.mdx`
   for nested pages, e.g. `docs/app/docs/contracts/campaign/page.mdx`).
2. New pages need an entry in [`docs/lib/nav.ts`](./docs/lib/nav.ts) to show up in the sidebar.
3. Use the shared components already imported by existing pages instead of raw HTML:
   - `<DocHeader title="..." description="..." />` at the top of every page.
   - `<CalloutBox type="note" | "tip" | "warning" | "danger" title="...">…</CalloutBox>` for
     asides.
   - `<ApiEndpoint method="GET" path="/campaigns/:id" description="...">…</ApiEndpoint>` for
     REST endpoint references.
   - Fenced code blocks (` ```bash `, ` ```typescript `, etc.) render automatically through
     the shared `CodeBlock` component — no need to import it yourself.
4. Cross-reference related pages with normal Markdown links (`[Campaign contract](/docs/contracts/campaign)`).
   Anchors to headings use the heading's slug, e.g. `/docs/security#known-limitations`.

Before opening a PR:

```bash
cd docs
npm run typecheck
npm run lint
npm run build   # catches broken MDX and any page that fails to render
```

## Pull request checklist

- [ ] Changes are contained to `docs/` (and/or the root `README.md`).
- [ ] `npm run build` succeeds locally.
- [ ] New pages are linked from `docs/lib/nav.ts` and from at least one other relevant page.
- [ ] Code examples are accurate — if you're documenting an endpoint or contract function,
      the request/response shape or function signature matches what's already documented
      elsewhere in the site (the source of truth for API shapes is
      [`docs/app/docs/api`](./docs/app/docs/api); for contracts it's
      [`docs/app/docs/contracts`](./docs/app/docs/contracts)).

## Reporting API issues (not PRs)

If something in `api/`'s actual behavior looks wrong — an endpoint returns incorrect data,
the indexer misses events, etc. — open an issue with:

- The endpoint or behavior affected.
- What you expected vs. what you observed (include a `curl` example if possible).
- The network (testnet/mainnet) and, if relevant, the campaign or contract ID involved.

A core team member will triage it. Please don't attach a code fix — see
[Scope](#scope-contributors-work-in-docs-only) above.
