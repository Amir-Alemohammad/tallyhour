<script lang="ts">
  import type { Snippet } from "svelte";

  type Variant = "default" | "primary" | "stop";

  let {
    variant = "default",
    type = "button",
    disabled = false,
    pressed,
    ariaLabel,
    title,
    onclick,
    children,
    class: className = "",
  }: {
    variant?: Variant;
    type?: "button" | "submit";
    disabled?: boolean;
    pressed?: boolean;
    ariaLabel?: string;
    title?: string;
    onclick?: (event: MouseEvent) => void;
    children: Snippet;
    class?: string;
  } = $props();
</script>

<button
  {type}
  {disabled}
  {title}
  {onclick}
  aria-label={ariaLabel}
  aria-pressed={pressed}
  class="{variant === 'default' ? 'btn' : 'btnp'} {className}"
  class:stop={variant === "stop"}
>
  {@render children()}
</button>

<style>
  .stop {
    background: var(--stop);
    color: var(--stopInk);
  }
  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
