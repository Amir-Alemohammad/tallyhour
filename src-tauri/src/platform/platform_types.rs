//! Types used only by the OS adapters.

use std::sync::mpsc::Receiver;

/// The answer, still to come, of the worker opening the session bus connection.
pub type Connecting = Receiver<zbus::Result<zbus::blocking::Connection>>;
