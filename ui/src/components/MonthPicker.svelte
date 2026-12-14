<script lang="ts">
  import { MONTH_SHORT } from "../constants/time";
  import { AppClock } from "../services/AppClock";
  import { MonthText } from "../services/MonthText";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";
  import Popover from "./Popover.svelte";

  let {
    value,
    onpick,
    ariaLabel,
  }: {
    value: string;
    onpick: (yearMonth: string) => void;
    ariaLabel: string;
  } = $props();

  let open = $state(false);
  let viewYear = $state(0);

  const selected = $derived(MonthText.parse(value));

  function toggle() {
    if (!open) viewYear = selected?.year ?? AppClock.current().today().getFullYear();
    open = !open;
  }

  function choose(month0: number) {
    open = false;
    onpick(MonthText.format({ year: viewYear, month0 }));
  }
</script>

<div class="pk">
  <button
    type="button"
    class="btn"
    class:open
    aria-haspopup="dialog"
    aria-expanded={open}
    aria-label={ariaLabel}
    onclick={toggle}
  >
    <span class="text">{MonthText.label(value)}</span>
    <span class="chev" class:up={open}><Icon name="chevron" size={14} /></span>
  </button>
  <Popover {open} onclose={() => (open = false)} ariaLabel="Choose a month" width="248px">
    <div class="head">
      <IconButton label="Previous year" icon="prev" size="sm" onclick={() => (viewYear -= 1)} />
      <span class="title">{viewYear}</span>
      <IconButton label="Next year" icon="next" size="sm" onclick={() => (viewYear += 1)} />
    </div>
    <div class="grid">
      {#each MONTH_SHORT as name, month0 (name)}
        {@const isSelected = selected?.year === viewYear && selected.month0 === month0}
        <button
          type="button"
          class="mcell"
          class:sel={isSelected}
          aria-pressed={isSelected}
          onclick={() => choose(month0)}
        >
          {name}
        </button>
      {/each}
    </div>
  </Popover>
</div>

<style>
  .btn {
    justify-content: flex-start;
  }
  .btn.open {
    border-color: var(--accent);
  }
  .text {
    font-weight: 600;
    flex: 1;
    text-align: left;
    white-space: nowrap;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }
  .title {
    font-weight: 600;
    font-size: 14px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 4px;
  }
  .mcell {
    height: 38px;
    text-align: center;
    border-radius: 7px;
    font-size: 13px;
    font-weight: 500;
    background: transparent;
    color: var(--text);
  }
  .mcell:hover {
    outline: 1px solid var(--line);
  }
  .mcell.sel {
    background: var(--accent);
    color: var(--accentInk);
    font-weight: 700;
  }
</style>
