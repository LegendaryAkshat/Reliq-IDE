import { beforeEach, describe, expect, it } from "vitest";

import { useWorkspaceStore } from "./workspace-store";

describe("useWorkspaceStore openFile", () => {
  beforeEach(() => {
    useWorkspaceStore.setState({
      openTabs: [],
      activeTabPath: null,
      graphCenter: { kind: "program", name: "PAYROLL" },
      selectedEntity: { kind: "program", name: "PAYROLL" },
    });
  });

  it("centers the dependency graph when opening a COBOL file", () => {
    useWorkspaceStore.getState().openFile({
      path: "/estate/payroll.cbl",
      name: "payroll.cbl",
      ext: "cbl",
    });

    const state = useWorkspaceStore.getState();
    expect(state.graphCenter).toEqual({ kind: "program", name: "PAYROLL" });
    expect(state.selectedEntity).toEqual({ kind: "program", name: "PAYROLL" });
  });

  it("does not change graph center when opening a markdown file", () => {
    useWorkspaceStore.getState().openFile({
      path: "/docs/README.md",
      name: "README.md",
      ext: "md",
    });

    const state = useWorkspaceStore.getState();
    expect(state.graphCenter).toEqual({ kind: "program", name: "PAYROLL" });
    expect(state.selectedEntity).toEqual({ kind: "program", name: "PAYROLL" });
    expect(state.activeTabPath).toBe("/docs/README.md");
  });

  it("normalizes Windows extended paths when opening a file", () => {
    useWorkspaceStore.setState({
      rootPath: "\\\\?\\C:\\Github\\aws-mainframe-modernization-carddemo",
    });
    useWorkspaceStore.getState().openFile({
      path: "\\?\\C:\\Github\\aws-mainframe-modernization-carddemo\\app\\cbl\\COUSR00C.cbl:10",
      name: "COUSR00C.cbl",
      ext: "cbl",
    });

    const state = useWorkspaceStore.getState();
    expect(state.activeTabPath).toBe("app/cbl/COUSR00C.cbl");
    expect(state.openTabs[0]?.path).toBe("app/cbl/COUSR00C.cbl");
  });
});

describe("useWorkspaceStore investigation chat", () => {
  beforeEach(() => {
    useWorkspaceStore.setState({
      projectId: "proj-a",
      investigationMessages: [{ role: "user", content: "hello" }],
      investigationInput: "draft",
      lastChatSources: [{ kind: "program", label: "PAYROLL", detail: "" }],
    });
  });

  it("clears chat when switching projects", () => {
    useWorkspaceStore.getState().setProject("proj-b", "/other/root");
    const state = useWorkspaceStore.getState();
    expect(state.investigationMessages).toEqual([]);
    expect(state.investigationInput).toBe("");
    expect(state.lastChatSources).toEqual([]);
  });

  it("clears chat on clearProject", () => {
    useWorkspaceStore.getState().clearProject();
    const state = useWorkspaceStore.getState();
    expect(state.investigationMessages).toEqual([]);
    expect(state.investigationInput).toBe("");
    expect(state.lastChatSources).toEqual([]);
  });

  it("clearInvestigationChat resets messages and sources", () => {
    useWorkspaceStore.getState().clearInvestigationChat();
    const state = useWorkspaceStore.getState();
    expect(state.investigationMessages).toEqual([]);
    expect(state.investigationInput).toBe("");
    expect(state.lastChatSources).toEqual([]);
  });
});
