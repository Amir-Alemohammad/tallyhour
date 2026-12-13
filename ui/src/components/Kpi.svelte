<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    label,
    value,
    unit,
    tone,
    children,
  }: {
    label: string;
    value: string;
    unit?: string;
    tone?: "ok" | "warn" | "danger";
    children?: Snippet;
  } = $props();
</script>

<div class="lbl">{label}</div>
<div class="kpi" style:color={tone ? `var(--${tone})` : undefined}>
  <span>{value}</span>{#if unit}<span class="u">{unit}</span>{/if}
</div>
{#if children}{@render children()}{/if}
