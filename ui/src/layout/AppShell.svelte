<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Readable } from "svelte/store";
  import { NAV_ITEMS } from "../constants/nav";
  import PlaceholderScreen from "../screens/PlaceholderScreen.svelte";
  import type { NavStore } from "../stores/NavStore";
  import type { ThemeStore } from "../stores/ThemeStore";
  import type { Ticker } from "../stores/Ticker";
  import Sidebar from "./Sidebar.svelte";

  let {
    nav,
    theme,
    ticker,
    runningStartMs,
    tracker,
    reports,
    projects,
    settings,
  }: {
    nav: NavStore;
    theme: ThemeStore;
    ticker: Ticker;
    runningStartMs: Readable<number | null>;
    tracker: Snippet;
    reports: Snippet;
    projects: Snippet;
    settings: Snippet;
  } = $props();

  const screen = $derived(nav.screen);
  const now = $derived(ticker.now);
  const toggleLabel = $derived(theme.toggleLabel);
  const label = $derived(NAV_ITEMS.find((item) => item.screen === $screen)?.label ?? "");
</script>

<div class="app">
  <Sidebar
    screen={$screen}
    onnavigate={(next) => nav.screen.set(next)}
    runningStartMs={$runningStartMs}
    now={$now}
    themeLabel={$toggleLabel}
    ontoggletheme={() => theme.toggle()}
  />
  <main>
    {#if $screen === "tracker"}
      {@render tracker()}
    {:else if $screen === "reports"}
      {@render reports()}
    {:else if $screen === "projects"}
      {@render projects()}
    {:else if $screen === "settings"}
      {@render settings()}
    {:else}
      <PlaceholderScreen title={label} />
    {/if}
  </main>
</div>

<style>
  .app {
    position: relative;
    min-height: 100vh;
    display: flex;
    flex-wrap: wrap;
    background: var(--bg);
    color: var(--text);
  }
  main {
    flex: 999 1 560px;
    min-width: 0;
    box-sizing: border-box;
    padding: 28px 32px 64px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
</style>
