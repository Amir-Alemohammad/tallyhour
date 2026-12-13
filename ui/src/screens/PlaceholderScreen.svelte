<script lang="ts">
  import { PLACEHOLDER_TEXT } from "../constants/nav";

  let { title }: { title: string } = $props();
</script>

<h1 class="h title">{title}</h1>
<p class="note">{PLACEHOLDER_TEXT}</p>

<style>
  .title {
    font-size: 24px;
  }
  .note {
    color: var(--muted);
  }
</style>
