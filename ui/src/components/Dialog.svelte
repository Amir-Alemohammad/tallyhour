<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import IconButton from "./IconButton.svelte";

  let {
    open,
    title,
    onclose,
    maxWidth = "540px",
    children,
  }: {
    open: boolean;
    title: string;
    onclose: () => void;
    maxWidth?: string;
    children: Snippet;
  } = $props();

  let card = $state<HTMLElement>();

  $effect(() => {
    if (!open) return;
    const cardNow = untrack(() => card);
    const first = cardNow?.querySelector<HTMLElement>("input");
    (first ?? cardNow)?.focus();
  });

  // Nested popovers stop Escape on their own card, so only an unhandled Escape reaches here.
  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") onclose();
  }
</script>

{#if open}
  <div class="overlay">
    <div
      bind:this={card}
      class="card dialog"
      role="dialog"
      aria-modal="true"
      aria-label={title}
      tabindex="-1"
      style:max-width={maxWidth}
      {onkeydown}
    >
      <div class="head">
        <h2 class="h">{title}</h2>
        <IconButton label="Close" icon="close" onclick={onclose} />
      </div>
      {@render children()}
    </div>
  </div>
{/if}

<style>
  .dialog {
    width: 100%;
    padding: 22px 24px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    box-shadow: var(--shadowDialog);
  }
  .dialog:focus {
    outline: none;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    font-size: 20px;
  }
</style>
