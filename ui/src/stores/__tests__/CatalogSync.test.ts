import { expect, it, vi } from "vitest";
import { CatalogSync } from "../CatalogSync";

it("refresh reloads the catalog and the tracker", async () => {
  const catalog = { load: vi.fn().mockResolvedValue(undefined) };
  const tracker = { load: vi.fn().mockResolvedValue(undefined) };
  await new CatalogSync(catalog, tracker).refresh();
  expect(catalog.load).toHaveBeenCalledTimes(1);
  expect(tracker.load).toHaveBeenCalledTimes(1);
});
