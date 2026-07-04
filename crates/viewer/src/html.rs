const VIEWER_STYLES_LIGHT: &str = r#"
body[data-theme="light"] { background: #ffffff; color: #1f2328; }
body[data-theme="light"] .analyzer-wrap { border-color: #d0d7de; }
body[data-theme="light"] .analyzer-header { background: #f6f8fa; border-color: #d0d7de; color: #656d76; }
body[data-theme="light"] .analyzer-header .fname { color: #1f2328; }
body[data-theme="light"] .analyzer-toolbar { background: #f6f8fa; border-color: #d0d7de; }
body[data-theme="light"] .tool-group label { color: #656d76; }
body[data-theme="light"] .tool-group input[type="text"],
body[data-theme="light"] .tool-group input[type="number"] {
    background: #ffffff; border-color: #d0d7de; color: #1f2328;
}
body[data-theme="light"] .tool-group button {
    background: #f6f8fa; border-color: #d0d7de; color: #1f2328;
}
body[data-theme="light"] .tool-group input:focus { border-color: #0ea5e9; box-shadow: 0 0 0 2px rgba(14, 165, 233, 0.35); }
body[data-theme="light"] .tool-group button:hover { background: #eaeef2; border-color: #0ea5e9; }
body[data-theme="light"] .tool-group button.primary { background: rgba(14, 165, 233, 0.12); border-color: #0ea5e9; color: #0ea5e9; }
body[data-theme="light"] .code-scroll { background: #ffffff; }
body[data-theme="light"] td.ln { background: #f6f8fa; color: #656d76; border-color: #d0d7de; }
body[data-theme="light"] td.ln:hover { color: #0ea5e9; }
body[data-theme="light"] td.src-line pre { color: #1f2328; }
body[data-theme="light"] table.src-table tr:hover td.src-line { background: rgba(14, 165, 233, 0.06); }
body[data-theme="light"] table.src-table tr.line-focus td.ln,
body[data-theme="light"] table.src-table tr.line-focus td.src-line { background: rgba(14, 165, 233, 0.12) !important; }
body[data-theme="light"] .stats-pill { background: #f6f8fa; border-color: #d0d7de; color: #656d76; }
"#;

const THEME_SYNC_JS: &str = r#"
(function() {
  function mapTheme(raw) {
    if (!raw) return 'dark';
    if (raw === 'light' || raw === 'graphite-light') return 'light';
    return 'dark';
  }
  function applyTheme(theme) {
    const t = mapTheme(theme);
    if (document.body.dataset.theme !== t) {
      document.body.dataset.theme = t;
    }
  }
  function syncFromParent() {
    try {
      const attr = window.parent.document.documentElement.getAttribute('data-theme');
      if (attr) applyTheme(attr);
    } catch (e) { /* cross-origin */ }
  }
  window.addEventListener('message', function(e) {
    if (e.data && e.data.type === 'set-theme') applyTheme(e.data.theme);
  });
  syncFromParent();
  try {
    const obs = new MutationObserver(syncFromParent);
    obs.observe(window.parent.document.documentElement, {
      attributes: true,
      attributeFilter: ['data-theme']
    });
  } catch (e) { /* cross-origin */ }
})();
"#;

pub fn normalize_viewer_theme(theme: &str) -> &'static str {
    let t = theme.to_lowercase();
    if t == "light" || t == "graphite-light" {
        "light"
    } else {
        "dark"
    }
}

pub fn build_viewer_html(content: &str, file_name: &str, _ext: &str, theme: &str) -> String {
    let theme = normalize_viewer_theme(theme);
    let mut rows = Vec::new();
    for (i, line) in content.lines().enumerate() {
        let lineno = i + 1;
        let escaped = line
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        rows.push(format!(
            "<tr data-line=\"{lineno}\" id=\"line-{lineno}\">\
             <td class=\"ln\" title=\"Go to line {lineno}\">{lineno}</td>\
             <td class=\"src-line\"><pre>{escaped}</pre></td>\
             </tr>"
        ));
    }
    let body = format!("<table class=\"src-table\">{}</table>", rows.join(""));
    let line_count = content.lines().count();

    format!(
        r#"<!DOCTYPE html>
<html><head><meta charset="utf-8">
<style>
* {{ box-sizing: border-box; }}
body {{
    margin: 0; padding: 0;
    background: #0a0e14;
    font-family: 'Segoe UI', system-ui, sans-serif;
    color: #adbac7;
}}
.analyzer-wrap {{
    border: 1px solid #373e47;
    border-radius: 8px;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    height: 100%;
}}
html, body {{ height: 100%; }}
.analyzer-header {{
    background: #161b22;
    padding: 6px 12px;
    border-bottom: 1px solid #373e47;
    font-size: 11px;
    color: #768390;
}}
.analyzer-header .fname {{
    color: #adbac7;
    font-weight: 600;
}}
.analyzer-toolbar {{
    display: flex;
    flex-wrap: wrap;
    gap: 10px 18px;
    align-items: center;
    padding: 10px 14px;
    background: #1c2128;
    border-bottom: 1px solid #373e47;
}}
.tool-group {{
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
}}
.tool-group label {{
    color: #768390;
    font-weight: 600;
    text-transform: uppercase;
    font-size: 10px;
    letter-spacing: 0.04em;
}}
.tool-group input[type="text"],
.tool-group input[type="number"] {{
    background: #0d1117;
    border: 1px solid #444c56;
    border-radius: 5px;
    color: #adbac7;
    padding: 5px 8px;
    font-size: 12px;
    outline: none;
}}
.tool-group input[type="text"] {{ width: 160px; }}
.tool-group input[type="number"] {{ width: 64px; }}
.tool-group input:focus {{ border-color: #539bf5; }}
.tool-group button {{
    background: #21262d;
    border: 1px solid #444c56;
    border-radius: 5px;
    color: #adbac7;
    padding: 5px 10px;
    font-size: 12px;
    cursor: pointer;
}}
.tool-group button:hover {{ background: #30363d; border-color: #539bf5; }}
.tool-group button.primary {{ background: #1f3a5f; border-color: #539bf5; color: #539bf5; }}
.tool-group button.zoom-btn {{ min-width: 30px; font-weight: 700; font-size: 14px; padding: 4px 8px; }}
#zoomLabel {{ min-width: 38px; text-align: center; color: #768390; font-size: 11px; font-variant-numeric: tabular-nums; }}
.stats-pill {{
    margin-left: auto;
    font-size: 11px;
    color: #768390;
    background: #0d1117;
    border: 1px solid #373e47;
    border-radius: 12px;
    padding: 4px 10px;
}}
.code-scroll {{
    flex: 1;
    overflow: auto;
    background: #0a0e14;
    min-height: 0;
}}
table.src-table {{
    width: 100%;
    border-collapse: collapse;
}}
table.src-table tr:hover td.src-line {{ background: rgba(83, 155, 245, 0.05); }}
table.src-table tr.line-focus td.ln,
table.src-table tr.line-focus td.src-line {{
    background: rgba(83, 155, 245, 0.14) !important;
}}
table.src-table tr.search-current td.src-line {{
    background: rgba(210, 153, 34, 0.18) !important;
    outline: 1px solid rgba(210, 153, 34, 0.45);
}}
td.ln {{
    background: #121820;
    color: #545d68;
    border-right: 1px solid #2d333b;
    padding: 0 10px 0 12px;
    text-align: right;
    user-select: none;
    vertical-align: top;
    width: 48px;
    font-family: 'Cascadia Code', Consolas, monospace;
    font-size: var(--code-size, 12px);
    line-height: var(--code-lh, 1.65);
    cursor: pointer;
}}
td.ln:hover {{ color: #539bf5; }}
td.src-line {{
    padding: 0;
    vertical-align: top;
}}
td.src-line pre {{
    margin: 0;
    padding: 0 14px;
    font-family: 'Cascadia Code', Consolas, monospace;
    font-size: var(--code-size, 12px);
    line-height: var(--code-lh, 1.65);
    white-space: pre;
    tab-size: 4;
    color: #adbac7;
}}
mark.search-hit {{
    background: rgba(210, 153, 34, 0.45);
    color: #fff;
    border-radius: 2px;
    padding: 0 1px;
}}
mark.search-hit.current {{
    background: rgba(248, 81, 73, 0.55);
    outline: 1px solid #f85149;
}}
{light_styles}
</style>
</head>
<body data-theme="{theme}" data-total-lines="{line_count}">
<div class="analyzer-wrap">
  <div class="analyzer-header">
    <span class="fname">{file_name}</span>
  </div>
  <div class="analyzer-toolbar">
    <div class="tool-group">
      <label>Find</label>
      <input id="findInput" type="text" placeholder="Search text…" autocomplete="off">
      <button id="findBtn" class="primary">Find</button>
      <button id="findPrev" title="Previous match">&#8593;</button>
      <button id="findNext" title="Next match">&#8595;</button>
      <span id="findCount"></span>
    </div>
    <div class="tool-group">
      <label>Go to line</label>
      <input id="gotoLine" type="number" min="1" max="{line_count}" value="1">
      <button id="gotoBtn" class="primary">Go</button>
    </div>
    <div class="tool-group">
      <label>Zoom</label>
      <button id="zoomOut" class="zoom-btn" title="Zoom out">−</button>
      <span id="zoomLabel">12px</span>
      <button id="zoomIn" class="zoom-btn" title="Zoom in">+</button>
    </div>
    <span class="stats-pill">{line_count} lines · Rust Code Viewer</span>
  </div>
  <div class="code-scroll" id="codeScroll">{body}</div>
</div>
<script>
(function() {{
  const scroll = document.getElementById('codeScroll');
  const findInput = document.getElementById('findInput');
  const findCount = document.getElementById('findCount');
  const gotoInput = document.getElementById('gotoLine');
  const totalLines = {line_count};
  let hits = [];
  let hitIdx = -1;

  function allRows() {{
    return Array.from(document.querySelectorAll('tr[data-line]'));
  }}

  function clearSearchMarks() {{
    document.querySelectorAll('mark.search-hit').forEach(m => {{
      const p = m.parentNode;
      p.replaceChild(document.createTextNode(m.textContent), m);
      p.normalize();
    }});
    hits = [];
    hitIdx = -1;
    findCount.textContent = '';
    allRows().forEach(r => r.classList.remove('search-current'));
  }}

  function walkTextNodes(node, cb) {{
    if (node.nodeType === 3) cb(node);
    else node.childNodes.forEach(c => walkTextNodes(c, cb));
  }}

  function highlightInRow(row, query, re) {{
    const pre = row.querySelector('td.src-line pre');
    if (!pre) return;
    walkTextNodes(pre, tn => {{
      const t = tn.textContent;
      re.lastIndex = 0;
      if (!re.test(t)) return;
      re.lastIndex = 0;
      const frag = document.createDocumentFragment();
      let last = 0, m;
      while ((m = re.exec(t)) !== null) {{
        if (m.index > last) frag.appendChild(document.createTextNode(t.slice(last, m.index)));
        const mark = document.createElement('mark');
        mark.className = 'search-hit';
        mark.textContent = m[0];
        frag.appendChild(mark);
        last = m.index + m[0].length;
        if (m[0].length === 0) {{ re.lastIndex++; break; }}
      }}
      if (last < t.length) frag.appendChild(document.createTextNode(t.slice(last)));
      tn.parentNode.replaceChild(frag, tn);
    }});
    if (row.querySelector('mark.search-hit')) hits.push(row);
  }}

  function runSearch(dir) {{
    const q = findInput.value.trim();
    clearSearchMarks();
    if (!q) return;
    const re = new RegExp(q.replace(/[.*+?^${{}}()|[\]\\]/g, '\\$&'), 'gi');
    allRows().forEach(row => highlightInRow(row, q, re));
    findCount.textContent = hits.length ? hits.length + ' match(es)' : 'No matches';
    if (!hits.length) return;
    hitIdx = dir === -1 ? hits.length - 1 : 0;
    focusHit();
  }}

  function focusHit() {{
    document.querySelectorAll('mark.search-hit').forEach(m => m.classList.remove('current'));
    allRows().forEach(r => r.classList.remove('search-current'));
    if (hitIdx < 0 || hitIdx >= hits.length) return;
    const row = hits[hitIdx];
    row.classList.add('search-current');
    const cur = row.querySelector('mark.search-hit');
    if (cur) cur.classList.add('current');
    row.scrollIntoView({{ block: 'center', behavior: 'smooth' }});
  }}

  function nextHit(step) {{
    if (!hits.length) {{ runSearch(1); return; }}
    hitIdx = (hitIdx + step + hits.length) % hits.length;
    focusHit();
  }}

  function gotoLine(n) {{
    n = Math.max(1, Math.min(totalLines, n));
    allRows().forEach(r => r.classList.remove('line-focus'));
    const row = document.querySelector('tr[data-line="' + n + '"]');
    if (row) {{
      row.classList.add('line-focus');
      row.scrollIntoView({{ block: 'center', behavior: 'smooth' }});
      gotoInput.value = n;
    }}
  }}

  document.getElementById('findNext').onclick = () => nextHit(1);
  document.getElementById('findPrev').onclick = () => nextHit(-1);
  document.getElementById('findBtn').onclick = () => runSearch(1);
  findInput.addEventListener('keydown', e => {{
    if (e.key === 'Enter') {{ e.shiftKey ? nextHit(-1) : nextHit(1); }}
  }});
  document.getElementById('gotoBtn').onclick = () => {{
    gotoLine(parseInt(gotoInput.value, 10) || 1);
  }};
  gotoInput.addEventListener('keydown', e => {{
    if (e.key === 'Enter') gotoLine(parseInt(gotoInput.value, 10) || 1);
  }});
  document.querySelectorAll('td.ln').forEach(ln => {{
    ln.onclick = () => gotoLine(parseInt(ln.textContent, 10));
  }});

  const MIN_ZOOM = 9, MAX_ZOOM = 28, ZOOM_STEP = 1;
  let codeSize = parseInt(localStorage.getItem('cb-code-zoom') || '12', 10);
  const zoomLabel = document.getElementById('zoomLabel');

  function applyZoom() {{
    codeSize = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, codeSize));
    document.documentElement.style.setProperty('--code-size', codeSize + 'px');
    if (zoomLabel) zoomLabel.textContent = codeSize + 'px';
    localStorage.setItem('cb-code-zoom', String(codeSize));
  }}

  document.getElementById('zoomIn').onclick = () => {{ codeSize += ZOOM_STEP; applyZoom(); }};
  document.getElementById('zoomOut').onclick = () => {{ codeSize -= ZOOM_STEP; applyZoom(); }};
  applyZoom();
}})();
</script>
<script>{theme_sync_js}</script>
</body></html>"#,
        light_styles = VIEWER_STYLES_LIGHT,
        theme_sync_js = THEME_SYNC_JS,
        line_count = line_count,
        file_name = file_name,
        body = body,
        theme = theme,
    )
}
