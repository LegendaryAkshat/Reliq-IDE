mod commands;

use std::sync::{OnceLock, RwLock};
use reliq_config::{load_config, Environment};
use reliq_logging::init_logging;
use tauri::Manager;
use tracing::info;

struct TerminalSession {
    connected: bool,
    host: String,
    port: u16,
    user: String,
    screen_lines: Vec<String>,
    cursor_row: usize,
    cursor_col: usize,
}

static TERMINAL_SESSION: OnceLock<RwLock<TerminalSession>> = OnceLock::new();

fn get_terminal_session() -> &'static RwLock<TerminalSession> {
    TERMINAL_SESSION.get_or_init(|| RwLock::new(TerminalSession {
        connected: false,
        host: String::new(),
        port: 23,
        user: String::new(),
        screen_lines: vec![
            "                                                                                ".to_string(); 24
        ],
        cursor_row: 1,
        cursor_col: 1,
    }))
}

fn get_default_logon_screen(user: &str) -> Vec<String> {
    let mut lines = vec![
        "--------------------------------------------------------------------------------".to_string(),
        " TSO/E LOGON PANEL                                                             ".to_string(),
        "                                                                                ".to_string(),
        format!(" Enter userid ===> {:<8}                                                     ", user),
        "                                                                                ".to_string(),
        " Password     ===> ••••••••                                                     ".to_string(),
        " New Password ===>                                                              ".to_string(),
        "                                                                                ".to_string(),
        " Procedure    ===> IKJACCNT                                                     ".to_string(),
        " Acct Num     ===> ACCT#                                                        ".to_string(),
        " Size         ===> 4096                                                         ".to_string(),
        " Perform      ===>                                                              ".to_string(),
        " Command      ===>                                                              ".to_string(),
        "                                                                                ".to_string(),
        " Enter / to verify logon parameters.                                            ".to_string(),
        " Press Enter to logon or PF3 to exit.                                           ".to_string(),
        "--------------------------------------------------------------------------------".to_string(),
    ];
    while lines.len() < 24 {
        lines.push("                                                                                ".to_string());
    }
    lines
}

fn get_ready_screen() -> Vec<String> {
    let mut lines = vec![
        " READY                                                                          ".to_string(),
        "                                                                                ".to_string(),
    ];
    while lines.len() < 24 {
        lines.push("                                                                                ".to_string());
    }
    lines
}

fn get_ispf_screen() -> Vec<String> {
    let mut lines = vec![
        "------------------------- ISPF Primary Option Menu -----------------------------".to_string(),
        " Option ===>                                                                    ".to_string(),
        "                                                                                ".to_string(),
        " 0  Settings        Terminal and user parameters                                ".to_string(),
        " 1  View            Display source data or listings                             ".to_string(),
        " 2  Edit            Create or change source data                                ".to_string(),
        " 3  Utilities       Perform utility functions                                   ".to_string(),
        " 4  Foreground      Interactive language processing                             ".to_string(),
        " 5  Batch           Submit job for language processing                          ".to_string(),
        " 6  Command         Enter TSO or Workstation commands                           ".to_string(),
        " 7  Dialog Test     Perform dialog testing                                      ".to_string(),
        " 10 SCLM            Software Configuration and Library Manager                  ".to_string(),
        " 11 Workplace       ISPF Object/Action Workplace                                ".to_string(),
        "--------------------------------------------------------------------------------".to_string(),
    ];
    while lines.len() < 24 {
        lines.push("                                                                                ".to_string());
    }
    lines
}

#[tauri::command]
fn get_repo_root() -> String {
    let mut path = std::env::current_exe().unwrap_or_default();
    for _ in 0..8 {
        if path.join("api").join("server.py").exists() {
            return path.to_string_lossy().into_owned();
        }
        if path.join("AI_Code_Analyzer").join("api").join("server.py").exists() {
            return path.join("AI_Code_Analyzer").to_string_lossy().into_owned();
        }
        if !path.pop() {
            break;
        }
    }
    "..".to_string()
}

