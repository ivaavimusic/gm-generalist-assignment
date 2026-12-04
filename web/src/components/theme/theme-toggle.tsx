"use client";

import { MoonIcon, SunIcon } from "lucide-react";
import { useTheme } from "next-themes";
import { useSyncExternalStore } from "react";
import { Button } from "@/components/ui/button";

const noop = () => () => {};

/** Light and dark switch. The icon waits for the client so it matches the theme next-themes resolved. */
export function ThemeToggle() {
  const { resolvedTheme, setTheme } = useTheme();
  const mounted = useSyncExternalStore(noop, () => true, () => false);
  // until mounted the theme is unknown on the server: render the light state on both sides
  const dark = mounted && resolvedTheme === "dark";
  const label = dark ? "Light mode" : "Dark mode";
  return (
    <Button variant="ghost" className="rail-tool" aria-label={label} onClick={() => setTheme(dark ? "light" : "dark")}>
      {dark ? <SunIcon /> : <MoonIcon />}
      <span className="rail-label">{label}</span>
    </Button>
  );
}
