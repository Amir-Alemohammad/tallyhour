<script lang="ts" generics="T extends string | number">
  import type { IconName } from "../constants/icons";
  import Icon from "./Icon.svelte";

  type Option = { value: T; label: string; icon?: IconName };

  let {
    options,
    value,
    onchange,
    ariaLabel,
    appearance = "text",
  }: {
    options: Option[];
    /** `null` leaves every option unpressed. */
    value: T | null;
    onchange: (value: T) => void;
    ariaLabel: string;
    appearance?: "icon" | "text";
  } = $props();
</script>

<div class="seg" role="group" aria-label={ariaLabel}>
  {#each options as option (option.value)}
    {@const selected = option.value === value}
    <button
      type="button"
      class={appearance}
      class:selected
      aria-pressed={selected}
      aria-label={appearance === "icon" ? option.label : undefined}
      title={appearance === "icon" ? option.label : undefined}
      onclick={() => onchange(option.value)}
    >
      {#if appearance === "icon" && option.icon}
        <Icon name={option.icon} />
      {:else}
        {option.label}
      {/if}
    </button>
  {/each}
</div>

<style>
  button.icon {
    padding: 0;
    width: 34px;
    display: grid;
    place-items: center;
    color: var(--muted);
  }
  button.icon.selected {
    color: var(--accent);
  }
  button.text {
    color: var(--muted);
  }
  button.text.selected {
    background: var(--accent);
    color: var(--accentInk);
  }
</style>
