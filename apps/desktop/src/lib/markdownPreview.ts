function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function inlineMarkdown(text: string): string {
  let out = escapeHtml(text);
  out = out.replace(/!\[([^\]]*)\]\(([^)]+)\)/g, '<img alt="$1" src="$2" loading="lazy" />');
  out = out.replace(/`([^`]+)`/g, "<code>$1</code>");
  out = out.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
  out = out.replace(/__([^_]+)__/g, "<strong>$1</strong>");
  out = out.replace(/\*([^*]+)\*/g, "<em>$1</em>");
  out = out.replace(/_([^_]+)_/g, "<em>$1</em>");
  out = out.replace(/~~([^~]+)~~/g, "<del>$1</del>");
  out = out.replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2" target="_blank" rel="noopener noreferrer">$1</a>');
  out = out.replace(
    /(?<![\w/])(https?:\/\/[^\s<]+[^\s<.,;:!?])/g,
    '<a href="$1" target="_blank" rel="noopener noreferrer">$1</a>',
  );
  return out;
}

function isTableDivider(line: string): boolean {
  const trimmed = line.trim();
  if (!trimmed.includes("|")) return false;
  return trimmed
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .every((cell) => /^:?-{3,}:?$/.test(cell.trim()));
}

function parseTableRow(line: string): string[] {
  const trimmed = line.trim().replace(/^\|/, "").replace(/\|$/, "");
  return trimmed.split("|").map((cell) => cell.trim());
}

function renderTable(header: string[], rows: string[][]): string {
  const head = header.map((cell) => `<th>${inlineMarkdown(cell)}</th>`).join("");
  const body = rows
    .map((row) => `<tr>${row.map((cell) => `<td>${inlineMarkdown(cell)}</td>`).join("")}</tr>`)
    .join("");
  return `<div class="md-table-wrap"><table><thead><tr>${head}</tr></thead><tbody>${body}</tbody></table></div>`;
}

export function renderMarkdown(markdown: string): string {
  const lines = markdown.replace(/\r\n/g, "\n").split("\n");
  const html: string[] = [];
  let inCode = false;
  let codeLang = "";
  let codeLines: string[] = [];
  let listType: "ul" | "ol" | null = null;
  let listDepth = 0;
  let quoteLines: string[] = [];

  function closeList() {
    if (!listType) return;
    for (let i = listDepth; i > 0; i -= 1) {
      html.push(`</${listType}>`);
    }
    listType = null;
    listDepth = 0;
  }

  function flushQuote() {
    if (!quoteLines.length) return;
    const body = quoteLines.map((line) => `<p>${inlineMarkdown(line)}</p>`).join("");
    html.push(`<blockquote>${body}</blockquote>`);
    quoteLines = [];
  }

  for (let i = 0; i < lines.length; i += 1) {
    const raw = lines[i];
    const line = raw.trimEnd();

    if (line.startsWith("```")) {
      flushQuote();
      closeList();
      if (!inCode) {
        inCode = true;
        codeLang = line.slice(3).trim();
        codeLines = [];
      } else {
        const langClass = codeLang ? ` class="language-${escapeHtml(codeLang)}"` : "";
        html.push(`<pre><code${langClass}>${escapeHtml(codeLines.join("\n"))}</code></pre>`);
        inCode = false;
        codeLang = "";
        codeLines = [];
      }
      continue;
    }

    if (inCode) {
      codeLines.push(raw);
      continue;
    }

    const quote = line.match(/^>\s?(.*)$/);
    if (quote) {
      closeList();
      quoteLines.push(quote[1]);
      continue;
    }
    flushQuote();

    if (!line.trim()) {
      closeList();
      continue;
    }

    if (/^(-{3,}|\*{3,}|_{3,})$/.test(line.trim())) {
      closeList();
      html.push("<hr />");
      continue;
    }

    const heading = line.match(/^(#{1,6})\s+(.+)$/);
    if (heading) {
      closeList();
      const level = heading[1].length;
      html.push(`<h${level}>${inlineMarkdown(heading[2])}</h${level}>`);
      continue;
    }

    const next = lines[i + 1] ?? "";
    if (line.includes("|") && isTableDivider(next)) {
      closeList();
      const header = parseTableRow(line);
      i += 1;
      const rows: string[][] = [];
      while (i + 1 < lines.length) {
        const candidate = lines[i + 1].trim();
        if (!candidate || !candidate.includes("|") || isTableDivider(candidate)) break;
        rows.push(parseTableRow(candidate));
        i += 1;
      }
      html.push(renderTable(header, rows));
      continue;
    }

    const task = line.match(/^[-*+]\s+\[([ xX])\]\s+(.+)$/);
    if (task) {
      const checked = task[1].toLowerCase() === "x";
      if (listType !== "ul") {
        closeList();
        listType = "ul";
        listDepth = 1;
        html.push('<ul class="md-task-list">');
      }
      html.push(
        `<li class="md-task-item"><input type="checkbox" disabled ${checked ? "checked" : ""} /> ${inlineMarkdown(task[2])}</li>`,
      );
      continue;
    }

    const ul = line.match(/^(\s*)[-*+]\s+(.+)$/);
    if (ul) {
      const depth = Math.floor(ul[1].length / 2) + 1;
      if (listType !== "ul") {
        closeList();
        listType = "ul";
        html.push("<ul>");
        listDepth = 1;
      }
      while (listDepth < depth) {
        html.push("<ul>");
        listDepth += 1;
      }
      while (listDepth > depth) {
        html.push("</ul>");
        listDepth -= 1;
      }
      html.push(`<li>${inlineMarkdown(ul[2])}</li>`);
      continue;
    }

    const ol = line.match(/^(\s*)\d+\.\s+(.+)$/);
    if (ol) {
      const depth = Math.floor(ol[1].length / 2) + 1;
      if (listType !== "ol") {
        closeList();
        listType = "ol";
        html.push("<ol>");
        listDepth = 1;
      }
      while (listDepth < depth) {
        html.push("<ol>");
        listDepth += 1;
      }
      while (listDepth > depth) {
        html.push("</ol>");
        listDepth -= 1;
      }
      html.push(`<li>${inlineMarkdown(ol[2])}</li>`);
      continue;
    }

    closeList();
    html.push(`<p>${inlineMarkdown(line)}</p>`);
  }

  flushQuote();
  closeList();
  if (inCode && codeLines.length) {
    const langClass = codeLang ? ` class="language-${escapeHtml(codeLang)}"` : "";
    html.push(`<pre><code${langClass}>${escapeHtml(codeLines.join("\n"))}</code></pre>`);
  }

  return html.join("\n");
}
