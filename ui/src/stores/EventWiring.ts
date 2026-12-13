import { EVENTS } from "../constants/events";
import type { EventsApi } from "../types/api";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import type { IdleStore } from "./IdleStore";
import type { TimerSync } from "./TimerSync";

/** Routes the backend's events to the stores that react to them. */
export class EventWiring {
  constructor(
    private readonly events: EventsApi,
    private readonly timer: TimerSync,
    private readonly idle: IdleStore,
  ) {}

  /** Resolves to one function that stops both listeners. */
  async start(): Promise<() => void> {
    const stops = await Promise.all([
      this.events.listen<null>(EVENTS.timerChanged, () => void this.timer.refresh()),
      this.events.listen<IdlePromptView>(EVENTS.idlePrompt, (prompt) => this.idle.show(prompt)),
    ]);
    return () => stops.forEach((stop) => stop());
  }
}
