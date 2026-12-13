<script lang="ts">
  let { value, tone = "accent" }: { value: number; tone?: "accent" | "ok" } = $props();

  const pct = $derived(Math.round(Math.min(1, Math.max(0, value)) * 100));
</script>

<div class="bar" role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}>
  <i style:width="{pct}%" style:background="var(--{tone})"></i>
</div>
