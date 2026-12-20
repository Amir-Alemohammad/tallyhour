<script lang="ts">
  import type { CalendarBlockView } from "../../types/generated/CalendarBlockView";

  let {
    block,
    style,
    onopen,
  }: { block: CalendarBlockView; style: string; onopen: (block: CalendarBlockView) => void } =
    $props();

  const color = $derived(block.entry.project_color);
</script>

<button
  type="button"
  class="block"
  class:cut-top={block.cut_top}
  class:cut-bottom={block.cut_bottom}
  style="{style}; background: {color}33; border-left-color: {color}"
  title="{block.label} · {block.sub}"
  onclick={() => onopen(block)}
>
  <span class="label">{block.label}</span>
  <span class="sub mono">{block.sub}</span>
</button>

<style>
  .block {
    position: absolute;
    box-sizing: border-box;
    border-radius: 6px;
    padding: 4px 6px;
    overflow: hidden;
    border-left: 3px solid;
    font-size: 11px;
    line-height: 1.3;
    display: block;
    text-align: left;
  }
  .block:hover {
    filter: brightness(1.2);
    box-shadow: 0 0 0 1px var(--accent);
    z-index: 1;
  }
  .block {
    transition: filter 0.12s;
  }
  .cut-top {
    border-top: 1px dashed var(--muted);
    padding-top: 3px;
  }
  .cut-bottom {
    border-bottom: 1px dashed var(--muted);
    padding-bottom: 3px;
  }
  .label {
    display: block;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sub {
    display: block;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
