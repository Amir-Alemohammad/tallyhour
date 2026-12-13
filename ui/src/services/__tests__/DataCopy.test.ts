import { describe, expect, it } from "vitest";
import { DataCopy } from "../DataCopy";

describe("DataCopy", () => {
  it("words the sample date and the hidden skip lines", () => {
    expect(DataCopy.orderSample("03/04/2026")).toBe("The first date in the file is 03/04/2026.");
    expect(DataCopy.more(5)).toBe("… and 5 more");
  });
});
