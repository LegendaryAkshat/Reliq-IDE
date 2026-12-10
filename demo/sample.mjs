export const sample = {
  PAYRUN: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAYRUN.
       PROCEDURE DIVISION.
           CALL 'TIMECARD'.
           CALL 'NETPAY'.
           CALL 'PAYSLIP'.
           GOBACK.`,
  TIMECARD: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. TIMECARD.
       PROCEDURE DIVISION.
           DISPLAY 'VALIDATE HOURS'.
           GOBACK.`,
  NETPAY: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. NETPAY.
       PROCEDURE DIVISION.
           CALL 'TAXCALC'.
           CALL 'BENEFIT'.
           GOBACK.`,
  TAXCALC: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAXCALC.
       PROCEDURE DIVISION.
           CALL 'TAXTABLE'.
           GOBACK.`,
  PAYSLIP: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAYSLIP.
       PROCEDURE DIVISION.
           DISPLAY 'GENERATE PAY STATEMENT'.
           GOBACK.`,
};

export function indexSample(programs) {
  const calls = Object.fromEntries(Object.entries(programs).map(([name, source]) => [
    name,
    source.split("\n").flatMap((line, index) => {
      if (line[6] === "*" || line[6] === "/") return [];
      return [...line.matchAll(/\bCALL\s+(?:'([A-Z0-9-]+)'|"([A-Z0-9-]+)")/gi)]
        .map(match => ({ target: (match[1] ?? match[2]).toUpperCase(), line: index + 1 }));
    }),
  ]));
  const callers = target => Object.keys(calls).filter(name =>
    calls[name].some(call => call.target === target));
  const affected = target => {
    const visited = new Set([target]);
    const queue = [target];
    for (const current of queue) {
      for (const name of callers(current)) {
        if (!visited.has(name)) {
          visited.add(name);
          queue.push(name);
        }
      }
    }
    return queue.slice(1);
  };
  const unresolved = Object.values(calls).flat().filter(call => !Object.hasOwn(programs, call.target)).length;
  return { calls, callers, affected, unresolved };
}

export function investigationMarkdown(program, index, built, revision) {
  const dependencies = index.calls[program].map(({ target, line }) =>
    "- " + target + " (" + program + ".cbl:" + line + ")" +
    (Object.hasOwn(index.calls, target) ? "" : " — unresolved"));
  const impacted = index.affected(program).map(name => "- " + name);
  return [
    "# RELIQ investigation: " + program, "",
    "Sample payroll estate. Analysis covers literal CALL statements in the bundled COBOL source.", "",
    "## Analysis snapshot", "",
    "- **Index built at:** " + built,
    "- **Unresolved dependencies:** " + index.unresolved,
    "- **Analyzed index revision:** " + revision, "",
    "## Outgoing calls", "", ...(dependencies.length ? dependencies : ["None."]), "",
    "## Potentially affected callers", "", ...(impacted.length ? impacted : ["None."]), "",
  ].join("\n");
}
