use std::io::{self, ErrorKind};
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::Duration;

use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, Proxy};

use super::outage_log::OutageLog;
use super::platform_types::Connecting;
use crate::constants::{
    MUTTER_CALL_TIMEOUT_MS, MUTTER_CONNECT_THREAD, MUTTER_IDLE_BUS, MUTTER_IDLE_FAILED,
    MUTTER_IDLE_INTERFACE, MUTTER_IDLE_METHOD, MUTTER_IDLE_PATH, MUTTER_MISSING_ERRORS,
};
use crate::ports::IdleSource;
use crate::types::IdleReading;

/// Idle time from GNOME's Mutter, over the session bus (X11 and Wayland alike).
///
/// No session bus or no IdleMonitor service is `NoSource` (not GNOME). Any other error is a
/// passing `Failed`. An error reply from the bus keeps the connection, as it works (so a desktop
/// without the service does not redo the handshake every tick); any other error drops it, and
/// it is opened again on the next tick. Opening the
/// connection is not bounded by zbus's method timeout, so it runs on one short-lived worker
/// thread that is waited for at most `MUTTER_CALL_TIMEOUT_MS`; a worker still pending on a
/// later tick is polled, never replaced, so at most one exists. The first
/// problem of an outage is logged; later ones stay quiet until a read succeeds again.
/// Calls time out (`MUTTER_CALL_TIMEOUT_MS`), which counts as `Failed`.
#[derive(Default)]
pub struct MutterIdle {
    connection: Option<Connection>,
    pending: Option<Connecting>,
    outage: OutageLog,
}

impl IdleSource for MutterIdle {
    fn idle_ms(&mut self) -> IdleReading {
        let connection = match self.connection() {
            Ok(connection) => connection,
            Err(error) => {
                let reading = Self::classify(&error);
                return self.give_up(&error, reading);
            }
        };
        match Self::read(&connection) {
            Ok(idle_ms) => {
                self.outage.recovered();
                IdleReading::Ms(idle_ms)
            }
            Err(error) => {
                let reading = Self::classify(&error);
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
        let connection = match self.pending.take() {
            Some(pending) => self.poll(pending)?,
            None => self.open()?,
        };
        self.connection = Some(connection.clone());
        Ok(connection)
    }

    /// Starts the one worker and waits for it a short while.
    fn open(&mut self) -> zbus::Result<Connection> {
        let (sender, receiver) = mpsc::channel();
        thread::Builder::new()
            .name(MUTTER_CONNECT_THREAD.to_string())
            .spawn(move || {
                let _ = sender.send(Self::connect());
            })
            .map_err(|error| zbus::Error::InputOutput(error.into()))?;
        match receiver.recv_timeout(Duration::from_millis(MUTTER_CALL_TIMEOUT_MS)) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => {
                self.pending = Some(receiver);
                Err(Self::timed_out())
            }
            Err(RecvTimeoutError::Disconnected) => Err(Self::worker_lost()),
        }
    }

    /// Checks a worker left over from an earlier tick, without waiting.
    fn poll(&mut self, pending: Connecting) -> zbus::Result<Connection> {
        match pending.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => {
                self.pending = Some(pending);
                Err(Self::timed_out())
            }
            Err(TryRecvError::Disconnected) => Err(Self::worker_lost()),
        }
    }

    fn connect() -> zbus::Result<Connection> {
        Builder::session()?
            .method_timeout(Duration::from_millis(MUTTER_CALL_TIMEOUT_MS))
            .build()
    }

    fn timed_out() -> zbus::Error {
        zbus::Error::InputOutput(io::Error::from(ErrorKind::TimedOut).into())
    }

