<script lang="ts">
  import IconButton from "./IconButton.svelte";

  let { title, onclose }: { title: string; onclose: () => void } = $props();
</script>

<div class="head">
  <h2 class="h">{title}</h2>
  <IconButton label="Close" icon="close" onclick={onclose} />
</div>

<style>
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    font-size: 20px;
  }
</style>
