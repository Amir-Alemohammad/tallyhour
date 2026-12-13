use std::time::Duration;

use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, Proxy};

use super::outage_log::OutageLog;
use crate::constants::{
    MUTTER_CALL_TIMEOUT_MS, MUTTER_IDLE_BUS, MUTTER_IDLE_FAILED, MUTTER_IDLE_INTERFACE,
    MUTTER_IDLE_METHOD, MUTTER_IDLE_PATH, MUTTER_MISSING_ERRORS,
};
use crate::ports::IdleSource;
use crate::types::IdleReading;

/// Idle time from GNOME's Mutter, over the session bus (X11 and Wayland alike).
///
/// No session bus or no IdleMonitor service is `NoSource` (not GNOME). Any other error is a
/// passing `Failed`: the connection is dropped and opened again on the next tick. The first
/// problem of an outage is logged; later ones stay quiet until a read succeeds again.
/// Calls time out (`MUTTER_CALL_TIMEOUT_MS`), which counts as `Failed`.
#[derive(Default)]
pub struct MutterIdle {
    connection: Option<Connection>,
    outage: OutageLog,
}

impl IdleSource for MutterIdle {
    fn idle_ms(&mut self) -> IdleReading {
        let connection = match self.connection() {
            Ok(connection) => connection,
            Err(error) => return self.give_up(&error, IdleReading::NoSource),
        };
        match Self::read(&connection) {
            Ok(idle_ms) => {
                self.outage.recovered();
                IdleReading::Ms(idle_ms)
            }
            Err(error) => {
                let reading = Self::reading_for(&error);
                self.give_up(&error, reading)
            }
        }
    }
}

impl MutterIdle {
    /// The open connection, opening it on first use.
    fn connection(&mut self) -> zbus::Result<Connection> {
        if let Some(connection) = &self.connection {
            return Ok(connection.clone());
        }
        let connection = Builder::session()?
            .method_timeout(Duration::from_millis(MUTTER_CALL_TIMEOUT_MS))
            .build()?;
        self.connection = Some(connection.clone());
        Ok(connection)
    }

    fn read(connection: &Connection) -> zbus::Result<u64> {
        Proxy::new(
            connection,
            MUTTER_IDLE_BUS,
            MUTTER_IDLE_PATH,
            MUTTER_IDLE_INTERFACE,
        )?
        .call(MUTTER_IDLE_METHOD, &())
    }

    /// `NoSource` when the service is not there at all, else a passing failure.
    pub fn reading_for(error: &zbus::Error) -> IdleReading {
        match error {
            zbus::Error::MethodError(name, _, _)
                if MUTTER_MISSING_ERRORS.contains(&name.as_str()) =>
            {
                IdleReading::NoSource
            }
            _ => IdleReading::Failed,
        }
    }

    /// Drops the connection, logs the first problem, and answers `reading`.
    fn give_up(&mut self, error: &zbus::Error, reading: IdleReading) -> IdleReading {
        self.connection = None;
        if self.outage.first_failure() {
            eprintln!("{MUTTER_IDLE_FAILED}{error}");
        }
        reading
    }
}
