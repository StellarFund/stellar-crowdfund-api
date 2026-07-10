interface DocHeaderProps {
  title: string;
  description?: string;
}

export default function DocHeader({ title, description }: DocHeaderProps) {
  return (
    <header className="mb-8 border-b border-slate-200 pb-6 dark:border-slate-800">
      <h1 className="text-3xl font-bold tracking-tight text-slate-900 dark:text-white">
        {title}
      </h1>
      {description && (
        <p className="mt-2 text-lg text-slate-600 dark:text-slate-400">
          {description}
        </p>
      )}
    </header>
  );
}
