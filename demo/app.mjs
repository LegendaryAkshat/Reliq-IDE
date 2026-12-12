import { readProject, relation } from "./project.mjs";
import { samples } from "./projects.mjs";
import { indexProject, investigationMarkdown } from "./sample.mjs";
import { mountDependencyGraph } from "./dependency-graph.mjs";

const $ = (id) => document.getElementById(id);
let index, programs, built, revision, selected, updateGraph, taxProgram;
let walkthrough = "idle";
const descriptions = {
  PAYRUN: "Runs the payroll batch, from hours validation through payslip output.",
  TIMECARD: "Validates the hours used as inputs to the payroll run.",
  NETPAY: "Calls tax and benefits routines during net pay calculation.",
  TAXCALC: "Looks up the tax table used to calculate payroll withholding.",
  PAYSLIP: "Produces the employee pay statement.",
};

function refreshWalkthrough() {
  const selecting = walkthrough === "select";
  const reviewing = walkthrough === "review";
  $("walkthrough-select").hidden = !selecting;
  $("walkthrough-impact").hidden = !reviewing;
  $("walkthrough-export").hidden = !reviewing;
  $("walkthrough-toggle").textContent =
    selecting || reviewing
      ? "End walkthrough"
      : walkthrough === "done"
        ? "Restart walkthrough"
        : "Start walkthrough";
  $("walkthrough-summary").textContent = {
    idle: "",
    select: "Step 1 of 3. Select TAXCALC in the dependency graph.",
    review: "Steps 2 and 3. Review the affected callers and export the report.",
    done: "Walkthrough complete. Your TAXCALC report is ready to save.",
  }[walkthrough];
  taxProgram?.classList.toggle("walkthrough-target", selecting);
}

$("walkthrough-toggle").addEventListener("click", () => {
  if (programs !== samples.payroll.programs) openProject(samples.payroll);
  walkthrough = walkthrough === "select" || walkthrough === "review" ? "idle" : "select";
  refreshWalkthrough();
  if (walkthrough === "select") {
    render("PAYRUN");
    updateGraph.fit();
    taxProgram.focus({ preventScroll: true });
    $("graph-stage").scrollIntoView({ block: "center" });
  }
});

function programButton(name, label = name) {
  const button = document.createElement("button");
  button.type = "button";
  button.dataset.id = name;
  button.className = "program";
  button.textContent = label;
  button.setAttribute("aria-pressed", String(name === selected));
  button.addEventListener("click", () => {
    render(name);
    updateGraph.center(name);
  });
  return button;
}

function list(id, rows, empty) {
  $(id).replaceChildren(
    ...(rows.length ? rows : [empty]).map((row) => {
      const li = document.createElement("li");
      li.append(row);
      return li;
    }),
  );
}

