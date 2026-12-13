import { writable, type Readable } from "svelte/store";
import { TOAST_ACTION_MS, TOAST_MS } from "../constants/toast";
import type { ToastAction, ToastMessage } from "../types/toast";

export class ToastStore {
  private readonly message = writable<ToastMessage | null>(null);
  private timer: ReturnType<typeof setTimeout> | undefined;
  private nextId = 1;

  readonly current: Readable<ToastMessage | null> = { subscribe: this.message.subscribe };

  show(text: string, action?: ToastAction): void {
    clearTimeout(this.timer);
    this.message.set({ id: this.nextId++, text, action });
    this.timer = setTimeout(() => this.dismiss(), action ? TOAST_ACTION_MS : TOAST_MS);
  }

  dismiss(): void {
    clearTimeout(this.timer);
    this.message.set(null);
  }
}
