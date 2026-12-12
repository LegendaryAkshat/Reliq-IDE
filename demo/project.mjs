const sourceFile = /\.(cbl|cob|cobol|cpy|copy|jcl|job|proc)$/i;
const limit = 5 * 1024 * 1024;
const decoder = new TextDecoder("utf-8", { fatal: true });
const invalid = "Invalid or unsupported ZIP. Use an unencrypted, standard ZIP archive.";

// Read the central directory first so unrelated files are never inflated.
async function* unzip(bytes, reserve) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
  const word = (i) => view.getUint16(i, true);
  const long = (i) => view.getUint32(i, true);
  let end = bytes.length - 22;
  while (
    end >= Math.max(0, bytes.length - 65557) &&
    (long(end) !== 0x06054b50 || end + 22 + word(end + 20) !== bytes.length)
  )
    end--;
  if (end < Math.max(0, bytes.length - 65557) || long(end + 4) || word(end + 10) > 5000)
    throw Error(invalid);
  let pos = long(end + 16);
  for (let i = 0; i < word(end + 10); i++) {
    if (long(pos) !== 0x02014b50) throw Error(invalid);
    const entry = pos;
    const length = word(entry + 28);
    pos += 46 + length + word(entry + 30) + word(entry + 32);
    const name = new TextDecoder().decode(bytes.subarray(entry + 46, entry + 46 + length));
    if (!sourceFile.test(name) || /(^|\/)(__MACOSX\/|\._)/.test(name)) continue;
    const size = long(entry + 24);
    reserve(size);
    const local = long(entry + 42);
    const method = word(entry + 10);
    if (word(entry + 8) & 1 || ![0, 8].includes(method) || long(local) !== 0x04034b50)
      throw Error(invalid);
    const start = local + 30 + word(local + 26) + word(local + 28);
    const data = bytes.subarray(start, start + long(entry + 20));
    let output = data;
    if (method === 8) {
      output = new Uint8Array(size);
      const reader = new Blob([data])
        .stream()
        .pipeThrough(new DecompressionStream("deflate-raw"))
        .getReader();
      let offset = 0;
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        if (offset + value.length > size) {
          await reader.cancel();
          throw Error(invalid);
        }
        output.set(value, offset);
        offset += value.length;
      }
      if (offset !== size) throw Error(invalid);
    }
    let crc = -1;
    for (const byte of output) {
      crc ^= byte;
      for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
    }
    if (output.length !== size || ~crc >>> 0 !== long(entry + 16)) throw Error(invalid);
    yield [name, output];
  }
}

