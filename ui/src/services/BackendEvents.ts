import { listen } from "@tauri-apps/api/event";
import type { EventName, EventsApi } from "../types/api";

export class BackendEvents implements EventsApi {
  listen<T>(name: EventName, handler: (payload: T) => void): Promise<() => void> {
    return listen<T>(name, (event) => handler(event.payload));
  }
}
