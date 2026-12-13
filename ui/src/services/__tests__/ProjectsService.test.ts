import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import type { ProjectInput } from "../../types/generated/ProjectInput";
import { ProjectsService } from "../ProjectsService";

afterEach(() => clearMocks());

const input: ProjectInput = {
  name: "Ops",
  color: "#4C8DFF",
  billable_default: true,
  estimate_hours: "10",
};

describe("ProjectsService", () => {
  it("sends snake_case keys", async () => {
    const calls = IpcRecorder.start();
    const s = new ProjectsService();
    await s.getPage(true);
    await s.add(input);
    await s.edit(3, input);
    await s.setArchived(3, true);
    await s.remove(3);
    expect(calls).toEqual([
      ["get_projects_page", { include_archived: true }],
      ["add_project", { input }],
      ["edit_project", { id: 3, input }],
      ["set_project_archived", { id: 3, archived: true }],
      ["delete_project", { id: 3 }],
    ]);
  });
});