export async function readProject(files) {
  if (files.length > 100 || files.reduce((sum, file) => sum + file.size, 0) > 4 * limit)
    throw Error("Choose up to 100 files totaling 20 MiB or less.");
  let total = 0,
    count = 0;
  function reserve(size) {
    total += size;
    if (++count > 100 || total > limit)
      throw Error("Limit exceeded. Choose up to 100 sources totaling 5 MiB.");
  }
  const programs = Object.create(null);
  const filenames = Object.create(null);
  const skipped = [];
  function add(name, bytes) {
    let source;
    try {
      source = decoder.decode(bytes).replace(/\r\n?/g, "\n");
    } catch {
      throw Error(name + " must be UTF-8 text.");
    }
    if (source.includes("\0")) throw Error(name + " contains binary data.");
    if (name.length > 512 || source.split("\n", 20001).length > 20000)
      throw Error("Use paths up to 512 characters and sources up to 20,000 lines each.");
    const stem = name
      .split(/[\\/]/)
      .pop()
      .replace(/\.[^.]+$/, "")
      .toUpperCase();
    const jcl = /\.(jcl|job|proc)$/i.test(name);
    const { ids, calls } = jcl ? scanJob(source) : scan(source);
    if (jcl) {
      if (ids.length > 1) throw Error("Use one JOB per JCL file in " + name);
      ids[0] = (name.toLowerCase().endsWith(".proc") ? "PROC:" : "JOB:") + (ids[0] || stem);
    } else if (!ids.length && /\.(cpy|copy)$/i.test(name)) ids.push("COPY:" + stem);
    if (ids.some((id) => !/^(?:(?:COPY|JOB|PROC):)?[\w@$#-]+$/.test(id)))
      throw Error("Unsupported member name in " + name);
    if (
      calls.length > 2000 ||
      [...ids, ...calls.map((call) => call.target)].some((id) => id.length > 64)
    )
      throw Error("Use up to 2,000 dependencies per file and program names up to 64 characters.");
    if (!ids.length) return skipped.push(name);
    if (ids.length > 1) throw Error("Split " + name + " into one PROGRAM-ID per file.");
    const id = ids[0];
    if (id.includes(":") && Object.hasOwn(programs, id))
      throw Error("Duplicate member " + id + " in " + filenames[id] + " and " + name);
    if (Object.hasOwn(programs, id))
      throw Error("Duplicate PROGRAM-ID " + id + " in " + filenames[id] + " and " + name);
    programs[id] = source;
    filenames[id] = name;
  }
  for (const file of files) {
    const bytes = new Uint8Array(await file.arrayBuffer());
    if (/\.zip$/i.test(file.name)) {
      try {
        for await (const [name, data] of unzip(bytes, reserve)) add(name, data);
      } catch (error) {
        if (error instanceof RangeError || error instanceof TypeError || error instanceof DOMException)
          throw Error(invalid);
        throw error;
      }
    } else if (sourceFile.test(file.name)) {
      reserve(bytes.length);
      add(file.name, bytes);
    } else throw Error("Unsupported file: " + file.name);
  }
  if (!Object.keys(programs).length) throw Error("No COBOL programs, copybooks or JCL found.");
  return { programs, filenames, skipped };
}

export function scanJob(source) {
  const ids = [],
    calls = [];
  let step,
    start,
    continuation = "";
  for (const [i, raw] of source.split("\n").entries()) {
    const line = raw.slice(0, 71).toUpperCase();
    if (!line.startsWith("//") || line.startsWith("//*")) continue;
    const job = /^\/\/([\w@$#-]+)\s+JOB\b/.exec(line);
    if (job) ids.push(job[1]);
    const exec = /^\/\/([\w@$#-]*)\s+EXEC\s+(.*)/.exec(line);
    if (exec) {
      step = exec[1] || "(unnamed)";
      start = i + 1;
      continuation = exec[2].trim();
    } else if (continuation && /^\/\/\s+/.test(line)) continuation += line.slice(2).trim();
    else {
      continuation = "";
      continue;
    }
    if (/=$/.test(continuation)) continue;
    const match = /^(?:(PGM|PROC)\s*=\s*)?['"]?([&\w@$#-]+)/.exec(continuation);
    if (match) {
      const target = match[2].startsWith("&")
        ? "SYMBOL:" + match[2].slice(1)
        : (match[1] === "PGM" ? "" : "PROC:") + match[2];
      calls.push({ target, line: start, kind: "EXEC", step });
    }
    continuation = "";
  }
  return { ids, calls, complexity: null, branches: null };
}

const literal = (token) => /^(['"])([\w@$#-]+)\s*\1$/.exec(token)?.[2];
const word = (token) => !!token && /^[\w@$#-]+$/.test(token);

// Keep assignments as possible values. Multiple values or external writes leave the call unresolved.
export function scan(source) {
  const ids = [],
    calls = [],
    values = new Map();
  let prev = "",
    before = "",
    third = "",
    refLine,
    declaration,
    branches = 0,
    decisions = 0;
  function assign(name, value) {
    if (!name) return;
    if (!value || (values.has(name) && values.get(name) !== value)) values.set(name, null);
    else values.set(name, value);
  }
  for (const [i, raw] of source.split("\n").entries()) {
    if (raw.length > 16384) throw Error("A source line exceeds 16,384 characters.");
    if (/^[ 0-9]{6}[*\/]/.test(raw) || /^\s*\*>/.test(raw)) continue;
    const line = raw.replace(/^[ 0-9]{6} /, "");
    for (const match of line.matchAll(/\*>|'(?:''|[^'])*'|"(?:""|[^"])*"|[\w@$#-]+|\S/g)) {
      const token = match[0].toUpperCase();
      if (token === "*>") break;
      if (prev === "PROGRAM-ID" && token === ".") continue;
      if (["IF", "EVALUATE", "SEARCH"].includes(token)) branches++;
      if (["IF", "UNTIL"].includes(token) || (prev === "WHEN" && token !== "OTHER")) decisions++;
      if (prev === "PROGRAM-ID" && (literal(token) || word(token))) ids.push(literal(token) || token);
      if (/^\d{1,2}$/.test(prev) && word(token)) declaration = token;
      if (token === ".") declaration = undefined;
      if ((prev === "VALUE" && token !== "IS") || (before === "VALUE" && prev === "IS"))
        assign(declaration, literal(token));
      if (third === "MOVE" && prev === "TO") assign(token, literal(before));
      if (prev === "ACCEPT" || prev === "INITIALIZE") assign(token, null);
      if (prev === "CALL") {
        const target = literal(token);
        if (target) calls.push({ target, line: refLine, kind: "CALL" });
        else if (word(token))
          calls.push({
            target: values.get(token) || "?" + token,
            line: refLine,
            kind: "dynamic",
            variable: token,
          });
      }
      if (prev === "COPY") {
        const member =
          /^['"]([\w@$#-]+)(?:\.(?:CPY|COPY))?['"]$/.exec(token)?.[1] || (word(token) && token);
        if (member) calls.push({ target: "COPY:" + member, line: refLine, kind: "COPY" });
      }
      if (token === "CALL" || token === "COPY") refLine = i + 1;
      third = before;
      before = prev;
      prev = token;
    }
  }
  for (const edge of calls) {
    if (edge.variable && !values.get(edge.variable)) edge.target = "?" + edge.variable;
  }
  return { ids, calls, branches, complexity: 1 + decisions };
}

export function relation(edge) {
  if (edge.kind === "dynamic")
    return edge.target.startsWith("?") ? "unresolved dynamic CALL" : "may call via " + edge.variable;
  if (edge.kind === "COPY") return "includes";
  if (edge.kind === "EXEC") return "EXEC " + edge.step + " runs";
  return "calls";
}
