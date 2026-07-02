export interface FolderTreeFile {
  name: string;
  path: string;
}

export interface FolderTreeNode {
  name: string;
  folderPath: string;
  children: FolderTreeNode[];
  files: FolderTreeFile[];
}

function sortTree(node: FolderTreeNode) {
  node.children.sort((a, b) => a.name.localeCompare(b.name));
  node.files.sort((a, b) => a.name.localeCompare(b.name));
  for (const child of node.children) sortTree(child);
}

export function buildFolderTree(files: FolderTreeFile[]): FolderTreeNode {
  const root: FolderTreeNode = { name: "", folderPath: "", children: [], files: [] };

  for (const file of files) {
    const parts = file.path.replace(/\\/g, "/").split("/").filter(Boolean);
    if (parts.length <= 1) {
      root.files.push(file);
      continue;
    }

    parts.pop();
    let current = root;
    let currentPath = "";

    for (const segment of parts) {
      currentPath = currentPath ? `${currentPath}/${segment}` : segment;
      let child = current.children.find((c) => c.name === segment);
      if (!child) {
        child = { name: segment, folderPath: currentPath, children: [], files: [] };
        current.children.push(child);
      }
      current = child;
    }

    current.files.push(file);
  }

  sortTree(root);
  return root;
}

/** Folder paths that must be expanded to reveal `filePath` (excluding the file itself). */
export function folderPathsToFile(filePath: string): string[] {
  const parts = filePath.replace(/\\/g, "/").split("/").filter(Boolean);
  if (parts.length <= 1) return [];

  const paths: string[] = [];
  let current = "";
  for (const segment of parts.slice(0, -1)) {
    current = current ? `${current}/${segment}` : segment;
    paths.push(current);
  }
  return paths;
}
