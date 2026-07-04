import { getDependencyEdgeColors, resolveDependencyAccent } from "@/design-system/graph/theme/nodeAccentTheme";
import { isGraphLightTheme } from "@/lib/graphTheme";
import {
  Box,
  FileText,
  Database,
  Hexagon,
  Square,
  Circle,
  Code2,
  Layers,
  MessageSquare,
  Globe,
  GitBranch,
  type LucideIcon,
} from "lucide-react";

export interface NodeTheme {
  icon: LucideIcon;
  label: string;
  border: string;
  bg: string;
  glow: string;
  accent: string;
}

const themes: Record<string, Omit<NodeTheme, "accent"> & { accentKind: string }> = {
  program: {
    icon: Box,
    label: "Program",
    border: "from-blue-500/40 to-blue-400/15",
    bg: "bg-blue-500/8",
    glow: "shadow-[0_0_16px_rgba(59,130,246,0.18)]",
    accentKind: "program",
  },
  called_program: {
    icon: Box,
    label: "Program",
    border: "from-blue-500/50 to-blue-400/15",
    bg: "bg-blue-500/8",
    glow: "shadow-[0_0_16px_rgba(59,130,246,0.2)]",
    accentKind: "called_program",
  },
  copybook: {
    icon: FileText,
    label: "Copybook",
    border: "from-purple-500/60 to-purple-400/20",
    bg: "bg-purple-500/10",
    glow: "shadow-[0_0_20px_rgba(168,85,247,0.25)]",
    accentKind: "copybook",
  },
  variable: {
    icon: Circle,
    label: "Variable",
    border: "from-gray-500/50 to-gray-400/15",
    bg: "bg-gray-500/10",
    glow: "shadow-[0_0_12px_rgba(156,163,175,0.15)]",
    accentKind: "variable",
  },
  paragraph: {
    icon: GitBranch,
    label: "Paragraph",
    border: "from-orange-500/60 to-orange-400/20",
    bg: "bg-orange-500/10",
    glow: "shadow-[0_0_20px_rgba(249,115,22,0.25)]",
    accentKind: "paragraph",
  },
  table: {
    icon: Database,
    label: "DB2 Table",
    border: "from-green-500/60 to-green-400/20",
    bg: "bg-green-500/10",
    glow: "shadow-[0_0_20px_rgba(34,197,94,0.25)]",
    accentKind: "table",
  },
  sql_include: {
    icon: Database,
    label: "DB2",
    border: "from-green-500/50 to-green-400/15",
    bg: "bg-green-500/8",
    glow: "shadow-[0_0_16px_rgba(34,197,94,0.2)]",
    accentKind: "sql_include",
  },
  dataset: {
    icon: Circle,
    label: "Dataset",
    border: "from-indigo-500/60 to-indigo-400/20",
    bg: "bg-indigo-500/10",
    glow: "shadow-[0_0_20px_rgba(129,140,248,0.25)]",
    accentKind: "dataset",
  },
  file: {
    icon: Database,
    label: "Dataset",
    border: "from-indigo-500/50 to-indigo-400/15",
    bg: "bg-indigo-500/8",
    glow: "shadow-[0_0_16px_rgba(129,140,248,0.2)]",
    accentKind: "file",
  },
  data_file: {
    icon: Database,
    label: "Dataset",
    border: "from-indigo-500/50 to-indigo-400/15",
    bg: "bg-indigo-500/8",
    glow: "shadow-[0_0_16px_rgba(129,140,248,0.2)]",
    accentKind: "data_file",
  },
  jcl_job: {
    icon: Square,
    label: "JCL",
    border: "from-yellow-500/60 to-yellow-400/20",
    bg: "bg-yellow-500/10",
    glow: "shadow-[0_0_20px_rgba(234,179,8,0.25)]",
    accentKind: "jcl_job",
  },
  jcl_step: {
    icon: Square,
    label: "JCL Step",
    border: "from-yellow-500/50 to-yellow-400/15",
    bg: "bg-yellow-500/8",
    glow: "shadow-[0_0_16px_rgba(234,179,8,0.2)]",
    accentKind: "jcl_step",
  },
  jcl_proc: {
    icon: Square,
    label: "JCL Proc",
    border: "from-yellow-500/50 to-yellow-400/15",
    bg: "bg-yellow-500/8",
    glow: "shadow-[0_0_16px_rgba(234,179,8,0.2)]",
    accentKind: "jcl_proc",
  },
  business_rule: {
    icon: Layers,
    label: "Business Rule",
    border: "from-pink-500/60 to-pink-400/20",
    bg: "bg-pink-500/10",
    glow: "shadow-[0_0_20px_rgba(236,72,153,0.25)]",
    accentKind: "business_rule",
  },
  mq: {
    icon: MessageSquare,
    label: "MQ",
    border: "from-red-500/60 to-red-400/20",
    bg: "bg-red-500/10",
    glow: "shadow-[0_0_20px_rgba(239,68,68,0.25)]",
    accentKind: "mq",
  },
  api: {
    icon: Globe,
    label: "API",
    border: "from-indigo-500/60 to-indigo-400/20",
    bg: "bg-indigo-500/10",
    glow: "shadow-[0_0_20px_rgba(129,140,248,0.25)]",
    accentKind: "api",
  },
  cics_transaction: {
    icon: Hexagon,
    label: "CICS",
    border: "from-pink-500/50 to-pink-400/15",
    bg: "bg-pink-500/8",
    glow: "shadow-[0_0_16px_rgba(236,72,153,0.2)]",
    accentKind: "cics_transaction",
  },
  cics_resource: {
    icon: Hexagon,
    label: "CICS",
    border: "from-pink-500/50 to-pink-400/15",
    bg: "bg-pink-500/8",
    glow: "shadow-[0_0_16px_rgba(236,72,153,0.2)]",
    accentKind: "cics_resource",
  },
  cluster: {
    icon: Layers,
    label: "Cluster",
    border: "from-[var(--overlay-strong)] to-[var(--overlay-subtle)]",
    bg: "bg-overlay-hover",
    glow: "shadow-elevation-2",
    accentKind: "cluster",
  },
};

const defaultThemeBase = {
  icon: Code2,
  label: "Entity",
  border: "from-[var(--overlay-strong)] to-[var(--overlay-subtle)]",
  bg: "bg-surface-raised/80",
  glow: "shadow-elevation-2",
  accentKind: "default",
};

export function getNodeTheme(kind: string): NodeTheme {
  const base = themes[kind] ?? defaultThemeBase;
  const accent = resolveDependencyAccent(base.accentKind === "default" ? kind : base.accentKind);
  const themed = {
    icon: base.icon,
    label: base.label,
    border: base.border,
    bg: base.bg,
    glow: base.glow,
    accent,
  };
  if (!isGraphLightTheme()) return themed;
  return {
    ...themed,
    bg: themed.bg.replace(/\/8\b/g, "/14").replace(/\/10\b/g, "/16").replace(/\/12\b/g, "/18"),
    border: themed.border.replace(/\/15\b/g, "/22").replace(/\/20\b/g, "/28").replace(/\/40\b/g, "/50"),
  };
}

export function isCriticalHealth(health?: string): boolean {
  return health === "critical" || health === "warning";
}

export function getDependencyEdgeLegendColors() {
  const colors = getDependencyEdgeColors();
  return [
    { key: "Calls", color: colors.calls },
    { key: "Uses", color: colors.uses },
    { key: "Reads", color: colors.reads },
    { key: "Writes", color: colors.writes },
    { key: "Executes", color: colors.executes },
    { key: "Includes", color: colors.includes },
  ] as const;
}
