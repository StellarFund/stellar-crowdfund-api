import type { Metadata } from "next";
import Link from "next/link";
import Sidebar from "@/components/Sidebar";
import "./globals.css";

export const metadata: Metadata = {
  title: {
    default: "StellarFund Docs",
    template: "%s · StellarFund Docs",
  },
  description:
    "Documentation for the StellarFund crowdfunding platform: smart contracts, REST API, web app, and integration guides.",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en" suppressHydrationWarning>
      <body>
        <header className="sticky top-0 z-40 flex h-16 items-center justify-between border-b border-slate-200 bg-white/80 px-6 backdrop-blur dark:border-slate-800 dark:bg-slate-950/80">
          <Link href="/" className="flex items-center gap-2 font-semibold text-slate-900 dark:text-white">
            <span className="flex h-7 w-7 items-center justify-center rounded-md bg-brand-600 text-sm font-bold text-white">
              SF
            </span>
            StellarFund Docs
          </Link>
          <nav className="flex items-center gap-4 text-sm text-slate-600 dark:text-slate-400">
            <Link href="/docs/getting-started" className="hover:text-slate-900 dark:hover:text-white">
              Get started
            </Link>
            <Link href="/docs/api/overview" className="hover:text-slate-900 dark:hover:text-white">
              API
            </Link>
            <a
              href="https://github.com/StellarFund/stellar-crowdfund-api"
              target="_blank"
              rel="noreferrer"
              className="hover:text-slate-900 dark:hover:text-white"
            >
              GitHub
            </a>
          </nav>
        </header>
        <div className="mx-auto flex max-w-7xl">
          <Sidebar />
          <main className="min-w-0 flex-1 px-6 py-10 lg:px-10">{children}</main>
        </div>
      </body>
    </html>
  );
}
