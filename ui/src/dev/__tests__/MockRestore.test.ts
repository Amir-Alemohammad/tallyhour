import { describe, expect, it } from "vitest";
import { MockDb } from "../MockDb";
import { MockRestore } from "../MockRestore";

const NOW = new Date(2026, 11, 11, 10, 24).getTime();

describe("MockRestore", () => {
  it("counts every entry, the running one included", () => {
    const db = new MockDb(NOW);
    expect(db.running()).not.toBeNull();
    const figures = new MockRestore(db, () => NOW).pick().figures;
    const entries = figures.find((f) => f.label === "Entries");
    expect(entries?.value).toBe(db.entries.length.toLocaleString("en-US"));
  });

  it("leaves out the Dates row when there are no entries", () => {
    const db = new MockDb(NOW);
    db.clearEntries();
    const labels = new MockRestore(db, () => NOW).pick().figures.map((f) => f.label);
    expect(labels).not.toContain("Dates");
    expect(labels.at(-1)).toBe("Running timer");
  });
});
