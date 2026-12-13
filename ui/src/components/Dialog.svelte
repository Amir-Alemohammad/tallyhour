<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import DialogHead from "./DialogHead.svelte";

  let {
    open,
    title,
    onclose,
    maxWidth = "540px",
    flush = false,
    closeDisabled = false,
    children,
  }: {
    open: boolean;
    title: string;
    onclose: () => void;
    maxWidth?: string;
    /** No padding, gap or built-in head: the content brings its own `DialogHead`. */
    flush?: boolean;
    /** Escape and the head's close button do nothing, for example while a request runs. */
    closeDisabled?: boolean;
    children: Snippet;
  } = $props();

  let card = $state<HTMLElement>();

  $effect(() => {
    if (!open) return;
    const cardNow = untrack(() => card);
    const first = cardNow?.querySelector<HTMLElement>("input");
    (first ?? cardNow)?.focus();
  });

  // A button that turned disabled drops focus in a browser, which would leave Escape without a
  // target: when closing is allowed again, the card takes focus back.
  let wasDisabled = false;
  $effect(() => {
    const disabled = closeDisabled;
    if (wasDisabled && !disabled) untrack(() => card)?.focus();
    wasDisabled = disabled;
  });

  // Nested popovers stop Escape on their own card, so only an unhandled Escape reaches here.
  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && !closeDisabled) onclose();
  }
</script>

{#if open}
  <div class="overlay">
    <div
      bind:this={card}
      class="card dialog"
      class:flush
      role="dialog"
      aria-modal="true"
      aria-label={title}
      tabindex="-1"
      style:max-width={maxWidth}
      {onkeydown}
    >
      {#if !flush}
        <DialogHead {title} {onclose} {closeDisabled} />
      {/if}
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
  .dialog.flush {
    padding: 0;
    gap: 0;
    overflow: hidden;
  }
</style>
