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

const themes: Record<string, NodeTheme> = {
  program: {
    icon: Box,
    label: "Program",
    border: "from-blue-500/60 to-blue-400/20",
    bg: "bg-blue-500/10",
    glow: "shadow-[0_0_20px_rgba(59,130,246,0.25)]",
    accent: "#3b82f6",
  },
  called_program: {
    icon: Box,
    label: "Program",
    border: "from-blue-500/50 to-blue-400/15",
    bg: "bg-blue-500/8",
    glow: "shadow-[0_0_16px_rgba(59,130,246,0.2)]",
    accent: "#3b82f6",
  },
  copybook: {
    icon: FileText,
    label: "Copybook",
    border: "from-purple-500/60 to-purple-400/20",
    bg: "bg-purple-500/10",
    glow: "shadow-[0_0_20px_rgba(168,85,247,0.25)]",
    accent: "#a855f7",
  },
  variable: {
    icon: Circle,
    label: "Variable",
    border: "from-gray-500/50 to-gray-400/15",
    bg: "bg-gray-500/10",
    glow: "shadow-[0_0_12px_rgba(156,163,175,0.15)]",
    accent: "#9ca3af",
  },
  paragraph: {
    icon: GitBranch,
    label: "Paragraph",
    border: "from-orange-500/60 to-orange-400/20",
    bg: "bg-orange-500/10",
    glow: "shadow-[0_0_20px_rgba(249,115,22,0.25)]",
    accent: "#f97316",
  },
  table: {
    icon: Database,
    label: "DB2 Table",
    border: "from-green-500/60 to-green-400/20",
    bg: "bg-green-500/10",
    glow: "shadow-[0_0_20px_rgba(34,197,94,0.25)]",
    accent: "#22c55e",
  },
  sql_include: {
    icon: Database,
    label: "DB2",
    border: "from-green-500/50 to-green-400/15",
    bg: "bg-green-500/8",
    glow: "shadow-[0_0_16px_rgba(34,197,94,0.2)]",
    accent: "#22c55e",
  },
  dataset: {
    icon: Circle,
    label: "Dataset",
    border: "from-sky-500/60 to-sky-400/20",
    bg: "bg-sky-500/10",
    glow: "shadow-[0_0_20px_rgba(56,189,248,0.25)]",
    accent: "#38bdf8",
  },
  file: {
    icon: Database,
    label: "Dataset",
    border: "from-sky-500/50 to-sky-400/15",
    bg: "bg-sky-500/8",
    glow: "shadow-[0_0_16px_rgba(56,189,248,0.2)]",
    accent: "#38bdf8",
  },
  data_file: {
    icon: Database,
    label: "Dataset",
    border: "from-sky-500/50 to-sky-400/15",
    bg: "bg-sky-500/8",
    glow: "shadow-[0_0_16px_rgba(56,189,248,0.2)]",
    accent: "#38bdf8",
  },
  jcl_job: {
    icon: Square,
    label: "JCL",
    border: "from-yellow-500/60 to-yellow-400/20",
    bg: "bg-yellow-500/10",
    glow: "shadow-[0_0_20px_rgba(234,179,8,0.25)]",
    accent: "#eab308",
  },
  jcl_step: {
    icon: Square,
    label: "JCL Step",
    border: "from-yellow-500/50 to-yellow-400/15",
    bg: "bg-yellow-500/8",
    glow: "shadow-[0_0_16px_rgba(234,179,8,0.2)]",
    accent: "#eab308",
  },
  jcl_proc: {
    icon: Square,
    label: "JCL Proc",
    border: "from-yellow-500/50 to-yellow-400/15",
    bg: "bg-yellow-500/8",
    glow: "shadow-[0_0_16px_rgba(234,179,8,0.2)]",
    accent: "#eab308",
  },
  business_rule: {
    icon: Layers,
    label: "Business Rule",
    border: "from-pink-500/60 to-pink-400/20",
    bg: "bg-pink-500/10",
    glow: "shadow-[0_0_20px_rgba(236,72,153,0.25)]",
    accent: "#ec4899",
  },
  mq: {
    icon: MessageSquare,
    label: "MQ",
    border: "from-red-500/60 to-red-400/20",
    bg: "bg-red-500/10",
    glow: "shadow-[0_0_20px_rgba(239,68,68,0.25)]",
    accent: "#ef4444",
  },
  api: {
    icon: Globe,
    label: "API",
    border: "from-sky-500/60 to-sky-400/20",
    bg: "bg-sky-500/10",
    glow: "shadow-[0_0_20px_rgba(14,165,233,0.25)]",
    accent: "#0ea5e9",
  },
  cics_transaction: {
    icon: Hexagon,
    label: "CICS",
    border: "from-pink-500/50 to-pink-400/15",
    bg: "bg-pink-500/8",
    glow: "shadow-[0_0_16px_rgba(236,72,153,0.2)]",
    accent: "#ec4899",
  },
  cics_resource: {
    icon: Hexagon,
    label: "CICS",
    border: "from-pink-500/50 to-pink-400/15",
    bg: "bg-pink-500/8",
    glow: "shadow-[0_0_16px_rgba(236,72,153,0.2)]",
    accent: "#ec4899",
  },
  cluster: {
    icon: Layers,
    label: "Cluster",
    border: "from-white/20 to-white/5",
    bg: "bg-white/[0.04]",
    glow: "shadow-elevation-2",
    accent: "#0ea5e9",
  },
};

const defaultTheme: NodeTheme = {
  icon: Code2,
  label: "Entity",
  border: "from-white/20 to-white/5",
  bg: "bg-surface-raised/80",
  glow: "shadow-elevation-2",
  accent: "#8b95a8",
};

export function getNodeTheme(kind: string): NodeTheme {
  return themes[kind] ?? defaultTheme;
}

export function isCriticalHealth(health?: string): boolean {
  return health === "critical" || health === "warning";
}
