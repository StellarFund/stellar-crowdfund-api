"use client";

import { useState, isValidElement, type ReactNode } from "react";

interface CodeBlockProps {
  children: ReactNode;
  /** Optional explicit language override; otherwise inferred from `language-*` className. */
  language?: string;
  /** Optional filename/title shown above the code, e.g. "curl". */
  title?: string;
}

function extractText(node: ReactNode): string {
  if (typeof node === "string") return node;
  if (typeof node === "number") return String(node);
  if (Array.isArray(node)) return node.map(extractText).join("");
  if (isValidElement<{ children?: ReactNode }>(node)) {
    return extractText(node.props.children);
  }
  return "";
}

function inferLanguage(node: ReactNode): string | undefined {
  if (isValidElement<{ className?: string }>(node)) {
    const match = node.props.className?.match(/language-(\w+)/);
    if (match) return match[1];
  }
  return undefined;
}

/**
 * Used both as the global override for MDX fenced code blocks (via
 * mdx-components.tsx) and directly in docs pages for curl / JSON examples.
 */
export default function CodeBlock({ children, language, title }: CodeBlockProps) {
  const [copied, setCopied] = useState(false);
  const codeElement = Array.isArray(children) ? children[0] : children;
  const text = extractText(codeElement ?? children).replace(/\n$/, "");
  const lang = language ?? inferLanguage(codeElement) ?? "text";

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      // Clipboard API unavailable (e.g. insecure context) — fail silently.
    }
  };

  return (
    <div className="my-4 overflow-hidden rounded-lg border border-slate-200 bg-slate-950 dark:border-slate-800">
      <div className="flex items-center justify-between border-b border-slate-800 px-4 py-1.5">
        <span className="font-mono text-xs text-slate-400">{title ?? lang}</span>
        <button
          type="button"
          onClick={handleCopy}
          aria-label="Copy code to clipboard"
          className="rounded-md border border-slate-700 bg-slate-900 px-2 py-0.5 text-xs text-slate-300 transition-colors hover:bg-slate-800"
        >
          {copied ? "Copied" : "Copy"}
        </button>
      </div>
      <pre className="overflow-x-auto p-4 text-sm leading-relaxed text-slate-100">
        <code>{text}</code>
      </pre>
    </div>
  );
}
