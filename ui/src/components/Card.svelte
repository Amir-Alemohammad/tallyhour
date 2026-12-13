<script lang="ts">
  import type { Snippet } from "svelte";

  let { padding, children }: { padding?: string; children: Snippet } = $props();
</script>

<div class="card" style:padding>
  {@render children()}
</div>
