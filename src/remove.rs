use anyhow::Context;
use colored::Colorize;

use crate::download::CACHE_DIR;

pub fn remove_year(year: u16) -> anyhow::Result<()> {
    let dir = CACHE_DIR
        .as_ref()
        .context("failed to find a cache directory")?
        .join("years")
        .join(year.to_string());
    if dir.exists() {
        std::fs::remove_dir_all(&dir).context("failed to remove year directory")?;
        eprintln!("{}: {}", "removed year".bright_green().bold(), year);
    } else {
        return Err(anyhow::anyhow!("year is not installed"));
    }
    Ok(())
}

pub fn remove_dep_cache() -> anyhow::Result<()> {
    let dir = CACHE_DIR
        .as_ref()
        .context("failed to find a cache directory")?
        .join("fasimov_dep_cache.json");
    if dir.exists() {
        std::fs::remove_file(&dir).context("failed to remove cache file")?;
    }
    eprintln!("{}", "removed cache file".bright_green().bold());
    Ok(())
}
