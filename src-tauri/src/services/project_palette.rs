use tallyhour_store::database::Database;
use tallyhour_store::repos::projects::ProjectRepo;

use crate::constants::PROJECT_PALETTE;
use crate::errors::AppError;

/// Picks the color a new project gets.
pub struct ProjectPalette;

impl ProjectPalette {
    /// Every swatch, in the order they are handed out.
    pub fn all() -> Vec<String> {
        PROJECT_PALETTE
            .iter()
            .map(|color| color.to_string())
            .collect()
    }

    /// The palette color after those already handed out; archived projects count.
    pub fn next(db: &Database) -> Result<&'static str, AppError> {
        Ok(Self::next_n(db, 1)?[0])
    }

    /// The next `n` palette colors, in turn, for `n` projects created together.
    pub fn next_n(db: &Database, n: usize) -> Result<Vec<&'static str>, AppError> {
        let count = ProjectRepo::new(db).list(true)?.len();
        Ok((0..n)
            .map(|i| PROJECT_PALETTE[(count + i) % PROJECT_PALETTE.len()])
            .collect())
    }
}