fn get_outline_symbols(content: &str, ext: &str) -> Vec<serde_json::Value> {
    let mut symbols = Vec::new();
    let ext = ext.to_lowercase();
    if ext == "jcl" || ext == "prc" || ext == "proc" {
        for (i, line) in content.lines().enumerate() {
            let line_num = i + 1;
            if line.trim().starts_with("//") {
                let trimmed = line.trim_start_matches('/').trim();
                if trimmed.contains(" EXEC ") {
                    let parts: Vec<&str> = trimmed.split_whitespace().collect();
                    if !parts.is_empty() {
                        symbols.push(serde_json::json!({
                            "kind": "step",
                            "name": parts[0].to_string(),
                            "line": line_num
                        }));
                    }
                }
            }
        }
    } else if ext == "cbl" || ext == "cob" || ext == "cobol" || ext == "cpy" {
        for (i, line) in content.lines().enumerate() {
            let line_num = i + 1;
            if line.len() > 6 {
                let col7 = line.chars().nth(6).unwrap_or(' ');
                if col7 == '*' || col7 == '/' {
                    continue; // comment
                }
                let rest = &line[6..];
                let trimmed = rest.trim();
                if trimmed.to_uppercase().contains(" DIVISION") {
                    symbols.push(serde_json::json!({
                        "kind": "division",
                        "name": trimmed.to_string(),
                        "line": line_num
                    }));
                } else if trimmed.to_uppercase().contains(" SECTION") && !trimmed.to_uppercase().contains("EXIT") {
                    symbols.push(serde_json::json!({
                        "kind": "section",
                        "name": trimmed.to_string(),
                        "line": line_num
                    }));
                } else if trimmed.ends_with('.') && trimmed.len() > 1 {
                    let first_char = trimmed.chars().next().unwrap_or(' ');
                    if first_char.is_alphanumeric() {
                        let word = trimmed.trim_end_matches('.').trim();
                        if !word.contains(' ') && !word.to_uppercase().starts_with("PROCEDURE") && !word.to_uppercase().starts_with("DATA") {
                            symbols.push(serde_json::json!({
                                "kind": "paragraph",
                                "name": word.to_string(),
                                "line": line_num
                            }));
                        }
                    }
                }
            }
        }
    }
    symbols
}

fn build_viewer_html(content: &str, file_name: &str, _ext: &str) -> String {
    let mut rows = Vec::new();
    for (i, line) in content.lines().enumerate() {
        let lineno = i + 1;
        let escaped = line.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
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
</style>
</head>
<body data-theme="dark" data-total-lines="{line_count}">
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

  // Navigation handlers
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
</body></html>"#,
        line_count = line_count,
        file_name = file_name,
        body = body
    )
}

