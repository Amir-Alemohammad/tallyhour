use crate::ports::IdleSource;

/// Picks the idle source of the platform the app runs on.
pub struct SystemIdle;

impl SystemIdle {
    #[cfg(target_os = "linux")]
    pub fn source() -> Box<dyn IdleSource + Send> {
        Box::new(super::mutter_idle::MutterIdle::default())
    }

    #[cfg(target_os = "macos")]
    pub fn source() -> Box<dyn IdleSource + Send> {
        Box::new(super::mac_idle::MacIdle)
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    pub fn source() -> Box<dyn IdleSource + Send> {
        Box::new(super::no_idle::NoIdle)
    }
}
