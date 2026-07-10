import { describe, expect, it } from "vitest";

import { normalizeFilePath } from "./normalizeFilePath";
import { splitChatMessageLinks } from "./chatMessageLinks";

describe("splitChatMessageLinks", () => {
  it("linkifies program names and file paths in plain text", () => {
    const content =
      "Change COTRN02C at \\\\?\\C:\\Github\\demo\\app\\cbl\\COTRN02C.cbl for interest.";
    const segments = splitChatMessageLinks(content);
    const links = segments.filter((s) => s.type === "link");
    expect(links.some((l) => l.linkKind === "program" && l.value === "COTRN02C")).toBe(true);
    expect(links.some((l) => l.linkKind === "path" && l.value.includes("COTRN02C.cbl"))).toBe(true);
  });

  it("captures full \\\\?\\ extended path including prefix", () => {
    const content =
      "File path: \\\\?\\C:\\Github\\aws-mainframe-modernization-carddemo\\app\\cbl\\COUSR00C.cbl";
    const links = splitChatMessageLinks(content).filter((s) => s.type === "link" && s.linkKind === "path");
    expect(links).toHaveLength(1);
    expect(links[0]!.value).toBe(
      "\\\\?\\C:\\Github\\aws-mainframe-modernization-carddemo\\app\\cbl\\COUSR00C.cbl",
    );
  });

  it("normalizes captured extended path to project-relative", () => {
    const root = "\\\\?\\C:\\Github\\aws-mainframe-modernization-carddemo";
    const content =
      "File path: \\\\?\\C:\\Github\\aws-mainframe-modernization-carddemo\\app\\cbl\\COUSR00C.cbl:42";
    const pathLink = splitChatMessageLinks(content).find((s) => s.linkKind === "path");
    expect(pathLink?.value).toContain("COUSR00C.cbl");
    expect(normalizeFilePath(pathLink!.value, root)).toBe("app/cbl/COUSR00C.cbl");
  });

  it("does not treat common words as programs", () => {
    const segments = splitChatMessageLinks("You should change the program logic.");
    expect(segments.every((s) => s.type === "text")).toBe(true);
  });
});
