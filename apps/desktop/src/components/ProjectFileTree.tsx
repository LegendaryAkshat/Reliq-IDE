import { ChevronRight, Folder, FolderOpen, type LucideIcon } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { buildFolderTree, folderPathsToFile, type FolderTreeNode } from "@/lib/folderTree";
import { cn } from "@/lib/utils";

interface ProjectFileTreeProps {
  files: { name: string; path: string }[];
  ext: string;
  activePath?: string;
  fileIcon: LucideIcon;
  onOpenFile: (file: { path: string; name: string; ext: string }) => void;
}

function FolderBranch({
  node,
  depth,
  ext,
  activePath,
  fileIcon: FileIcon,
  expanded,
  onToggleFolder,
  onOpenFile,
}: {
  node: FolderTreeNode;
  depth: number;
  ext: string;
  activePath?: string;
  fileIcon: LucideIcon;
  expanded: Record<string, boolean>;
  onToggleFolder: (folderPath: string) => void;
  onOpenFile: (file: { path: string; name: string; ext: string }) => void;
}) {
  const paddingLeft = depth * 12;

  return (
    <>
      {node.children.map((folder) => {
        const isOpen = expanded[folder.folderPath] ?? false;
        return (
          <div key={folder.folderPath}>
            <button
              type="button"
              onClick={() => onToggleFolder(folder.folderPath)}
              className="flex w-full items-center gap-1.5 truncate rounded-md py-1 pr-2 text-left text-xs text-cx-muted transition-colors hover:bg-overlay-hover hover:text-cx-text"
              style={{ paddingLeft: paddingLeft + 8 }}
            >
              <ChevronRight size={12} className={cn("shrink-0 transition-transform", isOpen && "rotate-90")} />
              {isOpen ? (
                <FolderOpen size={13} className="shrink-0 opacity-70" />
              ) : (
                <Folder size={13} className="shrink-0 opacity-70" />
              )}
              <span className="truncate font-medium">{folder.name}</span>
            </button>
            {isOpen && (
              <FolderBranch
                node={folder}
                depth={depth + 1}
                ext={ext}
                activePath={activePath}
                fileIcon={FileIcon}
                expanded={expanded}
                onToggleFolder={onToggleFolder}
                onOpenFile={onOpenFile}
              />
            )}
          </div>
        );
      })}

      {node.files.map((file) => (
        <button
          key={file.path}
          type="button"
          onClick={() => onOpenFile({ path: file.path, name: file.name, ext })}
          className={cn(
            "flex w-full items-center gap-2 truncate rounded-md py-1 pr-2 text-left text-xs transition-colors",
            activePath === file.path
              ? "bg-overlay-muted text-cx-text"
              : "text-cx-muted hover:bg-overlay-hover hover:text-cx-text",
          )}
          style={{ paddingLeft: depth === 0 ? 8 : paddingLeft + 20 }}
        >
          <FileIcon size={13} className="shrink-0 opacity-60" />
          <span className="truncate font-mono">{file.name}</span>
        </button>
      ))}
    </>
  );
}

export function ProjectFileTree({ files, ext, activePath, fileIcon, onOpenFile }: ProjectFileTreeProps) {
  const tree = useMemo(() => buildFolderTree(files), [files]);
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});

  useEffect(() => {
    if (!activePath) return;
    const paths = folderPathsToFile(activePath);
    if (!paths.length) return;
    setExpanded((prev) => {
      const next = { ...prev };
      for (const p of paths) next[p] = true;
      return next;
    });
  }, [activePath]);

  function toggleFolder(folderPath: string) {
    setExpanded((prev) => ({ ...prev, [folderPath]: !prev[folderPath] }));
  }

  if (!files.length) {
    return <p className="px-2 py-1 text-[10px] text-cx-muted">No files</p>;
  }

  return (
    <div className="mt-0.5">
      <FolderBranch
        node={tree}
        depth={0}
        ext={ext}
        activePath={activePath}
        fileIcon={fileIcon}
        expanded={expanded}
        onToggleFolder={toggleFolder}
        onOpenFile={onOpenFile}
      />
    </div>
  );
}
