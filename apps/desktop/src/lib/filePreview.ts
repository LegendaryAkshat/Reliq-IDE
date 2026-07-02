import type { FileResponse } from "@/api/client";

export type PreviewKind = "text" | "image" | "binary";

const IMAGE_EXTENSIONS = new Set(["png", "jpg", "jpeg", "gif", "webp", "svg", "ico", "bmp"]);

const BINARY_EXTENSIONS = new Set([
  "zip", "gz", "tar", "7z", "rar",
  "exe", "dll", "so", "dylib",
  "pdf", "doc", "docx", "xls", "xlsx",
  "woff", "woff2", "ttf", "otf",
  "class", "jar", "wasm",
]);

export function resolvePreviewKind(file: FileResponse): PreviewKind {
  if (file.preview === "image" || file.preview === "binary" || file.preview === "text") {
    return file.preview;
  }
  const ext = file.extension?.toLowerCase() ?? "";
  if (IMAGE_EXTENSIONS.has(ext)) return "image";
  if (BINARY_EXTENSIONS.has(ext)) return "binary";
  return "text";
}

export function previewKindLabel(kind: PreviewKind): string {
  switch (kind) {
    case "image":
      return "Image";
    case "binary":
      return "Binary";
    default:
      return "Text";
  }
}

export function imageDataUrl(file: FileResponse): string | null {
  if (!file.content_base64) return null;
  const mime = file.mime_type ?? "application/octet-stream";
  return `data:${mime};base64,${file.content_base64}`;
}

export function formatFileSize(bytes?: number): string {
  if (bytes == null) return "—";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function extFromPath(path: string): string {
  const base = path.split(/[/\\]/).pop() ?? path;
  const dot = base.lastIndexOf(".");
  return dot >= 0 ? base.slice(dot + 1).toLowerCase() : "";
}

export function filePathBreadcrumb(path: string): { folders: string[]; fileName: string } {
  const normalized = path.replace(/\\/g, "/");
  const parts = normalized.split("/").filter(Boolean);
  const fileName = parts.pop() ?? path;
  return { folders: parts, fileName };
}
