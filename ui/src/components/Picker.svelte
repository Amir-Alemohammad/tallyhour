<script lang="ts" generics="V">
  import type { IconName } from "../constants/icons";
  import { PickerFilter } from "../services/PickerFilter";
  import type { PickerItem } from "../types/picker";
  import Icon from "./Icon.svelte";
  import Popover from "./Popover.svelte";

  let {
    items,
    value,
    onpick,
    ariaLabel,
    icon,
    prefix = "",
    neutral,
    searchable = items.length > 6,
    fullWidth = false,
  }: {
    items: PickerItem<V>[];
    value: V;
    onpick: (value: V) => void;
    ariaLabel: string;
    icon?: IconName;
    prefix?: string;
    neutral?: V;
    searchable?: boolean;
    fullWidth?: boolean;
  } = $props();

  let open = $state(false);
  let query = $state("");

  const current = $derived(items.find((item) => item.value === value) ?? items[0]);
  const active = $derived(neutral !== undefined && value !== neutral);
  const rows = $derived(PickerFilter.visible(items, query));

  function toggle() {
    query = "";
    open = !open;
  }

  function close() {
    open = false;
    query = "";
  }

  function pick(picked: V) {
    close();
    onpick(picked);
  }
</script>

<div class="pk" class:full={fullWidth}>
  <button
    type="button"
    class="btn"
    class:active
    class:full={fullWidth}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-label="{ariaLabel}: {prefix ? `${prefix} ` : ''}{current?.short ?? current?.label ?? ''}"
    onclick={toggle}
  >
    {#if icon}<span class="ico"><Icon name={icon} size={16} /></span>{/if}
    {#if current?.color}<span class="dot" style:background={current.color}></span>{/if}
    {#if prefix}<span class="pre">{prefix}</span>{/if}
    <span class="cur" class:muted={current?.muted}>{current?.short ?? current?.label}</span>
    <span class="chev" class:up={open}><Icon name="chevron" size={14} /></span>
  </button>
  <Popover {open} onclose={close} {ariaLabel} role="listbox" width={fullWidth ? "100%" : undefined}>
    {#if searchable}
      <input
        class="search"
        aria-label="Search {ariaLabel}"
        placeholder="Search…"
        data-autofocus
        bind:value={query}
      />
    {/if}
    <div class="list">
      {#each rows as row (row.value)}
        {#if row.showSeparator}<div class="sep" role="separator"></div>{/if}
        {@const selected = row.value === value}
        <button
          type="button"
          class="opt"
          class:selected
          role="option"
          aria-selected={selected}
          onclick={() => pick(row.value)}
        >
          <span class="ck">{selected ? "✓" : ""}</span>
          {#if row.color}<span class="dot" style:background={row.color}></span>{/if}
          <span class="label" class:muted={row.muted}>{row.label}</span>
          <span class="meta">{row.meta ?? ""}</span>
        </button>
      {/each}
      {#if rows.length === 0}<div class="empty">No matches</div>{/if}
    </div>
  </Popover>
</div>

<style>
  .pk.full,
  .btn.full {
    width: 100%;
  }
  .btn.full {
    justify-content: flex-start;
  }
  .btn.full .cur {
    flex: 1;
    text-align: left;
  }
  .btn.active {
    border-color: var(--accent);
    background: var(--soft);
  }
  .ico {
    display: inline-flex;
    color: var(--muted);
  }
  .cur {
    font-weight: 600;
  }
  .muted {
    color: var(--muted);
  }
  .opt.selected {
    background: var(--soft);
  }
  .opt.selected .label {
    font-weight: 600;
  }
  .search {
    width: 100%;
    margin-bottom: 6px;
    min-height: 36px;
  }
  .empty {
    padding: 10px;
    color: var(--muted);
    font-size: 13px;
  }
</style>
