import { describe, expect, it } from "vitest";
import { MockDuration } from "../MockDuration";

describe("MockDuration", () => {
  it("prints a clock-style duration as hours and minutes", () => {
    expect(MockDuration.printed("0:00")).toBe("0h 00m");
    expect(MockDuration.printed("150:45")).toBe("150h 45m");
    expect(MockDuration.printed("+5:45")).toBe("+5h 45m");
    expect(MockDuration.printed("−0:45")).toBe("−0h 45m");
  });

  it("leaves other text alone", () => {
    expect(MockDuration.printed("45.5%")).toBe("45.5%");
    expect(MockDuration.printed("Nov 2–8")).toBe("Nov 2–8");
  });
});
