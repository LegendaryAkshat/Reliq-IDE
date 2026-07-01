import { FileCode, FileImage } from "lucide-react";

import type { FileResponse } from "@/api/client";
import { MonacoPane } from "@/components/MonacoPane";
import { EmptyState } from "@/design-system/EmptyState";
import {
  formatFileSize,
  imageDataUrl,
  previewKindLabel,
  resolvePreviewKind,
  type PreviewKind,
} from "@/lib/filePreview";

export interface FilePreviewPanelProps {
  file: FileResponse;
  readOnly?: boolean;
  className?: string;
}

export function FilePreviewPanel({ file, readOnly = true }: FilePreviewPanelProps) {
  const kind = resolvePreviewKind(file);

  if (kind === "image") {
    const src = imageDataUrl(file);
    if (!src) {
      return (
        <EmptyState
          title="Image preview unavailable"
          description={`Could not load ${file.name}.`}
          icon={<FileImage size={28} className="text-cx-muted/40" />}
        />
      );
    }
    return (
      <div className="flex h-full min-h-0 items-center justify-center bg-surface-workspace p-4">
        <img
          src={src}
          alt={file.name}
          className="max-h-full max-w-full object-contain shadow-elevation-2"
        />
      </div>
    );
  }

  if (kind === "binary") {
    return (
      <EmptyState
        title="Binary file"
        description="Preview is not available for this file type."
        icon={<FileCode size={28} className="text-cx-muted/40" />}
        actions={
          <p className="text-xs text-cx-muted">
            {file.name} · {file.extension.toUpperCase() || "unknown"} · {formatFileSize(file.size_bytes)}
          </p>
        }
      />
    );
  }

  return (
    <div className="h-full min-h-0">
      <MonacoPane
        path={file.path}
        content={file.content}
        ext={file.extension}
        readOnly={readOnly}
      />
    </div>
  );
}

export { previewKindLabel, resolvePreviewKind, type PreviewKind };
