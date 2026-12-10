import { indexSample, investigationMarkdown, sample } from "./sample.mjs";
import { mountDependencyGraph } from "./dependency-graph.mjs";

const $ = id => document.getElementById(id);
const index = indexSample(sample);
const built = new Date().toISOString();
let selected = "TAXCALC";
const updateGraph = mountDependencyGraph($("graph-stage"), $("graph-edges"), index, render);

function programButton(name, label = name) {
  const button = document.createElement("button");
  button.type = "button";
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

function render(name) {
  selected = name;
  const callers = index.callers(name);
  const affected = index.affected(name);
  updateGraph(name, affected);
  $("program").textContent = name;
  $("selection-summary").textContent = name + ". Direct callers: " +
    (callers.join(", ") || "none") + ". Affected programs: " + (affected.join(", ") || "none") + ".";
  for (const button of $("programs").children) {
    button.setAttribute("aria-pressed", String(button.textContent === name + ".cbl"));
  }
  list("callers", callers.map(caller => programButton(caller)), "No direct callers");
  list("calls", index.calls[name].map(call => Object.hasOwn(sample, call.target)
    ? programButton(call.target)
    : call.target + " · unresolved"), "No outgoing calls");
  list("impacted", affected.map(caller => programButton(caller)), "No dependent programs");
  $("source").textContent = sample[name].split("\n")
    .map((line, i) => String(i + 1).padStart(2, " ") + "  " + line.trimStart()).join("\n");
  $("status").textContent = "";
}

$("programs").replaceChildren(...Object.keys(sample).map(name => programButton(name, name + ".cbl")));
$("unresolved").textContent = index.unresolved;
$("built").textContent = new Date(built).toLocaleString();
render(selected);

try {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(JSON.stringify(sample)));
  const revision = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
  $("revision").textContent = revision;
  $("export").disabled = false;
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
  });
} catch {
  $("revision").textContent = "Unavailable";
  $("status").textContent = "Open the demo over HTTPS to export a verified revision.";
}
