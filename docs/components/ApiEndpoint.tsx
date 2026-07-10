import type { ReactNode } from "react";

type HttpMethod = "GET" | "POST" | "PUT" | "PATCH" | "DELETE";

interface ApiEndpointProps {
  method: HttpMethod;
  path: string;
  description?: string;
  children?: ReactNode;
}

const METHOD_COLORS: Record<HttpMethod, string> = {
  GET: "bg-emerald-100 text-emerald-800 dark:bg-emerald-900/40 dark:text-emerald-300",
  POST: "bg-brand-100 text-brand-800 dark:bg-brand-900/40 dark:text-brand-300",
  PUT: "bg-amber-100 text-amber-800 dark:bg-amber-900/40 dark:text-amber-300",
  PATCH: "bg-amber-100 text-amber-800 dark:bg-amber-900/40 dark:text-amber-300",
  DELETE: "bg-red-100 text-red-800 dark:bg-red-900/40 dark:text-red-300",
};

/** Reference card for a single REST endpoint, used throughout the API docs. */
export default function ApiEndpoint({ method, path, description, children }: ApiEndpointProps) {
  return (
    <div className="my-6 rounded-lg border border-slate-200 dark:border-slate-800">
      <div className="flex flex-wrap items-center gap-3 border-b border-slate-200 bg-slate-50 px-4 py-3 dark:border-slate-800 dark:bg-slate-900/60">
        <span
          className={`rounded px-2 py-0.5 font-mono text-xs font-bold tracking-wide ${METHOD_COLORS[method]}`}
        >
          {method}
        </span>
        <code className="font-mono text-sm text-slate-800 dark:text-slate-200">{path}</code>
      </div>
      {description && (
        <p className="border-b border-slate-200 px-4 py-3 text-sm text-slate-600 dark:border-slate-800 dark:text-slate-400">
          {description}
        </p>
      )}
      {children && <div className="px-4 py-4">{children}</div>}
    </div>
  );
}
