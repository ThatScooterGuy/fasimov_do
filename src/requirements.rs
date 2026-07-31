use anyhow::Context;

pub fn check_requirements() -> anyhow::Result<()> {
    which::which("cargo-zigbuild").context("required binary 'cargo-zigbuild' not found")?;
    which::which("zig").context("required binary 'zig' not found")?;
    which::which("cargo").context("required binary 'cargo' not found")?;

    Ok(())
}
