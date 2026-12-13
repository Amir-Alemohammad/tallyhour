import { expect, it, vi } from "vitest";
import { ViewReloader } from "../ViewReloader";

it("reloads every view without awaiting any of them", () => {
  const pending = new Promise<void>(() => {});
  const first = { reload: vi.fn().mockReturnValue(pending) };
  const second = { reload: vi.fn().mockResolvedValue(undefined) };
  const result = new ViewReloader([first, second]).reload();
  expect(result).toBeUndefined();
  expect(first.reload).toHaveBeenCalledTimes(1);
  expect(second.reload).toHaveBeenCalledTimes(1);
});