function showSource(name, focusLine) {
  const details = $("source-details");
  details.querySelector("summary").textContent = "Source · " + index.filename(name);
  const lines = programs[name].split("\n").map((line, i) => {
    const row = document.createElement("span");
    row.className = "source-line";
    const number = document.createElement("i");
    number.textContent = String(i + 1).padStart(3, " ");
    row.append(number);
    const text = index.local ? line : line.replace(/^ {7}/, "");
    for (const token of text.split(
      /('.*?'|".*?"|\b(?:CALL|PROGRAM-ID|PROCEDURE|IDENTIFICATION|DIVISION|GOBACK|USING|DISPLAY|COMPUTE|MOVE)\b)/gi,
    )) {
      if (!token) continue;
      if (
        /^(?:['"]|CALL$|PROGRAM-ID$|PROCEDURE$|IDENTIFICATION$|DIVISION$|GOBACK$|USING$|DISPLAY$|COMPUTE$|MOVE$)/i.test(
          token,
        )
      ) {
        const mark = document.createElement("span");
        mark.className = /^['"]/.test(token) ? "literal" : "keyword";
        mark.textContent = token;
        row.append(mark);
      } else row.append(token);
    }
    if (i + 1 === focusLine) {
      row.classList.add("source-highlight");
      row.tabIndex = -1;
    }
    return row;
  });
  $("source").replaceChildren(...lines);
  if (focusLine) {
    details.open = true;
    lines[focusLine - 1].focus();
  }
}

function evidenceCard(name, path) {
  const card = document.createElement("div");
  card.className = "evidence-card";
  const title = document.createElement("strong");
  title.textContent = name + (path.length === 1 ? " · direct caller" : " · upstream caller");
  card.append(title);
  for (const edge of path) {
    const { caller, target, line } = edge;
    const button = document.createElement("button");
    button.className = "evidence-link";
    button.type = "button";
    button.textContent = index.filename(caller) + ":" + line + " " + relation(edge) + " " + target;
    button.addEventListener("click", () => showSource(caller, line));
    card.append(button);
  }
  return card;
}

function render(name) {
  selected = name;
  const callers = index.callers(name);
  const affected = index.affected(name);
  updateGraph(name, affected);
  $("program").textContent = name;
  $("program-description").textContent =
    programs === samples.payroll.programs ? descriptions[name] : index.filename(name);
  const info = index.details[name];
  $("finding").textContent = [
    info.complexity !== null ? "Estimated complexity " + info.complexity : "",
    info.cycle ? "Possible cycle · " + info.cycle.join(", ") : "",
  ]
    .filter(Boolean)
    .join(" · ");
  $("finding").hidden = !$("finding").textContent;
  $("references").replaceChildren(
    ...info.calls.map((edge) => {
      const link = document.createElement("button");
      link.className = "evidence-link";
      link.textContent =
        "L" +
        edge.line +
        " · " +
        relation(edge) +
        " " +
        edge.target +
        (Object.hasOwn(programs, edge.target) ? "" : " · unresolved");
      link.onclick = () => showSource(name, edge.line);
      return link;
    }),
  );
  $("references").parentElement.hidden = !info.calls.length;
  $("impact-summary").textContent = affected.length
    ? affected.length +
      (affected.some((id) => id.includes(":")) ? " source" : " program") +
      (affected.length === 1 ? "" : "s") +
      " to review if " +
      name +
      " changes."
    : "No indexed sources reference " + name + ".";
  $("selection-summary").textContent =
    name +
    ". Direct callers: " +
    (callers.join(", ") || "none") +
    ". Affected programs: " +
    (affected.join(", ") || "none") +
    ".";
  for (const button of document.querySelectorAll("#programs button, #metrics button")) {
    button.setAttribute("aria-pressed", String(button.dataset.id === name));
  }
  list(
    "callers",
    callers.map((caller) => programButton(caller)),
    "No direct callers",
  );
  list(
    "calls",
    index.calls[name].map((call) =>
      Object.hasOwn(programs, call.target) ? programButton(call.target) : call.target + " · unresolved",
    ),
    "No outgoing calls",
  );
  list(
    "impacted",
    affected.map((caller) => programButton(caller)),
    "No dependent programs",
  );
  list(
    "evidence-paths",
    [...index.impactPaths(name)].map(([caller, path]) => evidenceCard(caller, path)),
    "No caller paths in this project.",
  );
  showSource(name);
  $("status").textContent = "";
  if (walkthrough === "select" && name === "TAXCALC") {
    walkthrough = "review";
    const upstream = affected.filter((program) => !callers.includes(program));
    $("walkthrough-impact").textContent =
      "2. Review change impact. Direct callers: " +
      (callers.join(", ") || "none") +
      ". Upstream callers: " +
      (upstream.join(", ") || "none") +
      ".";
    refreshWalkthrough();
    $("impact-title").focus();
  } else if (walkthrough === "review" && name !== "TAXCALC") {
    walkthrough = "select";
    refreshWalkthrough();
  }
}

for (const [key, project] of Object.entries(samples)) {
  $("sample").add(new Option(project.title, key));
}
const localOption = new Option("Local project", "local");
localOption.disabled = true;
$("sample").add(localOption);
$("search").oninput = () => {
  const query = $("search").value.toUpperCase();
  const buttons = [...$("programs").children];
  for (const button of buttons) button.hidden = !button.dataset.id.includes(query);
  $("empty").hidden = buttons.some((button) => !button.hidden);
};
$("search").onkeydown = (event) => {
  if (event.key === "Enter") $("programs").querySelector("button:not([hidden])")?.click();
};

$("analytics-toggle").onclick = () => {
  $("analytics").hidden = !$("analytics").hidden;
  $("analytics-toggle").setAttribute("aria-expanded", String(!$("analytics").hidden));
};

function analytics(names) {
  const rows = names
    .map((name) => {
      const calls = index.calls[name];
      return {
        name,
        direct: index.callers(name).length,
        calls: calls.length,
        missing: calls.filter((call) => !Object.hasOwn(programs, call.target)).length,
        complexity: index.details[name].complexity ?? "—",
        cycle: index.details[name].cycle ? "Yes" : "—",
        impact: index.affected(name).length,
      };
    })
    .sort((a, b) => b.impact - a.impact || b.direct - a.direct);
  $("metrics").replaceChildren(
    ...rows.map((item) => {
      const row = document.createElement("tr");
      const link = programButton(item.name);
      link.onclick = () => $("graph-stage").scrollIntoView({ block: "center" });
      row.insertCell().append(link);
      for (const value of [
        item.direct,
        item.calls,
        item.missing,
        item.complexity,
        item.cycle,
        item.impact,
      ])
        row.insertCell().textContent = value;
      row.lastChild.style.setProperty("--percent", (100 * item.impact) / names.length + "%");
      return row;
    }),
  );
  const { name, direct } = rows.reduce((a, b) => (a.direct >= b.direct ? a : b));
  $("hotspot").textContent = direct ? name + " · " + direct : "None";
  $("hotspot").disabled = !direct;
  $("hotspot").onclick = () => {
    render(name);
    updateGraph.center(name);
  };
}

async function openProject(project) {
  const current = indexProject(project.programs, project.filenames);
  const edges = Object.values(current.calls).reduce(
    (sum, calls) => sum + new Set(calls.map((call) => call.target)).size,
    0,
  );
  if (edges > 5000) throw Error("This graph exceeds 5,000 distinct connections. Open a smaller subset.");
  programs = project.programs;
  current.title = project.title ?? "Local project";
  $("sample").value = Object.keys(samples).find((key) => samples[key] === project) ?? "local";
  index = current;
  built = new Date().toISOString();
  walkthrough = "idle";
  $("feedback").textContent = "";
  $("export").disabled = true;
  $("revision").textContent = "Computing…";

  updateGraph?.dispose();
  updateGraph = mountDependencyGraph($("graph-stage"), $("graph-edges"), index, render);
  const names = Object.keys(programs);
  $("programs").replaceChildren(
    ...names.map((name) =>
      programButton(name, index.local || name.includes(":") ? name : index.filename(name)),
    ),
  );
  $("search").value = "";
  $("search").oninput();
  $("project-label").textContent = index.local ? "Local files" : "Sample files";
  $("program-count").textContent = names.length;
  $("call-count").textContent = Object.values(index.calls).flat().length;
  $("case-unresolved").textContent = index.unresolved;
  const edgesList = Object.values(index.calls).flat();
  const dynamic = edgesList.filter((edge) => edge.variable);
  $("breakdown").textContent = [
    names.filter((id) => id.startsWith("COPY:")).length + " copybooks",
    names.filter((id) => /^(JOB|PROC):/.test(id)).length + " JCL sources",
    dynamic.length +
      " dynamic calls (" +
      dynamic.filter((edge) => !edge.target.startsWith("?")).length +
      " inferred)",
    index.cycles.length + " possible cycle groups",
  ].join(" · ");
  $("groups").replaceChildren(
    ...index.cycles.map((group) => {
      const row = document.createElement("div");
      row.append("Cycle members ");
      for (const id of group) row.append(programButton(id));
      return row;
    }),
  );
  analytics(names);
  document.querySelector(".scope").textContent = index.local
    ? "Local project · " + project.skipped.length + " skipped"
    : "Sample project";
  $("skipped").textContent = project.skipped?.length
    ? "No PROGRAM-ID in " + project.skipped.join(", ")
    : "No skipped files.";
  $("unresolved").textContent = index.unresolved;
  $("built").textContent = new Date(built).toLocaleString();
  render(project.focus ?? names[0]);
  taxProgram = $("graph-stage").querySelector('button[data-program="TAXCALC"]');
  refreshWalkthrough();
  try {
    const data = JSON.stringify(index.local ? [programs, project.filenames] : programs);
    const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(data));
    if (current !== index) return;
    revision = Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
    $("revision").textContent = revision;
    $("export").disabled = false;
  } catch {
    if (current !== index) return;
    $("revision").textContent = "Unavailable";
    $("status").textContent = "Open the demo over HTTPS to export a verified revision.";
  }
}

$("sample").onchange = () => openProject(samples[$("sample").value]);
$("drop").onclick = $("import").onclick = () => $("files").click();
$("files").onchange = (event) => {
  const files = Array.from(event.target.files);
  event.target.value = "";
  loadFiles(files);
};
document.addEventListener("dragover", (event) => {
  if (!event.dataTransfer.types.includes("Files")) return;
  event.preventDefault();
  $("overlay").hidden = false;
});
document.addEventListener("dragleave", (event) => {
  if (!event.relatedTarget) $("overlay").hidden = true;
});
document.addEventListener("drop", (event) => {
  event.preventDefault();
  $("overlay").hidden = true;
  loadFiles(Array.from(event.dataTransfer.files));
});

async function loadFiles(files) {
  if ($("import").disabled) return;
  if (!files.length) return;
  $("feedback").textContent = "Reading files locally…";
  const actions = [$("sample"), $("drop"), $("import"), $("walkthrough-toggle")];
  actions.forEach((button) => (button.disabled = true));
  try {
    await openProject(await readProject(files));
    $("explorer").scrollIntoView();
  } catch (error) {
    $("feedback").textContent = error.message;
  } finally {
    actions.forEach((button) => (button.disabled = false));
  }
}

openProject(samples.payroll);
$("export").addEventListener("click", () => {
  const markdown = investigationMarkdown(selected, index, built, revision);
  const url = URL.createObjectURL(new Blob([markdown], { type: "text/markdown;charset=utf-8" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = "reliq-investigation-" + selected.toLowerCase().replace(/:/g, "-") + ".md";
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  $("status").textContent = "Investigation exported.";
  if (walkthrough === "review" && selected === "TAXCALC") {
    walkthrough = "done";
    refreshWalkthrough();
  }
});
