import { describe, expect, it } from "vitest";
import { CalendarFixture } from "../../test/CalendarFixture";
import { CalendarLayout } from "../CalendarLayout";

const tueSprint = CalendarFixture.week().days[1].blocks[0];
const tueEntry4 = CalendarFixture.week().days[1].blocks[1];

describe("CalendarLayout", () => {
  it("minutes to pixels at 40px per hour", () => {
    expect(CalendarLayout.px(90)).toBe(60);
    expect(CalendarLayout.gridHeight(780)).toBe(520);
  });

  it("styles a block in its column", () => {
    expect(CalendarLayout.blockStyle(tueEntry4, 60)).toBe(
      "top: 120px; height: 38px; left: calc(50% + 3px); width: calc(50% - 6px)",
    );
    expect(CalendarLayout.blockStyle({ ...tueSprint, column: 0, columns: 1 }, 90)).toBe(
      "top: 80px; height: 58px; left: calc(0% + 3px); width: calc(100% - 6px)",
    );
  });

  it("styles a block in the third of three columns", () => {
    expect(CalendarLayout.blockStyle({ ...tueSprint, column: 2, columns: 3 }, 60)).toBe(
      "top: 80px; height: 38px; left: calc(66.66666666666667% + 3px); width: calc(33.333333333333336% - 6px)",
    );
  });

  it("a 30-minute minimum block is drawn 18px tall", () => {
    expect(CalendarLayout.blockStyle({ ...tueSprint, top: 750, height: 30 }, 30)).toContain(
      "height: 18px",
    );
  });
});
