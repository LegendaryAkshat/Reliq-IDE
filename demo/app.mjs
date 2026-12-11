import { readProject } from "./project.mjs";
import { indexProject, investigationMarkdown, sample } from "./sample.mjs";
import { mountDependencyGraph } from "./dependency-graph.mjs";

const $ = id => document.getElementById(id);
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
  $("walkthrough-toggle").textContent = selecting || reviewing ? "End walkthrough"
    : walkthrough === "done" ? "Restart walkthrough" : "Start walkthrough";
  $("walkthrough-summary").textContent = {
    idle: "Select TAXCALC, review its callers, then export the investigation.",
    select: "Step 1 of 3. Select TAXCALC in the dependency graph.",
    review: "Steps 2 and 3. Review the affected callers and export the report.",
    done: "Walkthrough complete. Your TAXCALC report is ready to save.",
  }[walkthrough];
  taxProgram?.classList.toggle("walkthrough-target", selecting);
}

$("walkthrough-toggle").addEventListener("click", () => {
  if (index.local) openProject({ programs: sample });
  walkthrough = walkthrough === "select" || walkthrough === "review" ? "idle" : "select";
  refreshWalkthrough();
  if (walkthrough === "select") taxProgram.focus();
});

function programButton(name, label = name) {
  const button = document.createElement("button");
  button.type = "button";
  button.dataset.id = name;
  button.className = "program";
  button.textContent = label;
  button.setAttribute("aria-pressed", String(name === selected));
  button.addEventListener("click", () => render(name));
  return button;
}

function list(id, rows, empty) {
  $(id).replaceChildren(...(rows.length ? rows : [empty]).map(row => {
    const li = document.createElement("li");
    li.append(row);
    return li;
  }));
}

function showSource(name, focusLine) {
  const details = $("source-details");
  details.querySelector("summary").textContent = "COBOL source · " + index.filename(name);
  const lines = programs[name].split("\n").map((line, i) => {
    const row = document.createElement("span");
    row.className = "source-line";
    row.textContent = String(i + 1).padStart(2, " ") + "  " + (index.local ? line : line.slice(7));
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
  for (const { caller, target, line } of path) {
    const button = document.createElement("button");
    button.className = "evidence-link";
    button.type = "button";
    button.textContent = index.filename(caller) + ":" + line + " calls " + target;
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
  $("program-description").textContent = index.local ? index.filename(name) : descriptions[name];
  $("impact-summary").textContent = affected.length
    ? affected.length + " program" + (affected.length === 1 ? "" : "s") + " to review if " + name + " changes."
    : "No indexed programs call " + name + ".";
  $("selection-summary").textContent = name + ". Direct callers: " +
    (callers.join(", ") || "none") + ". Affected programs: " + (affected.join(", ") || "none") + ".";
  for (const button of $("programs").children) {
    button.setAttribute("aria-pressed", String(button.dataset.id === name));
  }
  list("callers", callers.map(caller => programButton(caller)), "No direct callers");
  list("calls", index.calls[name].map(call => Object.hasOwn(programs, call.target)
    ? programButton(call.target)
    : call.target + " · unresolved"), "No outgoing calls");
  list("impacted", affected.map(caller => programButton(caller)), "No dependent programs");
  list("evidence-paths", [...index.impactPaths(name)].map(([caller, path]) => evidenceCard(caller, path)), "No caller paths in this project.");
  showSource(name);
  $("status").textContent = "";
  if (walkthrough === "select" && name === "TAXCALC") {
    walkthrough = "review";
    const upstream = affected.filter(program => !callers.includes(program));
    $("walkthrough-impact").textContent = "2. Review change impact. Direct callers: " +
      (callers.join(", ") || "none") + ". Upstream callers: " + (upstream.join(", ") || "none") + ".";
    refreshWalkthrough();
    $("impact-title").focus();
  } else if (walkthrough === "review" && name !== "TAXCALC") {
    walkthrough = "select";
    refreshWalkthrough();
  }
}

const example = indexProject(sample);
$("program-count").textContent = Object.keys(sample).length;
$("call-count").textContent = Object.values(example.calls).flat().length;
$("case-unresolved").textContent = example.unresolved;

async function openProject(project) {
  programs = project.programs;
  const current = project.filenames ? indexProject(programs, project.filenames) : example;
  index = current;
  built = new Date().toISOString();
  walkthrough = "idle";
  $("feedback").textContent = "";
  $("export").disabled = true;
  $("revision").textContent = "Computing…";
  $("graph-help").textContent = "Arrows point from caller to callee. Select a program to trace its impact.";
  updateGraph?.dispose();
  updateGraph = mountDependencyGraph($("graph-stage"), $("graph-edges"), index, render);
  const names = Object.keys(programs);
  $("programs").replaceChildren(...names.map(name => programButton(name, index.local ? name : index.filename(name))));
  $("project-label").textContent = index.local ? "LOCAL PROJECT" : "PAYROLL CODEBASE";
  document.querySelector(".scope").textContent = index.local
    ? names.length + " programs · " + Object.values(index.calls).flat().length + " literal calls · " +
      index.unresolved + " unresolved · " + project.skipped.length + " files skipped (no PROGRAM-ID)"
    : "Sample data · Runs in your browser";
  $("unresolved").textContent = index.unresolved;
  $("built").textContent = new Date(built).toLocaleString();
  render(index.local ? names[0] : "TAXCALC");
  taxProgram = $("graph-stage").querySelector('button[data-program="TAXCALC"]');
  refreshWalkthrough();
  try {
    const data = JSON.stringify(index.local ? [programs, project.filenames] : sample);
    const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(data));
    if (current !== index) return;
    revision = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
    $("revision").textContent = revision;
    $("export").disabled = false;
  } catch {
    if (current !== index) return;
    $("revision").textContent = "Unavailable";
    $("status").textContent = "Open the demo over HTTPS to export a verified revision.";
  }
}

$("sample").onclick = () => {
  openProject({ programs: sample });
  $("explorer").scrollIntoView();
};
$("import").onclick = () => $("files").click();
$("files").onchange = async event => {
  const files = Array.from(event.target.files);
  event.target.value = "";
  if (!files.length) return;
  $("feedback").textContent = "Reading files locally…";
  const actions = [$("sample"), $("import"), $("walkthrough-toggle")];
  actions.forEach(button => button.disabled = true);
  try {
    await openProject(await readProject(files));
    $("explorer").scrollIntoView();
  } catch (error) {
    $("feedback").textContent = error.message;
  } finally {
    actions.forEach(button => button.disabled = false);
  }
};

openProject({ programs: sample });
$("export").addEventListener("click", () => {
  const markdown = investigationMarkdown(selected, index, built, revision);
  const url = URL.createObjectURL(new Blob([markdown], { type: "text/markdown;charset=utf-8" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = "reliq-investigation-" + selected.toLowerCase() + ".md";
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
