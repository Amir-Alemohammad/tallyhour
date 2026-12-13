export type ToastAction = { label: string; run: () => void };

export type ToastMessage = { id: number; text: string; action?: ToastAction };
