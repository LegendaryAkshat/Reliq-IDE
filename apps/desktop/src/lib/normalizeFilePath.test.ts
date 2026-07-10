import { describe, expect, it } from "vitest";

import { normalizeFilePath, stripExtendedPathPrefix, stripLineSuffix } from "./normalizeFilePath";

describe("stripExtendedPathPrefix", () => {
  it("strips \\\\?\\ prefix", () => {
    expect(stripExtendedPathPrefix("\\\\?\\C:\\Github\\demo\\app\\cbl\\X.cbl")).toBe(
      "C:\\Github\\demo\\app\\cbl\\X.cbl",
    );
  });

  it("strips mangled \\?\\ prefix", () => {
    expect(stripExtendedPathPrefix("\\?\\C:\\Github\\demo\\app\\cbl\\X.cbl")).toBe(
      "C:\\Github\\demo\\app\\cbl\\X.cbl",
    );
  });
});

describe("stripLineSuffix", () => {
  it("removes :line suffix", () => {
    expect(stripLineSuffix("app/cbl/X.cbl:42")).toBe("app/cbl/X.cbl");
  });
});

describe("normalizeFilePath", () => {
  const root = "\\\\?\\C:\\Github\\aws-mainframe-modernization-carddemo";

  it("converts extended absolute path to relative", () => {
    expect(
      normalizeFilePath(
        "\\\\?\\C:\\Github\\aws-mainframe-modernization-carddemo\\app\\cbl\\COUSR00C.cbl",
        root,
      ),
    ).toBe("app/cbl/COUSR00C.cbl");
  });

  it("handles mangled prefix and line suffix", () => {
    expect(
      normalizeFilePath(
        "\\?\\C:\\Github\\aws-mainframe-modernization-carddemo\\app\\cbl\\COUSR00C.cbl:120",
        root,
      ),
    ).toBe("app/cbl/COUSR00C.cbl");
  });

  it("returns relative paths unchanged", () => {
    expect(normalizeFilePath("app/cbl/COUSR00C.cbl", root)).toBe("app/cbl/COUSR00C.cbl");
  });
});
