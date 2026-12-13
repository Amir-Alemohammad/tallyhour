use crate::types::Rounding;

impl Rounding {
    /// Rounds minutes to the nearest step of this setting, half up.
    pub fn apply(&self, minutes: i64) -> i64 {
        match self.minutes().map(i64::from) {
            None => minutes,
            Some(step) => (minutes + step / 2).div_euclid(step) * step,
        }
    }

    /// The step in minutes; `None` when rounding is off.
    pub fn minutes(&self) -> Option<u32> {
        match self {
            Rounding::Off => None,
            Rounding::Min5 => Some(5),
            Rounding::Min15 => Some(15),
            Rounding::Min30 => Some(30),
        }
    }
}
