use anyhow::Context;
use colored::Colorize;
use indicatif::MultiProgress;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use crate::{
    download::{CACHE_DIR, CompileInstruction, Transcribe, into_cache_error},
    ui,
};

pub fn compile(year: u16, to_transcribe: Arc<Vec<Transcribe>>) -> anyhow::Result<()> {
    let mp = MultiProgress::new();
    let year_folder = PathBuf::from_iter([
        into_cache_error(CACHE_DIR.as_ref())?,
        Path::new("years"),
        Path::new(&year.to_string()),
    ]);
    let temp_folder = year_folder.join("temp");
    let out_folder = year_folder.join("transcribe");
    let binding_folder = year_folder.join("bindings");

    eprintln!("\n──── {}", "transpiling to rust".bright_yellow().bold());
    to_transcribe
        .par_iter()
        .try_for_each(|t| -> anyhow::Result<()> {
            let out_folder = out_folder.join(&t.name);
            let source_folder =
                PathBuf::from_iter(&[&*out_folder, Path::new(&t.fetch_method.get_path())]);
            unzip(
                &mp,
                &temp_folder.join(format!("{}.zip", &t.name)),
                &out_folder,
                &t.name,
            )?;
            t.compile_instructions
                .par_iter()
                .try_for_each(|instruction| -> anyhow::Result<()> {
                    transpile(
                        &mp,
                        instruction,
                        &*source_folder,
                        &binding_folder.join(&instruction.save_as),
                        &t.name,
                    )?;
                    Ok(())
                })
        })?;
    eprintln!("{}", "all files transpiled".bright_green().bold());
    Ok(())
}

fn unzip(mp: &MultiProgress, file: &Path, out_folder: &Path, name: &str) -> anyhow::Result<()> {
    let ui = ui::Notifier::new(mp, file, name, ui::TranspileTask::Unzip)?;
    let mut archive = zip::ZipArchive::new(std::fs::File::open(file)?)?;
    archive.extract(out_folder)?;
    ui.finish();
    Ok(())
}
fn transpile(
    mp: &MultiProgress,
    instructions: &CompileInstruction,
    source_folder: &Path,
    out_file: &Path,
    name: &str,
) -> anyhow::Result<()> {
    let target_file = source_folder.join(&instructions.header);
    let ui = ui::Notifier::new(mp, &target_file, name, ui::TranspileTask::Transpile)?;

    let mut builder = bindgen::builder()
        .clang_arg("--target=armv7-unknown-linux-gnueabi")
        .clang_arg("-mfloat-abi=softfp")
        .clang_args(instructions.includes.iter().map(|i| {
            format!(
                "-I{}",
                PathBuf::from_iter([&*source_folder, &**i]).display()
            )
        }))
        .layout_tests(true)
        .derive_default(true)
        .header(target_file.to_str().with_context(|| {
            format!(
                "local file path was not valid utf8: '{}'",
                target_file.display()
            )
        })?);
    for allow in &instructions.allow_list {
        builder = builder.allowlist_function(allow);
    }

    let bindings = builder.generate()?;
    bindings.write_to_file(out_file)?;

    ui.finish();
    Ok(())
}
