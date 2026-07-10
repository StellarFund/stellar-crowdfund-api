import type { ReactNode } from "react";

type CalloutType = "note" | "tip" | "warning" | "danger";

interface CalloutBoxProps {
  type?: CalloutType;
  title?: string;
  children: ReactNode;
}

const STYLES: Record<CalloutType, { icon: string; classes: string }> = {
  note: {
    icon: "ℹ️",
    classes:
      "border-brand-200 bg-brand-50 text-brand-900 dark:border-brand-800/60 dark:bg-brand-900/20 dark:text-brand-100",
  },
  tip: {
    icon: "💡",
    classes:
      "border-emerald-200 bg-emerald-50 text-emerald-900 dark:border-emerald-800/60 dark:bg-emerald-900/20 dark:text-emerald-100",
  },
  warning: {
    icon: "⚠️",
    classes:
      "border-amber-200 bg-amber-50 text-amber-900 dark:border-amber-800/60 dark:bg-amber-900/20 dark:text-amber-100",
  },
  danger: {
    icon: "🚫",
    classes:
      "border-red-200 bg-red-50 text-red-900 dark:border-red-800/60 dark:bg-red-900/20 dark:text-red-100",
  },
};

export default function CalloutBox({ type = "note", title, children }: CalloutBoxProps) {
  const style = STYLES[type];

  return (
    <div className={`my-4 rounded-lg border px-4 py-3 ${style.classes}`} role="note">
      <div className="flex gap-2">
        <span aria-hidden="true">{style.icon}</span>
        <div className="min-w-0 flex-1">
          {title && <p className="mb-1 font-semibold">{title}</p>}
          <div className="text-sm leading-relaxed [&>p]:m-0">{children}</div>
        </div>
      </div>
    </div>
  );
}
