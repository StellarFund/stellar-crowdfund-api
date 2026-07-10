export interface NavLink {
  title: string;
  href: string;
}

export interface NavSection {
  title: string;
  items: NavLink[];
}

/**
 * Single source of truth for the docs sidebar. Add a page here after
 * creating its `page.mdx` so it shows up in navigation.
 */
export const nav: NavSection[] = [
  {
    title: "Getting Started",
    items: [{ title: "Introduction", href: "/docs/getting-started" }],
  },
  {
    title: "Contracts",
    items: [
      { title: "Registry", href: "/docs/contracts/registry" },
      { title: "Campaign", href: "/docs/contracts/campaign" },
      { title: "Escrow", href: "/docs/contracts/escrow" },
      { title: "Milestone", href: "/docs/contracts/milestone" },
    ],
  },
  {
    title: "API Reference",
    items: [
      { title: "Overview", href: "/docs/api/overview" },
      { title: "Campaigns", href: "/docs/api/campaigns" },
      { title: "Backers", href: "/docs/api/backers" },
      { title: "Milestones", href: "/docs/api/milestones" },
      { title: "Stats", href: "/docs/api/stats" },
    ],
  },
  {
    title: "Web App",
    items: [{ title: "User Guide", href: "/docs/web-app" }],
  },
  {
    title: "Integration",
    items: [{ title: "Building on StellarFund", href: "/docs/integration" }],
  },
  {
    title: "Security",
    items: [{ title: "Security Model", href: "/docs/security" }],
  },
];

export const flatNav: NavLink[] = nav.flatMap((section) => section.items);
