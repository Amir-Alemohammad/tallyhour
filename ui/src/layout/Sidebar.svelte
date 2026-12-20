<script lang="ts">
  import Icon from "../components/Icon.svelte";
  import { NAV_ITEMS } from "../constants/nav";
  import { DurationText } from "../services/DurationText";
  import type { Screen } from "../types/nav";

  let {
    screen,
    onnavigate,
    runningStartMs,
    now,
    themeLabel,
    ontoggletheme,
  }: {
    screen: Screen;
    onnavigate: (screen: Screen) => void;
    runningStartMs: number | null;
    now: number;
    themeLabel: string;
    ontoggletheme: () => void;
  } = $props();
</script>

<nav aria-label="Main">
  <div class="brand">
    <svg width="28" height="28" viewBox="0 0 28 28" aria-hidden="true">
      <rect x="1" y="1" width="26" height="26" rx="8" fill="var(--accent)"></rect>
      <!-- The app icon's clock, drawn small; ink on the accent tile like the icon. -->
      <circle cx="14" cy="14" r="7.4" fill="none" stroke="var(--brandInk)" stroke-width="1.8"
      ></circle>
      <path
        d="M14 9.4V14l-3 2"
        fill="none"
        stroke="var(--brandInk)"
        stroke-width="1.8"
        stroke-linecap="round"
        stroke-linejoin="round"
      ></path>
    </svg>
    <span class="h wordmark">Tallyhour</span>
  </div>
  {#each NAV_ITEMS as item (item.screen)}
    {@const active = item.screen === screen}
    <button
      type="button"
      class="item"
      class:active
      aria-current={active ? "page" : undefined}
      onclick={() => onnavigate(item.screen)}
    >
      <Icon name={item.icon} size={18} />
      <span class="label">
        {item.label}
      </span>{#if item.screen === "tracker" && runningStartMs !== null}
        <span class="mono pill" aria-hidden="true">{DurationText.hms(now - runningStartMs)}</span>
      {/if}
    </button>
  {/each}
  <div class="foot">
    <button type="button" class="btn" onclick={ontoggletheme}>
      <Icon name="moon" />{themeLabel}
    </button>
  </div>
</nav>

<style>
  nav {
    flex: 1 1 248px;
    max-width: 100%;
    box-sizing: border-box;
    padding: 20px 14px;
    position: sticky;
    top: 0;
    align-self: flex-start;
    height: 100vh;
    min-height: 560px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 4px;
    background: var(--panel);
    border-right: 1px solid var(--line);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 10px 20px;
  }
  .wordmark {
    font-size: 19px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 8px;
    min-height: 44px;
    white-space: nowrap;
    font-weight: 600;
    color: var(--muted);
  }
  .item:not(.active):hover {
    background: var(--raise);
    color: var(--text);
  }
  .item {
    transition:
      background-color 0.12s,
      color 0.12s;
  }
  .item.active {
    background: var(--soft);
    color: var(--text);
  }
  .label {
    flex: 1;
    min-width: 0;
    text-align: left;
  }
  .pill {
    flex: none;
    font-size: 11px;
    line-height: 18px;
    padding: 1px 7px;
    border-radius: 6px;
    background: var(--soft);
    color: var(--accent);
  }
  .foot {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-top: auto;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  .foot .btn {
    justify-content: center;
  }
</style>
