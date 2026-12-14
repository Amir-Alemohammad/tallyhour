<script lang="ts">
  import { onMount, tick } from "svelte";
  import Card from "../../components/Card.svelte";
  import { ZONE_TEXT } from "../../constants/zone";
  import { PickerFilter } from "../../services/PickerFilter";
  import { ZonePickerItems } from "../../services/ZonePickerItems";
  import type { ZoneStore } from "../../stores/ZoneStore";

  let { zone }: { zone: ZoneStore } = $props();

  const view = $derived(zone.view);
  const options = $derived(zone.options);

  let query = $state("");

  const chosen = $derived($view?.choice ?? null);
  const rows = $derived(PickerFilter.visible(ZonePickerItems.from($options), query));

  let list: HTMLDivElement | undefined = $state();

  /** The selected row, or the first row, is the list's one Tab stop. */
  const stopValue = $derived(rows.some((row) => row.value === chosen) ? chosen : rows[0]?.value);

  async function showChosen() {
    await zone.loadOptions();
    await tick();
    // jsdom has no scrollIntoView.
    list?.querySelector<HTMLElement>("[aria-selected=true]")?.scrollIntoView?.({
      block: "nearest",
    });
  }

  function move(event: KeyboardEvent) {
    const step = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const items = [...(list?.querySelectorAll<HTMLElement>("[role=option]") ?? [])];
    const at = items.indexOf(document.activeElement as HTMLElement);
    items[Math.min(items.length - 1, Math.max(0, at + step))]?.focus();
  }

  onMount(() => void showChosen());
</script>

<Card padding="20px 22px">
  <div class="stack">
    <h2 class="h head">{ZONE_TEXT.title}</h2>
    <input
      class="search"
      aria-label={ZONE_TEXT.searchLabel}
      placeholder={ZONE_TEXT.searchPlaceholder}
      bind:value={query}
    />
    <div
      class="list"
      role="listbox"
      tabindex="-1"
      aria-label={ZONE_TEXT.title}
      bind:this={list}
      onkeydown={move}
    >
      {#each rows as row (row.value)}
        {@const selected = row.value === chosen}
        <button
          type="button"
          class="opt"
          class:selected
          role="option"
          aria-selected={selected}
          tabindex={row.value === stopValue ? 0 : -1}
          onclick={() => void zone.choose(row.value)}
        >
          <span class="ck">{selected ? "✓" : ""}</span>
          <span class="label">{row.label}</span>
        </button>
      {/each}
      {#if rows.length === 0}<div class="empty">{ZONE_TEXT.empty}</div>{/if}
    </div>
    <p class="warn">{ZONE_TEXT.warning}</p>
  </div>
</Card>

<style>
  .stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .head {
    font-size: 17px;
  }
  .search {
    width: 100%;
    min-height: 36px;
  }
  .list {
    max-height: 240px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .opt.selected {
    background: var(--soft);
  }
  .opt.selected .label {
    font-weight: 600;
  }
  .empty {
    padding: 10px;
    color: var(--muted);
    font-size: 13px;
  }
  .warn {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
  }
</style>
