import { scan } from "./project.mjs";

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

export function indexProject(programs, filenames) {
  const calls = Object.fromEntries(Object.entries(programs).map(([name, source]) =>
    [name, scan(source).calls]));
  const filename = name => filenames?.[name] ?? name + ".cbl";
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
  return { filename, local: !!filenames, calls, callers, affected, impactPaths, unresolved };
}

export function investigationMarkdown(program, index, built, revision) {
  const file = name => index.filename(name).replace(/[^\w./ -]/gu, encodeURIComponent);
  const dependencies = index.calls[program].map(({ target, line }) =>
    "- " + target + " (" + file(program) + ":" + line + ")" +
    (Object.hasOwn(index.calls, target) ? "" : " — unresolved"));
  const impacted = [...index.impactPaths(program)].map(([name, path]) =>
    "- " + name + " — " + path.map(edge =>
      file(edge.caller) + ":" + edge.line + " calls " + edge.target).join("; "));
  return [
    "# RELIQ investigation: " + program, "",
    index.local ? "Local project. Analysis covers literal CALL statements only." : "Sample payroll estate. Analysis covers literal CALL statements in the bundled COBOL source.", "",
    "## Analysis snapshot", "",
    "- **Index built at:** " + built,
    "- **Unresolved dependencies:** " + index.unresolved,
    "- **Analyzed index revision:** " + revision, "",
    "## Outgoing calls", "", ...(dependencies.length ? dependencies : ["None."]), "",
    "## Potentially affected callers", "", ...(impacted.length ? impacted : ["None."]), "",
  ].join("\n");
}
