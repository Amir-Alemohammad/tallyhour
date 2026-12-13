<script lang="ts">
  let {
    value,
    tone = "accent",
    color,
  }: { value: number; tone?: "accent" | "ok" | "warn"; color?: string } = $props();

  const pct = $derived(Math.round(Math.min(1, Math.max(0, value)) * 100));
</script>

<div class="bar" role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}>
  <i style:width="{pct}%" style:background={color ?? `var(--${tone})`}></i>
</div>