    fn worker_lost() -> zbus::Error {
        zbus::Error::Failure("the connection worker ended without an answer".to_string())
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

    /// `NoSource` when this desktop has no idle monitor to ask: no usable session bus address,
    /// no bus behind it, or no IdleMonitor service on it. Everything else (timeouts, other I/O,
    /// authentication and handshake errors, other D-Bus errors) is a passing `Failed`.
    fn classify(error: &zbus::Error) -> IdleReading {
        let absent = match error {
            zbus::Error::Address(_) => true,
            zbus::Error::Connection(source, _) => Self::bus_is_absent(source.kind()),
            zbus::Error::MethodError(name, _, _) => MUTTER_MISSING_ERRORS.contains(&name.as_str()),
            _ => false,
        };
        if absent {
            IdleReading::NoSource
        } else {
            IdleReading::Failed
        }
    }

    /// An error reply came over the bus, so the connection itself is fine.
    fn keeps_connection(error: &zbus::Error) -> bool {
        matches!(error, zbus::Error::MethodError(..))
    }

    fn bus_is_absent(kind: ErrorKind) -> bool {
        matches!(kind, ErrorKind::NotFound | ErrorKind::ConnectionRefused)
    }

    /// Drops a broken connection, logs the first problem, and answers `reading`.
    fn give_up(&mut self, error: &zbus::Error, reading: IdleReading) -> IdleReading {
        if !Self::keeps_connection(error) {
            self.connection = None;
        }
        if self.outage.take_first_failure() {
            eprintln!("{MUTTER_IDLE_FAILED}{error}");
        }
        reading
    }
}

#[cfg(test)]
mod tests {
    use zbus::message::Message;

    use super::*;

    /// Synthetic D-Bus errors; no bus is opened.
    struct Errors;

    impl Errors {
        fn method(name: &str) -> zbus::Error {
            let message = Message::method_call("/", "Ping")
                .unwrap()
                .build(&())
                .unwrap();
            zbus::Error::MethodError(name.try_into().unwrap(), None, message)
        }

        fn connection(kind: ErrorKind) -> zbus::Error {
            let address = "unix:path=/run/user/1000/bus".parse().unwrap();
            zbus::Error::Connection(io::Error::from(kind).into(), address)
        }
    }

    #[test]
    fn a_missing_service_is_no_source() {
        for name in MUTTER_MISSING_ERRORS {
            assert_eq!(
                MutterIdle::classify(&Errors::method(name)),
                IdleReading::NoSource
            );
        }
    }

    #[test]
    fn no_session_bus_is_no_source() {
        assert_eq!(
            MutterIdle::classify(&zbus::Error::Address("bad".into())),
            IdleReading::NoSource
        );
        for kind in [ErrorKind::NotFound, ErrorKind::ConnectionRefused] {
            assert_eq!(
                MutterIdle::classify(&Errors::connection(kind)),
                IdleReading::NoSource
            );
        }
    }

    #[test]
    fn a_d_bus_error_reply_keeps_the_connection() {
        // The bus answered, so the connection works: a non-GNOME desktop asks again on it.
        for name in [
            MUTTER_MISSING_ERRORS[0],
            "org.freedesktop.DBus.Error.NoReply",
        ] {
            assert!(MutterIdle::keeps_connection(&Errors::method(name)));
        }
        let broken = [
            Errors::connection(ErrorKind::ConnectionRefused),
            MutterIdle::timed_out(),
            zbus::Error::Handshake("auth rejected".into()),
            MutterIdle::worker_lost(),
        ];
        for error in broken {
            assert!(!MutterIdle::keeps_connection(&error));
        }
    }

    #[test]
    fn passing_trouble_is_a_failure() {
        let failures = [
            Errors::method("org.freedesktop.DBus.Error.NoReply"),
            Errors::connection(ErrorKind::PermissionDenied),
            MutterIdle::timed_out(),
            zbus::Error::Handshake("auth rejected".into()),
            MutterIdle::worker_lost(),
        ];
        for error in failures {
            assert_eq!(MutterIdle::classify(&error), IdleReading::Failed);
        }
    }
}
