/// Lets the first failure of an outage be logged, and the first after a recovery again.
#[derive(Debug, Default)]
pub struct OutageLog {
    reported: bool,
}

impl OutageLog {
    /// True once per outage: the caller logs when it is.
    pub fn take_first_failure(&mut self) -> bool {
        !std::mem::replace(&mut self.reported, true)
    }

    /// A read worked: the next failure is a new outage.
    pub fn recovered(&mut self) {
        self.reported = false;
    }
}
