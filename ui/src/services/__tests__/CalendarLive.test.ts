import { describe, expect, it } from "vitest";
import { CalendarFixture } from "../../test/CalendarFixture";
import { CalendarLive } from "../CalendarLive";

const AS_OF = CalendarFixture.AS_OF;
const [, tue, wed] = CalendarFixture.week().days;
const tueSprint = tue.blocks[0];
const wedLive = wed.blocks[0];

describe("CalendarLive", () => {
  it("a finished block keeps its height", () => {
    expect(CalendarLive.height(tueSprint, AS_OF, AS_OF + 3_600_000)).toBe(90);
  });

  it("the running block grows from its visible part up to the window end", () => {
    const small = { ...wedLive, height: 30, live: { visible_minutes: 10, limit_minutes: 648 } };
    expect(CalendarLive.height(small, AS_OF, AS_OF + 5 * 60_000)).toBe(30);
    expect(CalendarLive.height(small, AS_OF, AS_OF + 25 * 60_000)).toBe(35);
    expect(CalendarLive.height(wedLive, AS_OF, AS_OF + 1000 * 60_000)).toBe(648);
    expect(CalendarLive.height(wedLive, AS_OF, AS_OF - 60_000)).toBe(60);
  });

  it("a block that started above the window grows once the clock crosses 07:00", () => {
    const early = { ...wedLive, height: 30, live: { visible_minutes: -30, limit_minutes: 780 } };
    expect(CalendarLive.height(early, AS_OF, AS_OF + 20 * 60_000)).toBe(30);
    expect(CalendarLive.height(early, AS_OF, AS_OF + 75 * 60_000)).toBe(45);
  });

  it("day totals add the running minutes only on the running day", () => {
    expect(CalendarLive.dayTotal(tue, AS_OF + 3_600_000)).toBe("2:30");
    expect(CalendarLive.dayTotal(wed, AS_OF + 29.5 * 60_000)).toBe("1:30");
  });
});
