#![cfg(target_os = "linux")]

use zbus::message::Message;

/// Synthetic D-Bus errors for the idle classification tests; no bus is opened.
pub struct ZbusFixture;

impl ZbusFixture {
    pub fn method_error(name: &str) -> zbus::Error {
        let message = Message::method_call("/", "Ping")
            .unwrap()
            .build(&())
            .unwrap();
        zbus::Error::MethodError(name.try_into().unwrap(), None, message)
    }
}
