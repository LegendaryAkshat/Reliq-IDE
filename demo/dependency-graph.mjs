// Dagre 0.8.5 is bundled locally so uploaded names never leave the tab.
export function mountDependencyGraph(stage, canvas, index, select) {
  const graph = new dagre.graphlib.Graph()
    .setGraph({ nodesep: 36, ranksep: 50, marginx: 22, marginy: 20 })
    .setDefaultEdgeLabel(() => ({}));
  const names = Object.keys(index.calls);
  const targets = new Set(
    Object.values(index.calls)
      .flat()
      .map((edge) => edge.target),
  );
  const ids = [...names, ...[...targets].filter((id) => !Object.hasOwn(index.calls, id))];
  const width = Math.min(320, Math.max(146, ...names.map((id) => id.length * 9 + 52)));
  const world = document.createElement("div");
  world.className = "world";
  stage.replaceChildren(canvas, world);
  const nodes = new Map();
  for (const id of ids) graph.setNode(id, { width, height: 44 });
  for (const [caller, calls] of Object.entries(index.calls)) {
    for (const { target } of calls) graph.setEdge(caller, target);
  }
  // Avoid expensive crossing minimization on dense or very wide imports.
  const compact = graph.edgeCount() > 250 || ids.length > 180;
  if (compact) {
    const cols = Math.ceil(Math.sqrt(ids.length));
    ids.forEach((id, i) =>
      Object.assign(graph.node(id), {
        x: ((i % cols) + 0.5) * (width + 54),
        y: (Math.floor(i / cols) + 0.5) * 120,
      }),
    );
    Object.assign(graph.graph(), {
      width: cols * (width + 54),
      height: Math.ceil(ids.length / cols) * 120,
    });
  } else dagre.layout(graph);
  const bounds = graph.graph();
  const edges = graph.edges().map((edge) => {
    const { v, w } = edge;
    const a = graph.node(v),
      b = graph.node(w);
    const points = graph.edge(edge).points ?? [
      { x: a.x, y: a.y + 22 },
      { x: a.x + 30, y: a.y + 40 },
      { x: b.x - 30, y: b.y - 40 },
      { x: b.x, y: b.y - 22 },
    ];
    return {
      v,
      w,
      points,
      inferred: index.calls[v].some((edge) => edge.target === w && edge.variable),
      missing: !Object.hasOwn(index.calls, w),
    };
  });
  let x,
    y,
    scale,
    minimum,
    selected,
    affected = new Set();
  const ctx = canvas.getContext("2d");
  function draw() {
    world.style.transform = "translate(" + x + "px," + y + "px) scale(" + scale + ")";
    const ratio = devicePixelRatio || 1;
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    ctx.clearRect(0, 0, stage.clientWidth, stage.clientHeight);
    ctx.translate(x, y);
    ctx.scale(scale, scale);
    for (const { v, w, points, missing, inferred } of edges) {
      const upstream = affected.has(v) && (w === selected || affected.has(w));
      const active = upstream || v === selected;
      ctx.strokeStyle = ctx.fillStyle = upstream ? "#d88b22" : active ? "#6455e9" : "#8b99b5";
      ctx.lineWidth = active ? 2.4 : 1.6;
      ctx.setLineDash(missing ? [5, 4] : inferred ? [2, 3] : []);
      ctx.beginPath();
      for (const point of points) ctx.lineTo(point.x, point.y);
      ctx.stroke();
      const end = points.at(-1),
        prev = points.at(-2);
      ctx.save();
      ctx.translate(end.x, end.y);
      ctx.rotate(Math.atan2(end.y - prev.y, end.x - prev.x));
      ctx.beginPath();
      ctx.moveTo(0, 0);
      ctx.lineTo(-9, -4);
      ctx.lineTo(-9, 4);
      ctx.fill();
      ctx.restore();
    }
    document.getElementById("zoom").textContent = Math.round(scale * 100) + "%";
  }
  function center(id) {
    const node = graph.node(id);
    scale = Math.max(scale, Math.min(1, (stage.clientWidth - 24) / width));
    x = stage.clientWidth / 2 - node.x * scale;
    y = stage.clientHeight / 2 - node.y * scale;
    draw();
  }
  for (const id of ids) {
    const known = Object.hasOwn(index.calls, id);
    const node = document.createElement(known ? "button" : "span");
    const pos = graph.node(id);
    node.className = known ? "node" : "node missing";
    node.textContent = node.title = id;
    if (index.details[id]?.cycle) {
      node.classList.add("cycle");
      node.title += " · Possible cycle with " + index.details[id].cycle.join(", ");
    }
    Object.assign(node.style, {
      left: pos.x - width / 2 + "px",
      top: pos.y - 22 + "px",
      width: width + "px",
    });
    if (known) {
      node.dataset.program = id;
      node.onclick = () => select(id);
      node.onfocus = () => {
        if (node.matches(":focus-visible")) center(id);
      };
    }
    nodes.set(id, node);
    world.append(node);
  }
  function fit() {
    const w = stage.clientWidth,
      h = stage.clientHeight;
    if (!w || !h) return;
    const ratio = devicePixelRatio || 1;
    canvas.width = w * ratio;
    canvas.height = h * ratio;
    scale = minimum = Math.min(1.25, w / bounds.width, h / bounds.height);
    x = (w - bounds.width * scale) / 2;
    y = (h - bounds.height * scale) / 2;
    draw();
  }
  function zoom(factor, cx = stage.clientWidth / 2, cy = stage.clientHeight / 2) {
    const next = Math.max(minimum / 2, Math.min(3, scale * factor));
    x = cx + ((x - cx) * next) / scale;
    y = cy + ((y - cy) * next) / scale;
    scale = next;
    draw();
  }
  document.getElementById("plus").onclick = () => zoom(1.25);
  document.getElementById("minus").onclick = () => zoom(0.8);
  document.getElementById("fit").onclick = fit;
  stage.onwheel = (event) => {
    event.preventDefault();
    const box = stage.getBoundingClientRect();
    zoom(event.deltaY < 0 ? 1.15 : 1 / 1.15, event.clientX - box.left, event.clientY - box.top);
  };
  let drag;
  stage.onpointerdown = (event) => {
    if (event.target.closest("button")) return;
    stage.setPointerCapture(event.pointerId);
    drag = [event.clientX - x, event.clientY - y];
  };
  stage.onpointermove = (event) => {
    if (!drag) return;
    x = event.clientX - drag[0];
    y = event.clientY - drag[1];
    draw();
  };
  stage.onlostpointercapture = () => (drag = null);
  const observer = new ResizeObserver(fit);
  observer.observe(stage);
  fit();
  function update(name, callers) {
    selected = name;
    affected = new Set(callers);
    for (const [id, node] of nodes) {
      if (!node.dataset.program) continue;
      node.setAttribute("aria-pressed", String(id === name));
      node.classList.toggle("affected", affected.has(id));
    }
    draw();
  }
  update.center = center;
  update.fit = fit;
  update.dispose = () => observer.disconnect();
  return update;
}
