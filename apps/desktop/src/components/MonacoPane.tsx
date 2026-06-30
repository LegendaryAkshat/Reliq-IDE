import Editor, { loader, type OnMount } from "@monaco-editor/react";
import { Loader2 } from "lucide-react";
import { useMemo, useRef } from "react";
import { getMonacoTheme } from "@/lib/theme";
import { useSettingsStore } from "@/stores/settingsStore";

loader.init().then((monaco) => {
  monaco.languages.register({ id: "cobol" });
  monaco.languages.setMonarchTokensProvider("cobol", {
    ignoreCase: true,
    tokenizer: {
      root: [
        [/^\s*\d+\s+/i, "comment"],
        [/\b(PROCEDURE|DIVISION|SECTION|PROGRAM-ID|DATA|WORKING-STORAGE|COPY|CALL|PERFORM|IF|ELSE|END-IF|EVALUATE|WHEN|MOVE|COMPUTE|EXEC|END-EXEC|SQL|GO\s+TO)\b/i, "keyword"],
        [/\b(PIC|PICTURE|VALUE|OCCURS|REDEFINES|88)\b/i, "type"],
        [/'[^']*'/, "string"],
        [/"[^"]*"/, "string"],
        [/\b\d+\b/, "number"],
        [/[*].*$/, "comment"],
      ],
    },
  });
  monaco.languages.register({ id: "jcl" });
  monaco.languages.setMonarchTokensProvider("jcl", {
    ignoreCase: true,
    tokenizer: {
      root: [
        [/^\/\/\S*\s+(JOB|EXEC|DD|PROC|INCLUDE|PEND)\b/i, "keyword"],
        [/\b(DSN|DISP|UNIT|SPACE|DCB|COND|REGION|CLASS|MSGCLASS|NOTIFY|SYSPRINT|SYSIN|SYSOUT)\s*=/i, "type"],
        [/'[^']*'/, "string"],
        [/[*].*$/, "comment"],
      ],
    },
  });
});

const LANG_MAP: Record<string, string> = {
  cbl: "cobol", cob: "cobol", cobol: "cobol", cpy: "cobol", sqb: "cobol",
  jcl: "jcl", prc: "jcl", proc: "jcl", py: "python", sql: "sql",
  json: "json", yaml: "yaml", yml: "yaml", md: "markdown", sh: "shell", bat: "bat",
};

interface MonacoPaneProps {
  content: string;
  ext: string;
  path: string;
  readOnly?: boolean;
  onChange?: (value: string) => void;
  onMount?: OnMount;
  revealLine?: number;
}

export function MonacoPane({ content, ext, path, readOnly = false, onChange, onMount, revealLine }: MonacoPaneProps) {
  const language = useMemo(() => LANG_MAP[ext] || "plaintext", [ext]);
  const editorRef = useRef<Parameters<OnMount>[0] | null>(null);
  const theme = useSettingsStore((s) => s.theme);
  const monacoTheme = getMonacoTheme(theme);

  const handleMount: OnMount = (editor, monaco) => {
    editorRef.current = editor;
    onMount?.(editor, monaco);
    if (revealLine && revealLine > 0) {
      editor.revealLineInCenter(revealLine);
      editor.setPosition({ lineNumber: revealLine, column: 1 });
    }
  };

  return (
    <Editor
      key={path}
      height="100%"
      language={language}
      value={content}
      theme={monacoTheme}
      onChange={(v) => onChange?.(v ?? "")}
      onMount={handleMount}
      options={{
        readOnly,
        minimap: { enabled: true },
        fontSize: 13,
        fontFamily: '"IBM Plex Mono", Consolas, monospace',
        scrollBeyondLastLine: false,
        wordWrap: "off",
        lineNumbers: "on",
        renderLineHighlight: "all",
        padding: { top: 12 },
      }}
      loading={<div className="flex h-full items-center justify-center"><Loader2 className="animate-spin text-cx-muted" /></div>}
    />
  );
}
