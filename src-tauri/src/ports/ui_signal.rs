use crate::types::IdlePromptView;

/// Tells the window what happened behind its back.
pub trait UiSignal {
    /// Asks the user about an away period.
    fn idle_prompt(&self, prompt: &IdlePromptView);
    /// The running timer changed (or an open idle prompt no longer applies): reload.
    fn timer_changed(&self);
}
