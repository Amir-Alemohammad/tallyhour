<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    padding,
    overflowX,
    children,
  }: { padding?: string; overflowX?: "auto"; children: Snippet } = $props();
</script>

<div class="card" style:padding style:overflow-x={overflowX}>
  {@render children()}
</div>
