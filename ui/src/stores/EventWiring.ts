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

  /** Resolves to one function that stops both listeners; a failure leaves none registered. */
  async start(): Promise<() => void> {
    const stopTimer = await this.events.listen<null>(
      EVENTS.timerChanged,
      () => void this.timer.refresh(),
    );
    try {
      const stopIdle = await this.events.listen<IdlePromptView>(EVENTS.idlePrompt, (prompt) =>
        this.idle.show(prompt),
      );
      return () => {
        stopTimer();
        stopIdle();
      };
    } catch (failure) {
      stopTimer();
      throw failure;
    }
  }
}
