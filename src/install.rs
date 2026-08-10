use crate::download::Lock;

pub fn install_year(lock: &Lock, year: u16) -> anyhow::Result<()> {
    let year_info = crate::download::fetch_dependencies(lock, year)?;
    crate::compile::compile(year, year_info.transcribe)?;
    Ok(())
}
