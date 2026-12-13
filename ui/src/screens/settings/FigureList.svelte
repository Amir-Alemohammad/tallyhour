<script lang="ts">
  import type { FigureRow } from "../../types/generated/FigureRow";

  let { figures }: { figures: FigureRow[] } = $props();
</script>

<dl class="figures">
  {#each figures as figure (figure.label)}
    <dt>{figure.label}</dt>
    <dd class="mono">{figure.value}</dd>
  {/each}
</dl>

<style>
  .figures {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 6px 16px;
    margin: 0;
    font-size: 13px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    text-align: right;
  }
</style>
