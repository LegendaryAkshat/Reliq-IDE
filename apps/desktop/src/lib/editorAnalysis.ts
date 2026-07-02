export type EditorAnalysisKind = "cobol" | "jcl" | null;

const COBOL_EXTS = new Set(["cbl", "cob", "cobol", "sqb", "cpy"]);
const JCL_EXTS = new Set(["jcl", "proc", "prc"]);

export function editorAnalysisKind(ext: string): EditorAnalysisKind {
  const e = ext.toLowerCase();
  if (COBOL_EXTS.has(e)) return "cobol";
  if (JCL_EXTS.has(e)) return "jcl";
  return null;
}

export function supportsEditorAnalysis(ext: string): boolean {
  return editorAnalysisKind(ext) !== null;
}
