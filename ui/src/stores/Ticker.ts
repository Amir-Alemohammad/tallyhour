import { readable, type Readable } from "svelte/store";
import { MS_PER_SECOND } from "../constants/time";

export class Ticker {
  readonly now: Readable<number> = readable(Date.now(), (set) => {
    set(Date.now());
    const timer = setInterval(() => set(Date.now()), MS_PER_SECOND);
    return () => clearInterval(timer);
  });
}
