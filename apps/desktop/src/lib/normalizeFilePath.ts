const EXTENDED_PREFIX_RE = /^(?:\\\\\?\\|\\?\?\\)/;
const LINE_SUFFIX_RE = /:(\d+)$/;

/** Strip Windows extended-path prefixes (`\\?\` or mangled `\?\`). */
export function stripExtendedPathPrefix(path: string): string {
  let current = path;
  while (EXTENDED_PREFIX_RE.test(current)) {
    current = current.replace(EXTENDED_PREFIX_RE, "");
  }
  return current;
}

/** Remove optional `:line` suffix from a file path citation. */
export function stripLineSuffix(path: string): string {
  return path.replace(LINE_SUFFIX_RE, "");
}

function normalizeSlashes(path: string): string {
  return path.replace(/\\/g, "/");
}

function stripRootPrefix(path: string, rootPath: string): string | null {
  const normalizedPath = normalizeSlashes(stripExtendedPathPrefix(path));
  const normalizedRoot = normalizeSlashes(stripExtendedPathPrefix(rootPath)).replace(/\/$/, "");
  const pathLower = normalizedPath.toLowerCase();
  const rootLower = normalizedRoot.toLowerCase();
  if (pathLower === rootLower) return "";
  const prefix = `${rootLower}/`;
  if (pathLower.startsWith(prefix)) {
    return normalizedPath.slice(normalizedRoot.length + 1);
  }
  return null;
}

/**
 * Normalize a file path for workspace open / API `get_file`.
 * - Strips `\\?\` and `\?\` prefixes
 * - Strips `:line` suffix
 * - Converts absolute paths under `rootPath` to project-relative paths
 */
export function normalizeFilePath(path: string, rootPath?: string | null): string {
  let cleaned = stripLineSuffix(stripExtendedPathPrefix(path.trim()));
  if (!cleaned) return cleaned;

  if (rootPath) {
    const relative = stripRootPrefix(cleaned, rootPath);
    if (relative !== null) return relative;
  }

  // Absolute Windows path without root — return drive path without extended prefix
  return cleaned;
}
