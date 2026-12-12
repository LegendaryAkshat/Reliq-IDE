import { scan, scanJob, relation } from "./project.mjs";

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
  const details = Object.fromEntries(
    Object.entries(programs).map(([name, source]) => {
      const job = /^(JOB|PROC):/.test(name);
      const result = job ? scanJob(source) : scan(source);
      if (name.startsWith("COPY:")) result.complexity = null;
      return [name, result];
    }),
  );
  const calls = Object.fromEntries(Object.entries(details).map(([name, info]) => [name, info.calls]));
  const filename = (name) =>
    filenames?.[name] ??
    (name.includes(":")
      ? name.split(":")[1] +
        (name.startsWith("COPY:") ? ".cpy" : name.startsWith("PROC:") ? ".proc" : ".jcl")
      : name + ".cbl");
  const incoming = new Map();
  for (const [caller, edges] of Object.entries(calls)) {
    for (const { target } of edges) {
      if (!incoming.has(target)) incoming.set(target, new Set());
      incoming.get(target).add(caller);
    }
  }
  const callers = (target) => [...(incoming.get(target) ?? [])];
  const impactPaths = (target) => {
    const paths = new Map([[target, []]]);
    const queue = [target];
    for (const current of queue) {
      for (const name of callers(current)) {
        if (!paths.has(name)) {
          const call = calls[name].find((edge) => edge.target === current);
          paths.set(name, [{ caller: name, ...call }, ...paths.get(current)]);
          queue.push(name);
        }
      }
    }
    paths.delete(target);
    return paths;
  };
  const affected = (target) => [...impactPaths(target).keys()];
  const unresolved = Object.values(calls)
    .flat()
    .filter((call) => !Object.hasOwn(programs, call.target)).length;
  // Tarjan's algorithm groups mutually reachable sources, including self-calls.
  const cycles = [],
    stack = [],
    active = new Set(),
    order = new Map(),
    low = new Map();
  function visit(id) {
    low.set(id, order.size);
    order.set(id, order.size);
    stack.push(id);
    active.add(id);
    for (const { target } of calls[id]) {
      if (!Object.hasOwn(calls, target)) continue;
      if (!order.has(target)) {
        visit(target);
        low.set(id, Math.min(low.get(id), low.get(target)));
      } else if (active.has(target)) low.set(id, Math.min(low.get(id), order.get(target)));
    }
    if (low.get(id) !== order.get(id)) return;
    const group = [];
    do {
      const next = stack.pop();
      group.push(next);
      active.delete(next);
    } while (group.at(-1) !== id);
    if (group.length > 1 || calls[id].some((edge) => edge.target === id)) {
      cycles.push(group);
      for (const member of group) details[member].cycle = group;
    }
  }
  for (const name of Object.keys(calls)) if (!order.has(name)) visit(name);
  return {
    details,
    cycles,
    filename,
    local: !!filenames,
    calls,
    callers,
    affected,
    impactPaths,
    unresolved,
  };
}

export function investigationMarkdown(program, index, built, revision) {
  const file = (name) => index.filename(name).replace(/[^\w./ -]/gu, encodeURIComponent);
  const dependencies = index.calls[program].map(
    (edge) =>
      "- " +
      relation(edge) +
      " " +
      edge.target +
      " (" +
      file(program) +
      ":" +
      edge.line +
      ")" +
      (Object.hasOwn(index.calls, edge.target) ? "" : " — unresolved"),
  );
  const impacted = [...index.impactPaths(program)].map(
    ([name, path]) =>
      "- " +
      name +
      " — " +
      path
        .map((edge) => file(edge.caller) + ":" + edge.line + " " + relation(edge) + " " + edge.target)
        .join("; "),
  );
  return [
    "# RELIQ investigation: " + program,
    "",
    (index.title ?? "COBOL project") +
      ". Static analysis includes COPY, JCL EXEC and possible dynamic calls. Inferred targets and cycles require review.",
    "",
    "## Analysis snapshot",
    "",
    "- **Index built at:** " + built,
    "- **Unresolved dependencies:** " + index.unresolved,
    "- **Analyzed index revision:** " + revision,
    "",
    "## Analysis findings",
    "",
    "- Estimated cyclomatic complexity of selection: " + (index.details[program].complexity ?? "N/A"),
    "- Circular dependency groups: " + index.cycles.length,
    ...index.cycles.map((group) => "- Cycle members: " + group.join(", ")),
    "- Dynamic call sites: " +
      Object.values(index.calls)
        .flat()
        .filter((edge) => edge.variable).length,
    "",
    "## Outgoing dependencies",
    "",
    ...(dependencies.length ? dependencies : ["None."]),
    "",
    "## Potentially affected callers",
    "",
    ...(impacted.length ? impacted : ["None."]),
    "",
  ].join("\n");
}
