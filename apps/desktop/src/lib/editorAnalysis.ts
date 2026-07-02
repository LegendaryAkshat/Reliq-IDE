export type EditorAnalysisKind = "cobol" | "copybook" | "jcl" | "jcl_procedure";

export type EditorMode = "code" | "analysis" | "preview";

const COBOL_PROGRAM_EXTS = new Set(["cbl", "cob", "cobol", "sqb"]);
const COPYBOOK_EXTS = new Set(["cpy", "copy"]);
const JCL_JOB_EXTS = new Set(["jcl"]);
const JCL_PROCEDURE_EXTS = new Set(["proc", "prc"]);
const MARKDOWN_EXTS = new Set(["md", "markdown"]);

export function editorAnalysisKind(ext: string): EditorAnalysisKind | null {
  const e = ext.toLowerCase();
  if (COPYBOOK_EXTS.has(e)) return "copybook";
  if (JCL_PROCEDURE_EXTS.has(e)) return "jcl_procedure";
  if (JCL_JOB_EXTS.has(e)) return "jcl";
  if (COBOL_PROGRAM_EXTS.has(e)) return "cobol";
  return null;
}

export function supportsEditorAnalysis(ext: string): boolean {
  return editorAnalysisKind(ext) !== null;
}

export function supportsEditorPreview(ext: string): boolean {
  return MARKDOWN_EXTS.has(ext.toLowerCase());
}

export function supportsEditorSecondary(ext: string): boolean {
  return supportsEditorAnalysis(ext) || supportsEditorPreview(ext);
}

export function editorSecondaryTabLabel(ext: string): "Analysis" | "Preview" | null {
  if (supportsEditorPreview(ext)) return "Preview";
  if (supportsEditorAnalysis(ext)) return "Analysis";
  return null;
}

export function isValidEditorModeForExt(mode: EditorMode, ext: string): boolean {
  if (mode === "preview") return supportsEditorPreview(ext);
  if (mode === "analysis") return supportsEditorAnalysis(ext);
  return true;
}
