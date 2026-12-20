/// The room of one bar: the centre and width of its slot and the base line it stands on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartSlot {
    pub center: f32,
    pub width: f32,
    pub base: f32,
}
