import { expect, it, vi } from "vitest";
import { CatalogSync } from "../CatalogSync";

it("refresh reloads the catalog and the tracker", async () => {
  const catalog = { load: vi.fn().mockResolvedValue(undefined) };
  const tracker = { load: vi.fn().mockResolvedValue(undefined) };
  await new CatalogSync(catalog, tracker).refresh();
  expect(catalog.load).toHaveBeenCalledTimes(1);
  expect(tracker.load).toHaveBeenCalledTimes(1);
});

it("calls onchange once, after both loads resolved", async () => {
  const order: string[] = [];
  const catalog = { load: vi.fn(async () => void order.push("catalog")) };
  const tracker = { load: vi.fn(async () => void order.push("tracker")) };
  const onchange = vi.fn(() => void order.push("onchange"));
  await new CatalogSync(catalog, tracker, onchange).refresh();
  expect(onchange).toHaveBeenCalledTimes(1);
  expect(order.at(-1)).toBe("onchange");
  expect(order).toHaveLength(3);
});
