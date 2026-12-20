import { describe, expect, it } from "vitest";
import { DurationText } from "../DurationText";

describe("DurationText", () => {
  it("formats minutes as H:MM", () => {
    expect(DurationText.hm(9045)).toBe("150:45");
    expect(DurationText.hm(0)).toBe("0:00");
    expect(DurationText.hm(125)).toBe("2:05");
    expect(DurationText.hm(-30)).toBe("0:00");
  });

  it("formats a running clock as H:MM:SS", () => {
    expect(DurationText.hms(5_045_999)).toBe("1:24:05");
    expect(DurationText.hms(-1)).toBe("0:00:00");
  });

  it("formats whole seconds as H:MM:SS", () => {
    expect(DurationText.hmsOfSeconds(14_652)).toBe("4:04:12");
    expect(DurationText.hmsOfSeconds(137_645)).toBe("38:14:05");
    expect(DurationText.hmsOfSeconds(-3)).toBe("0:00:00");
  });
});
