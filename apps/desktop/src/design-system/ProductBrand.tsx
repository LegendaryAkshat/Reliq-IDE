import { ReliqLogo } from "@reliq/icons";
import { APPLICATION_NAME, APPLICATION_TAGLINE } from "@reliq/shared";

import { cn } from "@/lib/utils";

interface ProductBrandProps {
  size?: "sm" | "md" | "lg";
  showTagline?: boolean;
  tagline?: string;
  className?: string;
  glow?: boolean;
  /** Show only the Reliq logo (activity bar, title bar icon). */
  logoOnly?: boolean;
  /** @deprecated Use logoOnly */
  monogramOnly?: boolean;
}

const sizes = {
  sm: {
    tile: "h-7 w-7 rounded-md",
    logo: 28,
    title: "text-sm font-semibold",
    tagline: "text-[10px]",
    gap: "gap-2",
  },
  md: {
    tile: "h-12 w-12 rounded-xl",
    logo: 48,
    title: "text-xl font-bold tracking-tight",
    tagline: "text-sm",
    gap: "gap-3",
  },
  lg: {
    tile: "h-20 w-20 rounded-2xl",
    logo: 80,
    title: "text-display font-bold tracking-tight",
    tagline: "text-sm",
    gap: "gap-4",
  },
};

export function ProductBrand({
  size = "md",
  showTagline = false,
  tagline = APPLICATION_TAGLINE,
  className,
  glow = false,
  logoOnly = false,
  monogramOnly = false,
}: ProductBrandProps) {
  const s = sizes[size];
  const iconOnly = logoOnly || monogramOnly;

  const tile = (
    <div className="relative shrink-0">
      {glow && (
        <>
          <div className="absolute -inset-8 rounded-full bg-interactive/[0.08] blur-2xl" />
          <div className="absolute -inset-3 rounded-3xl border border-interactive/20 animate-pulse-soft" />
        </>
      )}
      <div
        className={cn(
          "relative flex items-center justify-center overflow-hidden bg-surface-raised shadow-elevation-1 ring-1 ring-[var(--overlay-border)]",
          s.tile,
          glow && "animate-glow-pulse",
        )}
      >
        <ReliqLogo size={s.logo} alt={APPLICATION_NAME} className="h-[88%] w-[88%] object-contain" />
      </div>
    </div>
  );

  if (iconOnly) {
    return <div className={cn("flex items-center justify-center", className)}>{tile}</div>;
  }

  return (
    <div className={cn("flex flex-col items-center", className)}>
      <div className={cn("relative flex items-center", s.gap, size === "lg" ? "flex-col" : "flex-row")}>
        {tile}
        <div className={cn(size === "lg" ? "text-center" : "")}>
          <span className={cn(s.title, "text-cx-text")}>{APPLICATION_NAME}</span>
          {showTagline && <p className={cn(s.tagline, "mt-1 text-cx-muted")}>{tagline}</p>}
        </div>
      </div>
    </div>
  );
}
