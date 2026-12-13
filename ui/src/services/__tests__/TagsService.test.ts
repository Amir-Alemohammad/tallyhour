import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import { TagsService } from "../TagsService";

afterEach(() => clearMocks());

describe("TagsService", () => {
  it("sends snake_case keys", async () => {
    const calls = IpcRecorder.start();
    const s = new TagsService();
    await s.listRows();
    await s.remove(4);
    expect(calls).toEqual([
      ["list_tag_rows", {}],
      ["delete_tag", { id: 4 }],
    ]);
  });
});
