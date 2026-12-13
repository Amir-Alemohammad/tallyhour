import { describe, expect, it } from "vitest";
import { KpiParts } from "../KpiParts";

describe("KpiParts", () => {
  it("splits durations and money", () => {
    expect(KpiParts.duration({ sign: "+", hours: "5", minutes: "45" })).toEqual([
      { text: "+5", kind: "value" },
      { text: "h", kind: "unit" },
      { text: "45", kind: "value" },
      { text: "m", kind: "unit" },
    ]);
    expect(KpiParts.duration({ sign: "", hours: "145", minutes: null })).toHaveLength(2);
    expect(KpiParts.money({ prefix: "", amount: "2,703", suffix: "IRT" })).toEqual([
      { text: "2,703", kind: "value" },
      { text: "IRT", kind: "currency" },
    ]);
    expect(KpiParts.money({ prefix: "$", amount: "2,703.10", suffix: "" })).toEqual([
      { text: "$", kind: "currency" },
      { text: "2,703.10", kind: "value" },
    ]);
  });
});
