// Fixed layout for the bundled payroll example. Calls and impact come from its index.
const positions = {
  PAYRUN: [50, 12],
  TIMECARD: [17, 37],
  NETPAY: [50, 37],
  PAYSLIP: [83, 37],
  TAXCALC: [32, 62],
  BENEFIT: [68, 62],
  TAXTABLE: [32, 87],
};

export function mountDependencyGraph(stage, canvas, index, select) {
  const nodes = new Map();
  let edges = [];
  stage.classList.toggle("local", index.local);
  function add(key, name, x, y) {
    const known = Object.hasOwn(index.calls, name);
    const node = document.createElement(known ? "button" : "span");
    node.className = known ? "graph-node" : "graph-node unresolved";
    node.textContent = name;
    node.style.left = x + "%";
    node.style.top = y + "%";
    if (known) {
      node.type = "button";
      node.dataset.program = name;
      node.addEventListener("click", () => select(name));
    } else {
      node.setAttribute("aria-label", name + ", unresolved target");
    }
    nodes.set(key, node);
    stage.append(node);
  }

  function layout(name) {
    stage.replaceChildren(canvas);
    nodes.clear();
    stage.style.minWidth = "";
    if (!index.local) {
      edges = Object.entries(index.calls).flatMap(([caller, calls]) =>
        [...new Set(calls.map(call => call.target))].map(target => [caller, target]));
      for (const [id, [x, y]] of Object.entries(positions)) add(id, id, x, y);
      return;
    }
    const above = index.callers(name);
    const below = [...new Set(index.calls[name].map(call => call.target))];
    const width = Math.max(above.length, below.length);
    stage.style.minWidth = Math.min(6, width) * 10 + "rem";
    edges = [];
    add(name, name, 50, 50);
    for (const row of [above, below]) {
      const incoming = row === above;
      const visible = row.slice(0, 6);
      visible.forEach((id, i) => {
        const key = (incoming ? "<" : ">") + id;
        add(key, id, (i + .5) * 100 / visible.length, incoming ? 15 : 85);
        edges.push(incoming ? [key, name] : [name, key]);
      });
    }
    document.getElementById("graph-help").textContent =
      "Direct callers above, outgoing calls below. Select a neighbor to follow its calls." +
      (width > 6 ? " Showing six per row. Full lists below." : "");
    stage.parentElement.scrollLeft = (stage.scrollWidth - stage.parentElement.clientWidth) / 2;
  }

  let selection;
  let impacted = new Set();
  function draw() {
    const area = stage.getBoundingClientRect();
    const ratio = window.devicePixelRatio || 1;
    canvas.width = Math.round(area.width * ratio);
    canvas.height = Math.round(area.height * ratio);
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.scale(ratio, ratio);
    for (const [caller, target] of edges) {
      const from = nodes.get(caller)?.getBoundingClientRect();
      const to = nodes.get(target)?.getBoundingClientRect();
      if (!from || !to) continue;
      const x1 = from.left + from.width / 2 - area.left;
      const y1 = from.bottom - area.top + 2;
      const x2 = to.left + to.width / 2 - area.left;
      const y2 = to.top - area.top - 4;
      const unresolved = !Object.hasOwn(index.calls, nodes.get(target).textContent);
      const onImpactPath = index.local ? caller.startsWith("<") : impacted.has(caller) && (target === selection || impacted.has(target));
      const color = onImpactPath ? "#f2bf79" : caller === selection ? "#89e3d3" : "#6d829e";
      const middle = (y1 + y2) / 2;
      ctx.strokeStyle = ctx.fillStyle = color;
      ctx.lineWidth = onImpactPath || caller === selection ? 2 : 1.25;
      ctx.setLineDash(unresolved ? [4, 4] : []);
      ctx.beginPath();
      ctx.moveTo(x1, y1);
      ctx.bezierCurveTo(x1, middle, x2, middle, x2, y2 - 5);
      ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(x2, y2);
      ctx.lineTo(x2 - 4, y2 - 7);
      ctx.lineTo(x2 + 4, y2 - 7);
      ctx.closePath();
      ctx.fill();
    }
  }
  const observer = new ResizeObserver(draw);
  observer.observe(stage);

  function update(name, affected) {
    if (!selection || (index.local && selection !== name)) layout(name);
    selection = name;
    impacted = new Set(affected);
    for (const node of nodes.values()) {
      const id = node.textContent;
      if (node.tagName !== "BUTTON") continue;
      node.setAttribute("aria-pressed", String(id === name));
      node.classList.toggle("affected", impacted.has(id));
      node.setAttribute("aria-label", impacted.has(id) ? id + ", affected caller" : id);
    }
    draw();
  }
  update.dispose = () => observer.disconnect();
  return update;
}
