import { createContext, useContext, useEffect, useState, type ReactNode } from "react";

export type Accent = "gold" | "ice" | "blue" | "green" | "red";
const KEY = "fixovsky-accent";
const Ctx = createContext<{ accent: Accent; setAccent: (a: Accent) => void } | null>(null);

export function StoreProvider({ children }: { children: ReactNode }) {
  const [accent, setAccent] = useState<Accent>(() => (localStorage.getItem(KEY) as Accent | null) ?? "gold");
  useEffect(() => {
    document.documentElement.dataset["accent"] = accent;
    localStorage.setItem(KEY, accent);
  }, [accent]);
  return <Ctx.Provider value={{ accent, setAccent }}>{children}</Ctx.Provider>;
}

export function useStore() {
  const v = useContext(Ctx);
  if (!v) throw new Error("useStore outside provider");
  return v;
}
