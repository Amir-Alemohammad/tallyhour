<script lang="ts">
  import { untrack, type Snippet } from "svelte";

  let {
    open,
    onclose,
    ariaLabel,
    role = "dialog",
    width,
    align = "start",
    children,
  }: {
    open: boolean;
    onclose: () => void;
    ariaLabel: string;
    role?: "dialog" | "listbox";
    width?: string;
    align?: "start" | "end";
    children: Snippet;
  } = $props();

  let card = $state<HTMLElement>();

  $effect(() => {
    if (!open) return;
    const opener = document.activeElement as HTMLElement | null;
    const cardNow = untrack(() => card);
    const target = cardNow?.querySelector<HTMLElement>("[data-autofocus]") ?? cardNow;
    target?.focus();
    return () => opener?.focus();
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.stopPropagation();
    onclose();
  }
</script>

{#if open}
  <!-- Pointer-only dismiss target; Escape is handled on the card. -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="scrim" onclick={onclose}></div>
  <div
    bind:this={card}
    class="card pop"
    {role}
    aria-label={ariaLabel}
    tabindex="-1"
    style:width
    style:max-width={width ? "none" : undefined}
    style:right={align === "end" ? "0" : undefined}
    style:left={align === "end" ? "auto" : undefined}
    {onkeydown}
  >
    {@render children()}
  </div>
{/if}

<style>
  .pop:focus {
    outline: none;
  }
</style>
