import { EVENTS } from "../constants/events";
import type { EventsApi } from "../types/api";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import { ErrorReporter } from "./ErrorReporter";
import type { IdleStore } from "./IdleStore";
import type { TimerSync } from "./TimerSync";
import type { ToastStore } from "./ToastStore";

/** Routes the backend's events to the stores that react to them. */
export class EventWiring {
  private readonly errors: ErrorReporter;

  constructor(
    private readonly events: EventsApi,
    private readonly timer: TimerSync,
    private readonly idle: IdleStore,
    toasts: ToastStore,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  /**
   * Starts listening in the background and returns a synchronous stop. A start failure is
   * toasted; stopping before the start has finished unlistens as soon as it does.
   */
  watch(): () => void {
    const started = this.errors.run(() => this.start());
    let stopped = false;
    return () => {
      if (stopped) return;
      stopped = true;
      void started.then((stop) => stop?.());
    };
  }

  /** Resolves to one function that stops both listeners; a failure leaves none registered. */
  async start(): Promise<() => void> {
    const stopTimer = await this.events.listen<null>(EVENTS.timerChanged, () => {
      void this.timer.refresh();
      void this.idle.load();
    });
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
