import test from "node:test";
import assert from "node:assert/strict";
import { samples } from "../demo/projects.mjs";
import { readProject, scan } from "../demo/project.mjs";
import { indexProject, investigationMarkdown, sample } from "../demo/sample.mjs";

const file = (name, text) => new File([text], name);
const driver = file(
  "batch.COB",
  [
    "000100 PROGRAM-ID. MAIN.",
    "000200*CALL 'IGNORE'.",
    "000300 DISPLAY \"CALL 'IGNORE'\". *> CALL 'IGNORE'",
    "000400 CALL",
    "000500 'sub'.",
  ].join("\r\n"),
);

test("local evidence preserves paths, cycles, fixed columns and free-form calls", async () => {
  const { programs, filenames, skipped } = await readProject([
    driver,
    file("util.cbl", "program-id. sub.\ncall 'MAIN'. call 'missing'."),
    file("data.cpy", "01 ACCOUNT PIC X."),
  ]);
  const index = indexProject(programs, filenames);
  assert.deepEqual(skipped, []);
  assert.equal(index.filename("COPY:DATA"), "data.cpy");
  assert.deepEqual(index.affected("SUB"), ["MAIN"]);
  assert.equal(index.unresolved, 1);
  assert.match(investigationMarkdown("SUB", index, "time", "hash"), /batch.COB:4 calls SUB/);
});

test("invalid inputs are rejected before replacing the workspace", async () => {
  await assert.rejects(readProject([driver, driver]), /Duplicate/);
  await assert.rejects(readProject([file("bad.zip", "oops")]), /ZIP/);
  await assert.rejects(readProject([file("bad.cob", "hello")]), /No COBOL/);
  await assert.rejects(readProject([file("large.cbl", new Uint8Array(5242881))]), /Limit/);
});

test("payroll walkthrough retains both impact levels", () => {
  const index = indexProject(sample);
  assert.deepEqual(index.affected("TAXCALC"), ["NETPAY", "PAYRUN"]);
  assert.equal(index.unresolved, 2);
});

test("sample projects expose real callers for their initial selection", () => {
  for (const [key, expected] of Object.entries({ payroll: 2, banking: 4, insurance: 3, retail: 4 })) {
    const { programs, focus } = samples[key];
    const index = indexProject(programs);
    assert.equal(index.affected(focus).length, expected, key);
    for (const [id, source] of Object.entries(programs)) assert.deepEqual(scan(source).ids, [id]);
  }
});

test("analytics ignores strings and comments and counts each caller once", () => {
  const source = "IF OK DISPLAY 'SEARCH' END-IF. *> EVALUATE X\nCALL 'B'. CALL 'B'.";
  assert.equal(scan(source).branches, 1);
  const index = indexProject({ A: source, B: "GOBACK." });
  assert.deepEqual(index.callers("B"), ["A"]);
  assert.equal(index.calls.A.length, 2);
});

test("nested copybook impact reaches a JCL job through a procedure", async () => {
  const { programs, filenames } = await readProject([
    file("job.jcl", "//DAILY JOB CLASS=B\n//*SKIP EXEC PGM=BAD\n//A EXEC PROC=POST"),
    file("POST.proc", "//STEP EXEC PGM=MAIN,\n// PARM='XYZ'"),
    file("main.cbl", "PROGRAM-ID. MAIN. COPY 'TOTAL.cpy'."),
    file("total.cpy", "COPY DETAIL."),
    file("DETAIL.copy", "01 X PIC X."),
  ]);
  const idx = indexProject(programs, filenames);
  assert.deepEqual(idx.affected("COPY:DETAIL"), ["COPY:TOTAL", "MAIN", "PROC:POST", "JOB:DAILY"]);
  assert.equal(idx.unresolved, 0);
  assert.match(
    investigationMarkdown("COPY:DETAIL", idx, "time", "rev"),
    /job.jcl:3 EXEC A runs PROC:POST/,
  );
});

test("dynamic candidates require a prior unambiguous literal", () => {
  const target = (source) => scan(source).calls[0].target;
  assert.equal(target("01 DEST PIC X(8) VALUE IS 'sub'. CALL DEST."), "SUB");
  assert.equal(target("MOVE 'SUB' TO DEST CALL DEST"), "SUB");
  assert.equal(target("MOVE 'A' TO DEST MOVE 'B' TO DEST CALL DEST"), "?DEST");
  assert.equal(target("CALL DEST MOVE 'B' TO DEST"), "?DEST");
  assert.equal(target("MOVE 'A' TO DEST ACCEPT DEST CALL DEST"), "?DEST");
});
test("cycles exclude upstream jobs and include recursive programs", () => {
  const idx = indexProject({ ...samples.batch.programs, SELF: "CALL 'SELF'." });
  assert.deepEqual(
    idx.cycles.map((group) => group.sort()),
    [["RECON", "VERIFY"], ["SELF"]],
  );
  assert.equal(idx.details.RECON.complexity, 2);
  assert.equal(idx.details["JOB:ENDDAY"].complexity, null);
  assert.match(investigationMarkdown("RECON", idx, "time", "rev"), /may call via WS-CHECK VERIFY/);
  assert.equal(scan("IF A PERFORM UNTIL B EVALUATE TRUE WHEN C WHEN D WHEN OTHER").complexity, 5);
});
