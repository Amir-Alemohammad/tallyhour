use crate::errors::AppError;
use crate::types::TrackingSnapshot;

/// Reads the running entry and the tracking settings.
pub trait SnapshotSource {
    fn snapshot(&self) -> Result<TrackingSnapshot, AppError>;
}
