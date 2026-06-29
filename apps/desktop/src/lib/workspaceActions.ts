import type { TreeGroup } from "@/api/client";
import type { OpenTab } from "@/stores/workspaceStore";

const EXT_BY_KIND: Record<string, string[]> = {
  program: ["cbl", "cob", "cobol"],
  copybook: ["cpy", "copy"],
  jcl: ["jcl", "proc"],
  jcl_job: ["jcl", "proc"],
  dataset: ["dat", "vsam"],
};

export function findFileInTree(
  groups: TreeGroup[] | undefined,
  entityName: string,
  kind?: string,
): { path: string; name: string; ext: string } | null {
  if (!groups?.length) return null;
  const base = entityName.replace(/\.[^.]+$/, "").toUpperCase();
  const preferredExts = kind ? EXT_BY_KIND[kind] ?? [] : [];

  for (const g of groups) {
    if (preferredExts.length && !preferredExts.includes(g.ext)) continue;
    for (const f of g.files) {
      const stem = f.name.replace(/\.[^.]+$/, "").toUpperCase();
      if (stem === base || f.name.toUpperCase() === entityName.toUpperCase()) {
        return { path: f.path, name: f.name, ext: g.ext };
      }
    }
  }

  for (const g of groups) {
    for (const f of g.files) {
      const stem = f.name.replace(/\.[^.]+$/, "").toUpperCase();
      if (stem === base || f.name.toUpperCase().includes(base)) {
        return { path: f.path, name: f.name, ext: g.ext };
      }
    }
  }

  return null;
}

export function openEntityInEditor(
  groups: TreeGroup[] | undefined,
  entityName: string,
  kind: string,
  openFile: (tab: OpenTab) => void,
): boolean {
  const match = findFileInTree(groups, entityName, kind);
  if (!match) return false;
  openFile(match);
  return true;
}

export function programDocMarkdown(name: string, intel: Record<string, unknown> | undefined): string {
  const lines = [
    `# ${name}`,
    "",
    `**Business purpose:** ${String(intel?.business_purpose ?? "—")}`,
    "",
    `**Owner:** ${String(intel?.owner ?? "—")}`,
    `**Modified:** ${String(intel?.modified ?? "—")}`,
    `**Criticality:** ${String(intel?.criticality ?? "—")}`,
    `**Risk:** ${String(intel?.risk ?? "—")}`,
    "",
    "## AI Summary",
    "",
    String(intel?.ai_summary ?? "—"),
    "",
    "## Dependencies",
    "",
  ];
  const deps = (intel?.impact as { dependencies?: { to_name: string; rel_type: string }[] })?.dependencies ?? [];
  for (const d of deps) {
    lines.push(`- ${d.rel_type} → ${d.to_name}`);
  }
  return lines.join("\n");
}
