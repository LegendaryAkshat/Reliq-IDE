const sourceFile = /\.(cbl|cob|cobol|cpy)$/i;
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
    const { ids, calls } = scan(source);
    if (
      calls.length > 2000 ||
      [...ids, ...calls.map((call) => call.target)].some((id) => id.length > 64)
    )
      throw Error("Use up to 2,000 literal calls per file and program names up to 64 characters.");
    if (!ids.length) return skipped.push(name);
    if (ids.length > 1) throw Error("Split " + name + " into one PROGRAM-ID per file.");
    const id = ids[0];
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
  if (!Object.keys(programs).length)
    throw Error("No COBOL programs found. Include a source with a PROGRAM-ID.");
  return { programs, filenames, skipped };
}

// Tokenize before matching statements to exclude comments and quoted DISPLAY text.
export function scan(source) {
  const ids = [],
    calls = [];
  let pending = "",
    callLine,
    branches = 0;
  for (const [i, raw] of source.split("\n").entries()) {
    if (raw.length > 16384) throw Error("A source line exceeds 16,384 characters.");
    if (/^[ 0-9]{6}[*\/]/.test(raw) || /^\s*\*>/.test(raw)) continue;
    const line = raw.replace(/^[ 0-9]{6} /, "");
    for (const match of line.matchAll(/\*>|'(?:''|[^'])*'|"(?:""|[^"])*"|[\w-]+|\S/g)) {
      const token = match[0].toUpperCase();
      if (token === "*>") break;
      if (["IF", "EVALUATE", "SEARCH"].includes(token)) branches++;
      if (pending === "PROGRAM-ID" && token === ".") continue;
      const literal = /^(['"])([\w-]+)\1$/.exec(token)?.[2];
      if (pending === "PROGRAM-ID" && (literal || /^[\w-]+$/.test(token))) ids.push(literal || token);
      if (pending === "CALL" && literal) calls.push({ target: literal, line: callLine });
      pending = token;
      if (token === "CALL") callLine = i + 1;
    }
  }
  return { ids, calls, branches };
}
