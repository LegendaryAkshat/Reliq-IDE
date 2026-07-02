import type { TreeGroup } from "@/api/client";

export const PROGRAM_NAV_SECTIONS = [
  { id: "cobol", label: "COBOL Programs", exts: new Set(["cbl", "cob", "cobol", "sqb"]) },
  { id: "jcl", label: "JCL Jobs", exts: new Set(["jcl"]) },
  { id: "jcl-proc", label: "JCL Procedures", exts: new Set(["prc", "proc"]) },
] as const;

export function entityKindForProgramNav(ext: string): string {
  const e = ext.toLowerCase();
  if (e === "jcl") return "jcl_job";
  if (e === "prc" || e === "proc") return "jcl_proc";
  return "program";
}

export function programNameFromFile(fileName: string): string {
  return fileName.replace(/\.[^.]+$/, "").toUpperCase();
}

export function filterProgramNavGroups(groups: TreeGroup[] | undefined, search: string): TreeGroup[] {
  if (!groups?.length) return [];

  const term = search.trim().toLowerCase();
  const out: TreeGroup[] = [];

  for (const section of PROGRAM_NAV_SECTIONS) {
    const sectionFiles = groups
      .filter((g) => section.exts.has(g.ext.toLowerCase()))
      .flatMap((g) => g.files.map((f) => ({ ...f, ext: g.ext })));

    const files = term
      ? sectionFiles.filter(
          (f) =>
            f.name.toLowerCase().includes(term) ||
            f.path.toLowerCase().includes(term) ||
            programNameFromFile(f.name).toLowerCase().includes(term),
        )
      : sectionFiles;

    if (!files.length) continue;

    out.push({
      ext: section.id,
      label: section.label,
      files: files.map(({ name, path, size_bytes }) => ({ name, path, size_bytes })),
    });
  }

  return out;
}
