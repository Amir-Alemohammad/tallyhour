<script lang="ts">
  import type { Snippet } from "svelte";
  import type { KpiPart } from "../types/reports";

  let {
    label,
    parts,
    tone,
    money = false,
    children,
  }: {
    label: string;
    parts: KpiPart[];
    tone?: "ok" | "warn" | "danger";
    money?: boolean;
    children?: Snippet;
  } = $props();
</script>

<div class="lbl">{label}</div>
<div class="kpi" class:money style:color={tone ? `var(--${tone})` : undefined}>
  {#each parts as part, index (index)}
    <span
      class:u={part.kind !== "value"}
      class:cur={part.kind === "currency"}
      class:pre={part.kind === "currency" && index === 0}
    >
      {part.text}
    </span>
  {/each}
</div>
{#if children}{@render children()}{/if}

<style>
  .cur {
    color: inherit;
    opacity: 0.75;
    margin: 0 0 0 6px;
  }
  .cur.pre {
    margin: 0 2px 0 0;
  }
</style>
