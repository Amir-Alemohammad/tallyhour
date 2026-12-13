use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime};

use crate::app::WindowPolicy;
use crate::constants::{EVENT_EMIT_FAILED, EVENT_IDLE_PROMPT, EVENT_TIMER_CHANGED};
use crate::ports::UiSignal;
use crate::types::IdlePromptView;

/// Tells the window through Tauri events.
pub struct TauriUiSignal<R: Runtime> {
    handle: AppHandle<R>,
}

impl<R: Runtime> TauriUiSignal<R> {
    pub fn new(handle: AppHandle<R>) -> TauriUiSignal<R> {
        TauriUiSignal { handle }
    }

    fn emit<S: Serialize + Clone>(&self, event: &str, payload: S) {
        if let Err(error) = self.handle.emit(event, payload) {
            eprintln!("{EVENT_EMIT_FAILED}{error}");
        }
    }
}

impl<R: Runtime> UiSignal for TauriUiSignal<R> {
    /// Brings the window forward first: the question needs an answer even when it was hidden.
    fn idle_prompt(&self, prompt: &IdlePromptView) {
        WindowPolicy::show_main(&self.handle);
        self.emit(EVENT_IDLE_PROMPT, prompt);
    }

    fn timer_changed(&self) {
        self.emit(EVENT_TIMER_CHANGED, ());
    }
}
