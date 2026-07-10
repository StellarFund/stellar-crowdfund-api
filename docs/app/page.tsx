import Link from "next/link";

const SECTIONS = [
  {
    title: "Getting Started",
    description: "What StellarFund is, prerequisites, and backing your first campaign in five minutes.",
    href: "/docs/getting-started",
  },
  {
    title: "Contracts",
    description: "Reference for the registry, campaign, escrow, and milestone Soroban contracts.",
    href: "/docs/contracts/registry",
  },
  {
    title: "API Reference",
    description: "REST endpoints for querying campaigns, backers, milestones, and platform stats.",
    href: "/docs/api/overview",
  },
  {
    title: "Web App Guide",
    description: "Connect a wallet, create a campaign, back a project, and submit milestone proof.",
    href: "/docs/web-app",
  },
  {
    title: "Integration Guide",
    description: "Query the API and contracts from your own project, with TypeScript examples.",
    href: "/docs/integration",
  },
  {
    title: "Security",
    description: "Auth model, known limitations, and an audit checklist for campaign creators.",
    href: "/docs/security",
  },
];

export default function Home() {
  return (
    <div>
      <div className="mx-auto max-w-3xl py-12 text-center">
        <h1 className="text-4xl font-bold tracking-tight text-slate-900 dark:text-white sm:text-5xl">
          StellarFund Documentation
        </h1>
        <p className="mt-4 text-lg text-slate-600 dark:text-slate-400">
          Everything you need to back a campaign, build on the StellarFund contracts, or
          integrate the indexing API into your own product.
        </p>
        <div className="mt-8 flex justify-center gap-3">
          <Link
            href="/docs/getting-started"
            className="rounded-lg bg-brand-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-brand-700"
          >
            Get started
          </Link>
          <Link
            href="/docs/api/overview"
            className="rounded-lg border border-slate-300 px-5 py-2.5 text-sm font-semibold text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-900"
          >
            API reference
          </Link>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-4 py-6 sm:grid-cols-2 lg:grid-cols-3">
        {SECTIONS.map((section) => (
          <Link
            key={section.href}
            href={section.href}
            className="rounded-lg border border-slate-200 p-5 transition-colors hover:border-brand-300 hover:bg-brand-50/50 dark:border-slate-800 dark:hover:border-brand-800 dark:hover:bg-brand-900/10"
          >
            <h2 className="font-semibold text-slate-900 dark:text-white">{section.title}</h2>
            <p className="mt-1.5 text-sm text-slate-600 dark:text-slate-400">
              {section.description}
            </p>
          </Link>
        ))}
      </div>
    </div>
  );
}
