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
  const impactPaths = target => {
    const paths = new Map([[target, []]]);
    const queue = [target];
    for (const current of queue) {
      for (const name of callers(current)) {
        if (!paths.has(name)) {
          const call = calls[name].find(edge => edge.target === current);
          paths.set(name, [{ caller: name, ...call }, ...paths.get(current)]);
          queue.push(name);
        }
      }
    }
    paths.delete(target);
    return paths;
  };
  const affected = target => [...impactPaths(target).keys()];
  const unresolved = Object.values(calls).flat().filter(call => !Object.hasOwn(programs, call.target)).length;
  return { calls, callers, affected, impactPaths, unresolved };
}

export function investigationMarkdown(program, index, built, revision) {
  const dependencies = index.calls[program].map(({ target, line }) =>
    "- " + target + " (" + program + ".cbl:" + line + ")" +
    (Object.hasOwn(index.calls, target) ? "" : " — unresolved"));
  const impacted = [...index.impactPaths(program)].map(([name, path]) =>
    "- " + name + " — " + path.map(edge =>
      edge.caller + ".cbl:" + edge.line + " calls " + edge.target).join("; "));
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
