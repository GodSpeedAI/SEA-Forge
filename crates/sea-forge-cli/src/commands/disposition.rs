//! `sea-forge disposition card | digest`: read improvement settlements back as one page per operation
//! and one file per ISO week (design section 7). Read-only on the ledger.

use sea_forge_authority::improvement;
use sea_forge_core::errors::ForgeError;
use std::path::{Path, PathBuf};

fn input(message: impl std::fmt::Display) -> ForgeError {
    ForgeError::Input(message.to_string())
}

/// Print the card of `operation`.
pub fn card(root: &Path, operation: &str) -> Result<(), ForgeError> {
    let card = improvement::read_card(root, operation).map_err(input)?;
    print!("{}", improvement::render_card(&card));
    Ok(())
}

/// Write `<out_dir>/<week>.md` with every card of the ISO week; returns its path.
pub fn digest(root: &Path, week: &str, out_dir: &Path) -> Result<PathBuf, ForgeError> {
    let cards = improvement::week_cards(root, week).map_err(input)?;
    let autos = improvement::week_auto_decisions(root, week).map_err(input)?;
    std::fs::create_dir_all(out_dir).map_err(|e| input(format!("{}: {e}", out_dir.display())))?;
    let path = out_dir.join(format!("{week}.md"));
    std::fs::write(&path, improvement::render_week(week, &cards, &autos))
        .map_err(|e| input(format!("{}: {e}", path.display())))?;
    Ok(path)
}
