<script lang="ts">
  import { readable } from "svelte/store";
  import { vi } from "vitest";
  import { NavStore } from "../../stores/NavStore";
  import { ThemeStore } from "../../stores/ThemeStore";
  import { Ticker } from "../../stores/Ticker";
  import { FakeMedia } from "../../stores/__tests__/support/FakeMedia";
  import { text } from "../../test/snippets";
  import AppShell from "../AppShell.svelte";

  const api = {
    getTheme: vi.fn().mockResolvedValue("system"),
    setTheme: vi.fn().mockImplementation(async (t) => t),
  };
  const nav = new NavStore();
  const theme = new ThemeStore(api, new FakeMedia(true), document.createElement("html"));
  const ticker = new Ticker();
  const tracker = text("Tracker body");
  const calendar = text("Calendar body");
  const reports = text("Reports body");
  const projects = text("Projects body");
  const settings = text("Settings body");
</script>

<AppShell
  {nav}
  {theme}
  {ticker}
  runningStartMs={readable(null)}
  {tracker}
  {calendar}
  {reports}
  {projects}
  {settings}
/>
