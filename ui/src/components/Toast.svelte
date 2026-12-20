<script lang="ts">
  import type { ToastStore } from "../stores/ToastStore";

  let { store }: { store: ToastStore } = $props();
  const current = $derived(store.current);
  const action = $derived($current?.action);

  function runAction() {
    action?.run();
    store.dismiss();
  }
</script>

{#if $current}
  <div role="status" class="toast">
    <span>{$current.text}</span>
    {#if action}
      <button type="button" class="act" onclick={runAction}>{action.label}</button>
    {/if}
  </div>
{/if}

<style>
  .toast {
    position: fixed;
    left: 50%;
    bottom: 28px;
    transform: translateX(-50%);
    z-index: 30;
    display: flex;
    align-items: center;
    gap: 14px;
    background: var(--text);
    color: var(--bg);
    padding: 12px 18px;
    border-radius: 10px;
    font-weight: 600;
    box-shadow: var(--shadowToast);
  }
  .act:hover {
    opacity: 0.75;
  }
  .act {
    color: var(--bg);
    font-weight: 700;
    text-decoration: underline;
    min-height: 0;
    padding: 0 4px;
  }
</style>
