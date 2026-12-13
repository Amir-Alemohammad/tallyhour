import { writable, type Writable } from "svelte/store";
import type { Screen } from "../types/nav";

export class NavStore {
  readonly screen: Writable<Screen> = writable("tracker");
}
