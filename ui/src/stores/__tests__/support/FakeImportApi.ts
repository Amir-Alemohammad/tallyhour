import { vi } from "vitest";
import { DataFixture } from "../../../test/DataFixture";
import type { ImportApi } from "../../../types/api";

export class FakeImportApi implements ImportApi {
  pick = vi.fn<ImportApi["pick"]>().mockResolvedValue(DataFixture.importPreview());
  preview = vi.fn<ImportApi["preview"]>().mockResolvedValue(DataFixture.importPreview());
  commit = vi.fn<ImportApi["commit"]>().mockResolvedValue(DataFixture.importDone());
  cancel = vi.fn<ImportApi["cancel"]>().mockResolvedValue(undefined);
}
