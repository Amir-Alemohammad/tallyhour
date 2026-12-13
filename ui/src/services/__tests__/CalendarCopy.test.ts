import { describe, expect, it } from "vitest";
import { CalendarCopy } from "../CalendarCopy";

describe("CalendarCopy", () => {
  it("names a slot by its day and hour", () => {
    expect(CalendarCopy.slotAria("Mon, Dec 7", "07:00")).toBe("Add time on Mon, Dec 7 at 07:00");
  });
});
