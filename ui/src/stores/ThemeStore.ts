import { derived, get, writable, type Readable } from "svelte/store";
import { TOGGLE_LABEL } from "../constants/theme";
import { ThemeController } from "../services/ThemeController";
import type { ThemeApi } from "../types/api";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { ResolvedTheme, SystemMedia } from "../types/theme";

export class ThemeStore {
  private readonly choiceState = writable<ThemeChoice>("system");
  private readonly systemDark;

  readonly choice: Readable<ThemeChoice> = { subscribe: this.choiceState.subscribe };
  readonly resolved: Readable<ResolvedTheme>;
  readonly toggleLabel: Readable<string>;

  constructor(
    private readonly api: ThemeApi,
    private readonly media: SystemMedia,
    private readonly root: HTMLElement,
  ) {
    this.systemDark = writable(media.matches);
    this.resolved = derived([this.choiceState, this.systemDark], ([choice, dark]) =>
      ThemeController.resolve(choice, dark),
    );
    this.toggleLabel = derived(this.resolved, (theme) => TOGGLE_LABEL[theme]);
    this.resolved.subscribe((theme) => ThemeController.apply(this.root, theme));
    this.media.addEventListener("change", (event) => this.systemDark.set(event.matches));
  }

  async load(): Promise<void> {
    try {
      this.choiceState.set(await this.api.getTheme());
    } catch (error) {
      console.error("Could not load the theme setting", error);
      this.choiceState.set("system");
    }
  }

  async choose(theme: ThemeChoice): Promise<void> {
    try {
      this.choiceState.set(await this.api.setTheme(theme));
    } catch (error) {
      console.error("Could not save the theme setting", error);
    }
  }

  async toggle(): Promise<void> {
    await this.choose(get(this.resolved) === "dark" ? "light" : "dark");
  }
}
