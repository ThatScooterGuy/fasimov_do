use crate::download::Lock;

pub fn install_year(lock: &Lock, year: u16) -> anyhow::Result<()> {
    crate::download::fetch_dependencies(lock, year)?;
    Ok(())
}
