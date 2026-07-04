import { FileCode, Loader2, Search, Terminal } from "lucide-react";
import { useMemo, type RefObject } from "react";

import type { TreeGroup } from "@/api/client";
import { ProjectFileTree } from "@/components/ProjectFileTree";
import { PanelSection } from "@/design-system/WorkspaceBackground";
import {
  entityKindForProgramNav,
  filterProgramNavGroups,
  programNameFromFile,
  PROGRAM_NAV_SECTIONS,
} from "@/lib/programNavigator";

function fileIconForExt(ext: string) {
  const e = ext.toLowerCase();
  if (e === "jcl" || e === "prc" || e === "proc") return Terminal;
  return FileCode;
}

function extForSection(sectionId: string, filePath: string): string {
  if (sectionId === "cobol") {
    const dot = filePath.lastIndexOf(".");
    return dot >= 0 ? filePath.slice(dot + 1).toLowerCase() : "cbl";
  }
  if (sectionId === "jcl-proc") return "prc";
  return "jcl";
}

export interface ProgramNavigatorProps {
  groups: TreeGroup[] | undefined;
  isLoading?: boolean;
  search: string;
  onSearchChange: (value: string) => void;
  activeName?: string;
  activeKind?: string;
  onSelect: (item: { kind: string; name: string; path: string; ext: string }) => void;
  scrollRef?: RefObject<HTMLDivElement | null>;
  /** Hide sidebar title — for use inside dialogs */
  embedded?: boolean;
}

export function ProgramNavigator({
  groups,
  isLoading,
  search,
  onSearchChange,
  activeName,
  activeKind,
  onSelect,
  scrollRef,
  embedded = false,
}: ProgramNavigatorProps) {
  const navGroups = useMemo(() => filterProgramNavGroups(groups, search), [groups, search]);
  const totalFiles = useMemo(() => navGroups.reduce((n, g) => n + g.files.length, 0), [navGroups]);

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className={embedded ? "border-b border-overlay p-3" : "border-b border-overlay p-4"}>
        {!embedded && (
          <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Program Navigator</h2>
        )}
        <div className={embedded ? "relative" : "relative mt-2"}>
          <Search size={14} className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-cx-muted" />
          <input
            value={search}
            onChange={(e) => onSearchChange(e.target.value)}
            placeholder="Search programs and JCL…"
            className="input-premium input-premium--icon-left w-full text-xs focus:border-interactive/40"
          />
        </div>
        {!isLoading && totalFiles > 0 && (
          <p className="mt-2 text-[10px] text-cx-muted">
            {totalFiles.toLocaleString()}{" "}
            {search.trim()
              ? totalFiles === 1
                ? "match"
                : "matches"
              : totalFiles === 1
                ? "file"
                : "files"}
          </p>
        )}
      </div>

      <div ref={scrollRef} className="min-h-0 flex-1 overflow-y-auto p-2">
        {isLoading ? (
          <div className="flex justify-center py-8">
            <Loader2 className="animate-spin text-cx-muted" size={22} />
          </div>
        ) : !navGroups.length ? (
          <p className="px-2 py-4 text-center text-xs text-cx-muted">
            {search.trim() ? "No COBOL or JCL files match your search." : "No COBOL or JCL files found in this project."}
          </p>
        ) : (
          navGroups.map((g) => {
            const section = PROGRAM_NAV_SECTIONS.find((s) => s.id === g.ext);
            const sectionId = section?.id ?? g.ext;
            const sectionExt = extForSection(sectionId, g.files[0]?.path ?? "");
            const sectionKind = entityKindForProgramNav(sectionExt);
            const activePath =
              activeName && activeKind === sectionKind
                ? g.files.find((f) => programNameFromFile(f.name) === activeName)?.path
                : undefined;
            return (
              <PanelSection key={sectionId} id={`nav-section-${sectionId}`} title={g.label}>
                <ProjectFileTree
                  files={g.files}
                  ext={sectionExt}
                  activePath={activePath}
                  fileIcon={fileIconForExt(sectionId)}
                  onOpenFile={(file) => {
                    onSelect({
                      kind: entityKindForProgramNav(sectionExt),
                      name: programNameFromFile(file.name),
                      path: file.path,
                      ext: sectionExt,
                    });
                  }}
                />
              </PanelSection>
            );
          })
        )}
      </div>
    </div>
  );
}
