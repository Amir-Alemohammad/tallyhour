use tallyhour_lib::types::FigureRow;

/// Reads the figures of an import or restore preview.
pub struct FigureFixture;

impl FigureFixture {
    /// Every figure as `(label, value)`, in order.
    pub fn pairs(figures: &[FigureRow]) -> Vec<(&str, &str)> {
        figures
            .iter()
            .map(|f| (f.label.as_str(), f.value.as_str()))
            .collect()
    }

    /// The value of the figure called `label`.
    pub fn value<'a>(figures: &'a [FigureRow], label: &str) -> &'a str {
        &figures.iter().find(|f| f.label == label).unwrap().value
    }
}
