/*
* theory behind it:
 * obtain lock for entire program
 * cache cache_dir and the dependency cache
 * look through cache for the year, if not found, update cache and look again
*/

use std::{
    collections::BTreeMap,
    convert::Infallible,
    fs::{File, OpenOptions},
    path::PathBuf,
    sync::{LazyLock, RwLock},
};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum LockError {
    #[error("no cache directory")]
    NoCacheDir,
    #[error("failed to obtain lock")]
    FailedToObtainLock(#[from] std::io::Error),
}

#[derive(Error, Debug)]
pub enum DependencyCacheError {
    #[error("no cache directory")]
    NoCacheDir,
}

pub struct Lock(File);

pub static CACHE_DIR: LazyLock<Option<PathBuf>> =
    LazyLock::new(|| Some(dirs::cache_dir()?.join("fasimov_do")));

static DEPENDENCY_CACHE: LazyLock<Result<RwLock<Dependencies>, DependencyCacheError>> =
    LazyLock::new(|| {
        let path = CACHE_DIR
            .as_ref()
            .ok_or(DependencyCacheError::NoCacheDir)?
            .join("fasimov_dep_cache.json");
        if !path.exists() {}
        todo!()
    });

pub fn get_year(_lock: Lock, year: u16, verbose: bool) -> Result<Year, Infallible> {
    todo!()
}

pub fn get_lock() -> Result<Lock, LockError> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(
            CACHE_DIR
                .as_ref()
                .ok_or(LockError::NoCacheDir)?
                .join("fasimov_do")
                .join(".lock"),
        )?;
    Ok(Lock(file))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Dependencies {
    pub latest_year: u16,
    pub years: BTreeMap<u16, Year>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Year {
    pub libraries: Vec<Library>,
    pub transcribe: Vec<Transcribe>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Library {
    #[serde(rename = "static")]
    pub statically_linked: bool,
    pub link_as: String,
    pub version: String,
    pub url: String,
    pub save_as: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Transcribe {
    pub fetch_method: FetchMethod,
    pub compile_instructions: Vec<CompileInstruction>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub enum FetchMethod {
    #[serde(rename = "git")]
    Git { url: String, tag: String },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct CompileInstruction {
    pub headers: Vec<PathBuf>,
    pub includes: Vec<PathBuf>,
    pub allow_list: Vec<String>,
    pub save_as: String,
}
