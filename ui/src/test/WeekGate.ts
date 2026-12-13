import type { FakeCalendarApi } from "../stores/__tests__/support/FakeCalendarApi";
import type { CalendarWeekView } from "../types/generated/CalendarWeekView";

type Settle = { resolve: (view: CalendarWeekView) => void; reject: (error: unknown) => void };

/** Holds each calendar week fetch open until the test settles it, by offset. */
export class WeekGate {
  private readonly pending = new Map<number, Settle>();

  /** Makes every later `api.week(offset)` wait for this gate. */
  install(api: FakeCalendarApi): void {
    api.week.mockImplementation(
      (offset) => new Promise((resolve, reject) => this.pending.set(offset, { resolve, reject })),
    );
  }

  resolve(offset: number, view: CalendarWeekView): void {
    this.settle(offset).resolve(view);
  }

  reject(offset: number, error: unknown): void {
    this.settle(offset).reject(error);
  }

  private settle(offset: number): Settle {
    const settle = this.pending.get(offset);
    if (settle === undefined) throw new Error(`no week fetch is waiting for offset ${offset}`);
    return settle;
  }
}
