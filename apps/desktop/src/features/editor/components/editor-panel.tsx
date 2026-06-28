const sampleCode = `       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAYMENT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-ACCOUNT-NUM    PIC X(10).
       01  WS-PAYMENT-AMT    PIC 9(7)V99.
       PROCEDURE DIVISION.
           DISPLAY 'RELIQ IDE Shell — Phase 0'.
           STOP RUN.`;

export function EditorPanel() {
  return (
    <div className="flex h-full flex-col">
      <div className="flex h-9 shrink-0 items-center border-b border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))] px-4">
        <span className="text-[length:var(--font-size-sm)] text-[rgb(var(--color-foreground-secondary))]">
          PAYMENT.cbl
        </span>
      </div>
      <pre className="flex-1 overflow-auto p-4 font-[family-name:var(--font-family-mono)] text-[length:var(--font-size-sm)] leading-[var(--line-height-relaxed)] text-[rgb(var(--color-foreground-primary))]">
        {sampleCode}
      </pre>
    </div>
  );
}
