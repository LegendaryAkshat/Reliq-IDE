import { cn } from "@/lib/utils";

interface ProductBrandProps {
  size?: "sm" | "md" | "lg";
  showTagline?: boolean;
  tagline?: string;
  className?: string;
  glow?: boolean;
  /** Show only the LS monogram tile (for narrow chrome). */
  monogramOnly?: boolean;
}

const sizes = {
  sm: {
    tile: "h-7 w-7 rounded-md text-[10px]",
    title: "text-sm font-semibold",
    tagline: "text-[10px]",
    gap: "gap-2",
  },
  md: {
    tile: "h-12 w-12 rounded-xl text-base",
    title: "text-xl font-bold tracking-tight",
    tagline: "text-sm",
    gap: "gap-3",
  },
  lg: {
    tile: "h-24 w-24 rounded-2xl text-3xl",
    title: "text-display font-bold tracking-tight",
    tagline: "text-sm",
    gap: "gap-4",
  },
};

export function ProductBrand({
  size = "md",
  showTagline = false,
  tagline = "AI-native mainframe intelligence",
  className,
  glow = false,
  monogramOnly = false,
}: ProductBrandProps) {
  const s = sizes[size];

  const tile = (
    <div className="relative">
      {glow && (
        <>
          <div className="absolute -inset-8 rounded-full bg-interactive/[0.08] blur-2xl" />
          <div className="absolute -inset-3 rounded-3xl border border-interactive/20 animate-pulse-soft" />
        </>
      )}
      <div
        className={cn(
          "relative flex items-center justify-center bg-gradient-to-br from-white/[0.08] to-white/[0.02] font-bold text-cx-text ring-1 ring-white/10",
          s.tile,
          glow && "animate-glow-pulse",
        )}
      >
        LS
      </div>
    </div>
  );

  if (monogramOnly) {
    return <div className={cn("flex items-center justify-center", className)}>{tile}</div>;
  }

  return (
    <div className={cn("flex flex-col items-center", className)}>
      <div className={cn("relative flex items-center", s.gap, size === "lg" ? "flex-col" : "flex-row")}>
        {tile}
        <div className={cn(size === "lg" ? "text-center" : "")}>
          <span className={cn(s.title, "text-cx-text")}>Legacy Studio</span>
          {showTagline && <p className={cn(s.tagline, "mt-1 text-cx-muted")}>{tagline}</p>}
        </div>
      </div>
    </div>
  );
}
