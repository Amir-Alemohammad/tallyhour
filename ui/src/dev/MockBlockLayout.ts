import { MOCK_CALENDAR } from "../constants/mock";
import { MINUTES_PER_DAY, MINUTES_PER_HOUR } from "../constants/time";
import type { MockBlockSpan, MockColumnSlot } from "../types/mock";

/**
 * Where calendar blocks sit and how overlapping ones share a day. Sanctioned
 * Rust-authoritative duplicate (ruling F12) of `CalendarWindow` and `ColumnLayout`,
 * only for the dev mock.
 */
export class MockBlockLayout {
  /** Clips an entry that starts on the day of `dayStartMs` to the window; none is hidden. */
  static span(dayStartMs: number, startMs: number, endMs: number): MockBlockSpan {
    const first = MOCK_CALENDAR.firstHour * MINUTES_PER_HOUR;
    const last = MOCK_CALENDAR.endHour * MINUTES_PER_HOUR;
    const windowMinutes = last - first;
    const start = MockBlockLayout.minuteOfDay(new Date(startMs));
    const end = MockBlockLayout.endMinute(new Date(dayStartMs), start, new Date(endMs));
    const clamp = (minute: number) => Math.min(Math.max(minute, first), last);
    const top = clamp(start) - first;
    const visible = clamp(end) - first - top;
    return {
      top: Math.min(top, windowMinutes - MOCK_CALENDAR.minBlockMinutes),
      height: Math.max(visible, MOCK_CALENDAR.minBlockMinutes),
      visible,
      cut_top: start < first,
      cut_bottom: end > last,
    };
  }

  /** One slot per `[top, bottom]` extent, in input order; touching blocks do not overlap. */
  static columns(extents: [number, number][]): MockColumnSlot[] {
    const slots = extents.map(() => ({ column: 0, columns: 1 }));
    let cluster: number[] = [];
    let bottoms: number[] = [];
    let clusterBottom = Number.NEGATIVE_INFINITY;
    for (const index of MockBlockLayout.sorted(extents)) {
      const [top, bottom] = extents[index];
      if (top >= clusterBottom) {
        MockBlockLayout.close(slots, cluster, bottoms.length);
        cluster = [];
        bottoms = [];
        clusterBottom = Number.NEGATIVE_INFINITY;
      }
      slots[index].column = MockBlockLayout.place(bottoms, top, bottom);
      cluster.push(index);
      clusterBottom = Math.max(clusterBottom, bottom);
    }
    MockBlockLayout.close(slots, cluster, bottoms.length);
    return slots;
  }

  private static sorted(extents: [number, number][]): number[] {
    const height = (i: number) => extents[i][1] - extents[i][0];
    return extents
      .map((_, index) => index)
      .sort((a, b) => extents[a][0] - extents[b][0] || height(b) - height(a) || a - b);
  }

  /** First fit: the first column free at `top`, else a new one. */
  private static place(bottoms: number[], top: number, bottom: number): number {
    const free = bottoms.findIndex((end) => end <= top);
    if (free === -1) return bottoms.push(bottom) - 1;
    bottoms[free] = bottom;
    return free;
  }

  private static close(slots: MockColumnSlot[], cluster: number[], columns: number): void {
    for (const index of cluster) slots[index].columns = columns;
  }

  private static minuteOfDay(at: Date): number {
    return at.getHours() * MINUTES_PER_HOUR + at.getMinutes();
  }

  /** Midnight when the end is on a later date; the start when the wall clock went backwards. */
  private static endMinute(day: Date, startMinute: number, end: Date): number {
    const later =
      new Date(end.getFullYear(), end.getMonth(), end.getDate()) >
      new Date(day.getFullYear(), day.getMonth(), day.getDate());
    return later ? MINUTES_PER_DAY : Math.max(MockBlockLayout.minuteOfDay(end), startMinute);
  }
}
