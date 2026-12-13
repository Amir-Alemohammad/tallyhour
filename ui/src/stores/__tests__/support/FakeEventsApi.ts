import { vi } from "vitest";
import type { EventName, EventsApi } from "../../../types/api";

export class FakeEventsApi implements EventsApi {
  private readonly handlers = new Map<EventName, Array<(payload: never) => void>>();

  readonly unlisteners: Array<ReturnType<typeof vi.fn<() => void>>> = [];

  listen = vi
    .fn<EventsApi["listen"]>()
    .mockImplementation(async <T>(name: EventName, handler: (payload: T) => void) => {
      this.handlers.set(name, [...(this.handlers.get(name) ?? []), handler]);
      const unlisten = vi.fn<() => void>();
      this.unlisteners.push(unlisten);
      return unlisten;
    });

  emit<T>(name: EventName, payload?: T): void {
    for (const handler of this.handlers.get(name) ?? []) handler(payload as never);
  }
}
