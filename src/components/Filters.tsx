import { cn } from "@/lib/utils";

export function Filters({ value, onChange, options }: { value: string; onChange: (v: string) => void; options: string[] }) {
  return (
    <div className="flex flex-wrap gap-2">
      {options.map((o) => (
        <button key={o} aria-pressed={value === o} onClick={() => onChange(o)}
          className={cn("rounded-full px-4 py-1.5 text-sm", value === o ? "bg-primary text-primary-foreground" : "bg-raised hover:bg-hover")}>{o}</button>
      ))}
    </div>
  );
}
