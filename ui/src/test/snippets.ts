import { createRawSnippet } from "svelte";

export function text(content: string) {
  return createRawSnippet(() => ({ render: () => `<span>${content}</span>` }));
}