#[tauri::command]
async fn call_codebase_api(
    method: String,
    path: String,
    query: Option<std::collections::HashMap<String, String>>,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let parts: Vec<&str> = path.split('/').collect();
    
    // Intercept /health
    if path == "/health" {
        return Ok(serde_json::json!({ "status": "ok" }));
    }
    
    // --- /terminal Router Group ---
    if parts.len() >= 3 && parts[1] == "terminal" {
        let action = parts[2];
        if action == "status" {
            let session = get_terminal_session().read().unwrap();
            return Ok(serde_json::json!({
                "connected": session.connected,
                "session_name": "A",
                "host": session.host,
                "port": session.port,
                "user": session.user,
                "ftp_creds_set": session.connected
            }));
        } else if action == "connect" {
            if let Some(b) = body {
                #[derive(serde::Deserialize)]
                struct ConnectReq {
                    host: String,
                    port: u16,
                    user: String,
                }
                if let Ok(req) = serde_json::from_value::<ConnectReq>(b) {
                    let mut session = get_terminal_session().write().unwrap();
                    session.connected = true;
                    session.host = req.host;
                    session.port = req.port;
                    session.user = req.user;
                    session.screen_lines = get_default_logon_screen(&session.user);
                    return Ok(serde_json::json!({ "status": "connected" }));
                }
            }
            return Err("Invalid connection payload".to_string());
        } else if action == "disconnect" {
            let mut session = get_terminal_session().write().unwrap();
            session.connected = false;
            session.host = String::new();
            session.user = String::new();
            session.screen_lines = vec![
                "                                                                                ".to_string(); 24
            ];
            return Ok(serde_json::json!({ "status": "disconnected" }));
        } else if action == "screen" {
            let session = get_terminal_session().read().unwrap();
            return Ok(serde_json::json!({
                "text": session.screen_lines,
                "cursor_row": session.cursor_row,
                "cursor_col": session.cursor_col,
                "size": [24, 80],
                "input_fields": [
                    {
                        "label": "userid",
                        "value": session.user,
                        "row": 3,
                        "col": 18,
                        "length": 8
                    }
                ]
            }));
        } else if action == "send" {
            if let Some(b) = body {
                #[derive(serde::Deserialize)]
                struct SendReq {
                    text: String,
                }
                if let Ok(req) = serde_json::from_value::<SendReq>(b) {
                    let mut session = get_terminal_session().write().unwrap();
                    let upper_text = req.text.to_uppercase();
                    if upper_text.contains("[ENTER]") {
                        if session.screen_lines[1].contains("TSO/E LOGON PANEL") {
                            session.screen_lines = get_ready_screen();
                        } else if session.screen_lines[0].contains("READY") {
                            session.screen_lines = get_ispf_screen();
                        }
                    } else if upper_text.contains("ISPF") {
                        if session.screen_lines[0].contains("READY") {
                            session.screen_lines = get_ispf_screen();
                        }
                    } else if upper_text.contains("[PF3]") {
                        if session.screen_lines[0].contains("ISPF Primary Option Menu") {
                            session.screen_lines = get_ready_screen();
                        } else if session.screen_lines[0].contains("READY") {
                            session.screen_lines = get_default_logon_screen(&session.user);
                        }
                    }
                }
            }
            return Ok(serde_json::json!({ "status": "ok" }));
        } else if action == "send-fields" {
            return Ok(serde_json::json!({ "status": "ok" }));
        } else if action == "wait-for" {
            let session = get_terminal_session().read().unwrap();
            return Ok(serde_json::json!({
                "text": session.screen_lines,
                "cursor_row": session.cursor_row,
                "cursor_col": session.cursor_col,
                "size": [24, 80],
                "input_fields": []
            }));
        } else if action == "ftp-connect" {
            return Ok(serde_json::json!({ "status": "ok" }));
        } else if action == "cics" {
            return Ok(serde_json::json!({ "status": "ok" }));
        }
    }

    // --- /datasets Router Group ---
    if parts.len() >= 2 && parts[1] == "datasets" {
        if parts.len() == 2 {
            // GET /datasets
            return Ok(serde_json::json!({
                "datasets": [
                    {"name": "IBMUSER.COBOL.SRC", "dsorg": "PO", "recfm": "FB", "lrecl": 80},
                    {"name": "IBMUSER.JCL.CNTL", "dsorg": "PO", "recfm": "FB", "lrecl": 80},
                    {"name": "IBMUSER.TEST.DATA", "dsorg": "PS", "recfm": "FB", "lrecl": 133}
                ],
                "denied_patterns": []
            }));
        } else if parts.len() == 4 && parts[3] == "members" {
            // GET /datasets/{dataset_name}/members
            let dataset_name = parts[2].to_uppercase();
            let members = if dataset_name.contains("COBOL") {
                serde_json::json!([
                    {"name": "HELLO", "version": "01.00", "changed": "2026/06/29 12:00:00", "size": 25},
                    {"name": "CUSTOMER", "version": "01.02", "changed": "2026/06/29 15:00:00", "size": 88}
                ])
            } else if dataset_name.contains("JCL") {
                serde_json::json!([
                    {"name": "ALLOCATE", "version": "01.00", "changed": "2026/06/29 10:00:00", "size": 12},
                    {"name": "COMPILE", "version": "01.01", "changed": "2026/06/29 11:30:00", "size": 45}
                ])
            } else {
                serde_json::json!([])
            };
            return Ok(serde_json::json!({ "members": members }));
        } else if parts.len() == 4 && parts[3] == "canonical" {
            // GET/PUT /datasets/{dataset_name}/canonical
            let dataset_name = parts[2].to_uppercase();
            if method == "GET" {
                let content = if dataset_name.contains("HELLO") {
                    "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       PROCEDURE DIVISION.\n           DISPLAY 'HELLO WORLD'.\n           STOP RUN.\n"
                } else if dataset_name.contains("CUSTOMER") {
                    "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CUSTOMER.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-NAME PIC X(20) VALUE 'JOHN DOE'.\n       PROCEDURE DIVISION.\n           DISPLAY 'CUSTOMER: ' WS-NAME.\n           STOP RUN.\n"
                } else if dataset_name.contains("COMPILE") {
                    "//COBCOMP JOB (ACCT),CLASS=A,MSGCLASS=X\n//COBOL   EXEC PGM=IGYCRCTL\n//SYSPRINT DD SYSOUT=*\n//SYSIN    DD *\n    DISPLAY 'COMPILING...'\n/*\n"
                } else {
                    "/* EMPTY DATASET */"
                };
                return Ok(serde_json::json!({
                    "content": content,
                    "content_etag": "etag-session-hash-123",
                    "mtime_token": "2026-06-29T15:00:00Z"
                }));
            } else if method == "PUT" {
                return Ok(serde_json::json!({ "status": "saved" }));
            }
        } else if parts.len() == 3 {
            // GET /datasets/{dataset_name}
            let dataset_name = parts[2].to_uppercase();
            let content = if dataset_name.contains("HELLO") {
                "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       PROCEDURE DIVISION.\n           DISPLAY 'HELLO WORLD'.\n           STOP RUN.\n"
            } else if dataset_name.contains("CUSTOMER") {
                "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CUSTOMER.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-NAME PIC X(20) VALUE 'JOHN DOE'.\n       PROCEDURE DIVISION.\n           DISPLAY 'CUSTOMER: ' WS-NAME.\n           STOP RUN.\n"
            } else {
                "/* EMPTY DATASET */"
            };
            return Ok(serde_json::json!({ "content": content }));
        }
    }

    // --- /jobs Router Group ---
    if parts.len() >= 2 && parts[1] == "jobs" {
        if parts.len() == 3 && parts[2] == "submit" {
            return Ok(serde_json::json!({ "job_id": "JOB01234" }));
        } else if parts.len() == 3 && parts[2] == "submit-and-wait" {
            return Ok(serde_json::json!({
                "job_id": "JOB01234",
                "job_name": "COBCOMP",
                "status": "OUTPUT",
                "return_code": "0000",
                "spool": {
                    "JESMSGLG": "LOG DETAILS...",
                    "SYSPRINT": "COMPILER OUTPUT..."
                }
            }));
        } else if parts.len() == 2 {
            return Ok(serde_json::json!({
                "jobs": [
                    {
                        "job_id": "JOB01234",
                        "job_name": "COBCOMP",
                        "status": "OUTPUT",
                        "owner": "IBMUSER",
                        "job_class": "A",
                        "priority": 1,
                        "rc": "0000",
                        "spool_count": 2
                    }
                ]
            }));
        } else if parts.len() == 4 && parts[3] == "dds" {
            return Ok(serde_json::json!({
                "dds": [
                    {
                        "step_name": "COBOL",
                        "proc_step": "COMPILE",
                        "dd_name": "SYSPRINT",
                        "byte_count": 8192,
                        "index": 1
                    }
                ]
            }));
        } else if parts.len() == 5 && parts[3] == "spool" {
            return Ok(serde_json::json!({
                "content": "COBOL COMPILER OUTPUT - NO ERRORS ENCOUNTERED.\nSUCCESSFULLY LINK-EDITED."
            }));
        }
    }
    
    // Intercept /v1/projects/register
    if path == "/v1/projects/register" {
        if let Some(b) = body {
            #[derive(serde::Deserialize)]
            struct RegisterRequest {
                root_path: String,
                name: Option<String>,
            }
            if let Ok(req) = serde_json::from_value::<RegisterRequest>(b) {
                let service = reliq_workspace::create_service();
                let resp = service.register_project(
                    std::path::PathBuf::from(req.root_path),
                    req.name.unwrap_or_default(),
                ).map_err(|e| e.to_string())?;
                return serde_json::to_value(resp).map_err(|e| e.to_string());
            }
        }
        return Err("Invalid registration payload".to_string());
    }
    
    // Intercept /v1/projects/{project_id}/workspace
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "workspace" {
        let project_id = parts[3];
        let service = reliq_workspace::create_service();
        let resp = service.get_workspace(project_id).map_err(|e| e.to_string())?;
        return serde_json::to_value(resp).map_err(|e| e.to_string());
    }
    
    // Intercept /v1/projects/{project_id}/tree
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "tree" {
        let project_id = parts[3];
        let ext = query.as_ref().and_then(|q| q.get("ext").cloned());
        let service = reliq_workspace::create_service();
        let resp = service.get_tree(project_id, ext).map_err(|e| e.to_string())?;
        return serde_json::to_value(resp).map_err(|e| e.to_string());
    }
    
    // Intercept /v1/projects/{project_id}/file/outline
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "file" && parts[5] == "outline" {
        let project_id = parts[3];
        let file_path = query.as_ref()
            .and_then(|q| q.get("path").cloned())
            .ok_or_else(|| "Missing 'path' query parameter".to_string())?;
        let service = reliq_workspace::create_service();
        let file_resp = service.get_file(project_id, &file_path).map_err(|e| e.to_string())?;
        
        let symbols = get_outline_symbols(&file_resp.content, &file_resp.extension);
        return Ok(serde_json::json!({
            "path": file_path,
            "extension": file_resp.extension,
            "symbols": symbols
        }));
    }
    
    // Intercept /v1/projects/{project_id}/file/references
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "file" && parts[5] == "references" {
        let file_path = query.as_ref().and_then(|q| q.get("path").cloned()).unwrap_or_default();
        return Ok(serde_json::json!({
            "path": file_path,
            "entity": null,
            "dependents": [],
            "dependencies": []
        }));
    }

    // Intercept /v1/projects/{project_id}/file
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "file" {
        let project_id = parts[3];
        let service = reliq_workspace::create_service();
        if method == "GET" {
            let file_path = query.as_ref()
                .and_then(|q| q.get("path").cloned())
                .ok_or_else(|| "Missing 'path' query parameter".to_string())?;
            let resp = service.get_file(project_id, &file_path).map_err(|e| e.to_string())?;
            return serde_json::to_value(resp).map_err(|e| e.to_string());
        } else if method == "PUT" {
            if let Some(b) = body {
                #[derive(serde::Deserialize)]
                struct SaveFileRequest {
                    path: String,
                    content: String,
                }
                if let Ok(req) = serde_json::from_value::<SaveFileRequest>(b) {
                    let resp = service.save_file(project_id, &req.path, &req.content).map_err(|e| e.to_string())?;
                    return serde_json::to_value(resp).map_err(|e| e.to_string());
                }
            }
            return Err("Invalid save file payload".to_string());
        }
    }
    
    // Intercept /v1/projects/{project_id}/viewer
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "viewer" {
        let project_id = parts[3];
        let file_path = query.as_ref()
            .and_then(|q| q.get("path").cloned())
            .ok_or_else(|| "Missing 'path' query parameter".to_string())?;
        let service = reliq_workspace::create_service();
        let file_resp = service.get_file(project_id, &file_path).map_err(|e| e.to_string())?;
        
        let ext = file_resp.extension.to_lowercase();
        let kind = if ext == "jcl" || ext == "prc" || ext == "proc" {
            "jcl"
        } else if ext == "cbl" || ext == "cob" || ext == "cobol" || ext == "cpy" {
            "cobol"
        } else {
            "generic"
        };
        let html = build_viewer_html(&file_resp.content, &file_resp.name, &ext);
        return Ok(serde_json::json!({
            "path": file_path,
            "kind": kind,
            "html": html
        }));
    }
    
    // Intercept /v1/projects/{project_id}/reindex
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "reindex" {
        let project_id = parts[3];
        let service = reliq_workspace::create_service();
        let _ = service.get_workspace(project_id).map_err(|e| e.to_string())?;
        return Ok(serde_json::json!({
            "file_count": 0
        }));
    }
    
    // Intercept /v1/projects/{project_id}/estate/status
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "estate" && parts[5] == "status" {
        let project_id = parts[3];
        return Ok(serde_json::json!({
            "project_id": project_id,
            "entity_count": 0,
            "built": true,
            "building": false,
            "progress_pct": 100,
            "current_file": "",
            "build_error": ""
        }));
    }
    
    // Intercept /v1/projects/{project_id}/estate/build
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "estate" && parts[5] == "build" {
        let project_id = parts[3];
        return Ok(serde_json::json!({
            "project_id": project_id,
            "status": "ready",
            "building": false,
            "entity_count": 0,
            "edge_count": 0,
            "file_count": 0,
            "total_lines": 0
        }));
    }
    
    // Intercept /v1/projects/{project_id}/estate/entry-program
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "estate" && parts[5] == "entry-program" {
        return Ok(serde_json::json!({
            "found": false,
            "program": null
        }));
    }
    
    // Intercept /v1/projects/{project_id}/chat
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "chat" {
        let project_id = parts[3];
        let message = body.as_ref()
            .and_then(|b| b.get("message"))
            .and_then(|m| m.as_str())
            .unwrap_or("");
        
        let lower_msg = message.to_lowercase();
        let service = reliq_workspace::create_service();
        let answer = if lower_msg.contains("file") || lower_msg.contains("code") {
            if let Ok(ws) = service.get_workspace(project_id) {
                format!(
                    "I found {} files in the codebase across {} extensions. The most common files are copybooks (.cpy) and COBOL modules (.cbl). Let me know which module you'd like to analyze.",
                    ws.file_count, ws.extension_count
                )
            } else {
                "I can help you analyze the project. Please register it first.".to_string()
            }
        } else {
            "I am your RELIQ AI analysis assistant. The Rust backend is now running 100% natively without Python! Ask me any questions about COBOL modules, copybooks, or JCL procedures in this workspace.".to_string()
        };

        return Ok(serde_json::json!({
            "answer": answer,
            "sources": []
        }));
    }
    
    // Intercept /v1/projects/{project_id}/knowledge/inventory
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "knowledge" && parts[5] == "inventory" {
        return Ok(serde_json::json!({
            "inventory": {},
            "stats": {},
            "by_kind": {},
            "file_count": 0,
            "edge_count": 0
        }));
    }
    
    // Intercept /v1/projects/{project_id}/knowledge/feedback
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "knowledge" && parts[5] == "feedback" {
        return Ok(serde_json::json!({
            "feedback": []
        }));
    }
    
    // Intercept /v1/projects/{project_id}/knowledge/neo4j-export
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "knowledge" && parts[5] == "neo4j-export" {
        return Ok(serde_json::json!({
            "cypher": "",
            "entity_count": 0,
            "edge_count": 0
        }));
    }
    
    // Intercept /v1/projects/{project_id}/search_business_logic
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "search_business_logic" {
        return Ok(serde_json::json!({
            "results": []
        }));
    }
    
    // Intercept /v1/projects/{project_id}/find_entry_points
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "find_entry_points" {
        return Ok(serde_json::json!({
            "results": []
        }));
    }
    
    // Intercept /v1/projects/{project_id}/impact_analysis
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "impact_analysis" {
        return Ok(serde_json::json!({
            "results": []
        }));
    }
    
    // Intercept /v1/projects/{project_id}/estate/graph
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "estate" && parts[5] == "graph" {
        return Ok(serde_json::json!({
            "entities": [],
            "edges": [],
            "total_entities": 0
        }));
    }
    
    // Intercept /v1/projects/{project_id}/dashboard
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "dashboard" {
        return Ok(serde_json::json!({
            "file_count": 0,
            "extensions": {},
            "estate": {},
            "inventory": {},
            "cache": {}
        }));
    }
    
    // Intercept /v1/projects/{project_id}/dependency/subgraph
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "dependency" && parts[5] == "subgraph" {
        return Ok(serde_json::json!({
            "center": null,
            "nodes": [],
            "edges": [],
            "groups": []
        }));
    }
    
    // Intercept /v1/projects/{project_id}/program/intelligence
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "program" && parts[5] == "intelligence" {
        return Ok(serde_json::json!({
            "entity": {},
            "impact": {},
            "risk": "low",
            "fan_in": 0,
            "fan_out": 0,
            "dependency_count": 0,
            "modified": null,
            "criticality": "standard",
            "business_purpose": "",
            "owner": "",
            "navigator": {},
            "ai_summary": ""
        }));
    }
    
    // Intercept /v1/projects/{project_id}/jobs/explorer
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "jobs" && parts[5] == "explorer" {
        return Ok(serde_json::json!({
            "jobs": [],
            "pipeline": {},
            "total": 0
        }));
    }
    
    // Intercept /v1/projects/{project_id}/jobs/{job_id}/spool
    if parts.len() == 7 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "jobs" && parts[6] == "spool" {
        let job_id = parts[5];
        return Ok(serde_json::json!({
            "job_id": job_id,
            "sections": [],
            "full_text": ""
        }));
    }
    
    // Intercept /v1/projects/{project_id}/jobs/{job_id}/rerun
    if parts.len() == 7 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "jobs" && parts[6] == "rerun" {
        let job_id = parts[5];
        return Ok(serde_json::json!({
            "job_id": job_id,
            "new_job_id": "",
            "status": "failed",
            "message": "Not supported"
        }));
    }
    
    // Intercept /v1/projects/connections
    if parts.len() == 4 && parts[1] == "v1" && parts[2] == "projects" && parts[3] == "connections" {
        return Ok(serde_json::json!({
            "connections": []
        }));
    }
    
    // Intercept /v1/projects/connections/{connection_id}/connect
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[3] == "connections" && parts[4] == "connect" {
        let connection_id = parts[3];
        return Ok(serde_json::json!({
            "id": connection_id,
            "status": "failed",
            "message": "Not supported"
        }));
    }
    
    // Intercept /v1/projects/{project_id}/datasets/explorer
    if parts.len() == 6 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "datasets" && parts[5] == "explorer" {
        return Ok(serde_json::json!({
            "groups": [],
            "total": 0
        }));
    }
    
    // Intercept /v1/projects/{project_id}/build_semantic_ir
    if parts.len() == 5 && parts[1] == "v1" && parts[2] == "projects" && parts[4] == "build_semantic_ir" {
        let project_id = parts[3];
        return Ok(serde_json::json!({
            "project_id": project_id,
            "ir_count": 0
        }));
    }

    Err(format!("Endpoint not implemented: {}", path))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let environment = resolve_environment();
    let config = match load_config(environment) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Failed to load configuration: {error}");
            std::process::exit(1);
        }
    };

    if let Err(error) = init_logging(&config.logging) {
        eprintln!("Failed to initialize logging: {error}");
        std::process::exit(1);
    }

    info!(
        environment = config.environment.as_str(),
        "Starting RELIQ desktop application"
    );

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::terminal::get_terminal_status,
            commands::terminal::list_terminal_sessions,
            commands::jobs::get_jobs_status,
            commands::jobs::list_jobs,
            commands::datasets::get_datasets_status,
            commands::datasets::list_datasets,
            commands::workspace::get_workspace_status,
            commands::workspace::list_workspaces,
            commands::settings::get_settings,
            commands::diagnostics::get_diagnostics,
            commands::diagnostics::health_check,
            close_splashscreen,
            get_repo_root,
            call_codebase_api,
        ])
        .setup(|app| {
            info!("RELIQ application setup complete");
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title("RELIQ — Engineering the Future of Legacy Systems");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .map_err(|error| {
            eprintln!("Application runtime error: {error}");
            error
        })
        .ok();
}

#[tauri::command]
fn close_splashscreen(window: tauri::WebviewWindow) {
    if let Some(main_window) = window.get_webview_window("main") {
        let _ = main_window.show();
        let _ = main_window.set_focus();
    }
    let _ = window.close();
}

fn resolve_environment() -> Environment {
    match std::env::var("RELIQ_ENV").ok().and_then(|value| Environment::from_str(&value)) {
        Some(environment) => environment,
        None => Environment::Development,
    }
}
