use std::{
    collections::BTreeMap,
    fs::OpenOptions,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

use anyhow::Context;
use colored::Colorize;
use fs2::FileExt;
use futures_util::StreamExt;
use indicatif::MultiProgress;
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncWriteExt, BufWriter},
};

use crate::ui::{self, DownloadTicker};

#[allow(unused)]
static DEPENDENCY_URL: &'static str = "https://gist.githubusercontent.com/ThatScooterGuy/714780495f5edc015c3f6a030db02416/raw/fasimov-dep.json";
#[allow(unused)]
static TEST_URL: &'static str = "http://speedtest.tele2.net/100MB.zip";

pub fn into_cache_error(opt: Option<&PathBuf>) -> anyhow::Result<&PathBuf> {
    Ok(opt.context("failed to get cache dir")?)
}

pub static CACHE_DIR: LazyLock<Option<PathBuf>> =
    LazyLock::new(|| Some(dirs::cache_dir()?.join("fasimov_do")));

async fn read_file(path: &Path) -> anyhow::Result<Vec<u8>> {
    let mut file = File::open(path).await?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).await?;
    Ok(buf)
}

async fn create_dirs(year: u16) -> anyhow::Result<()> {
    let mut year_path = PathBuf::from_iter([
        into_cache_error(CACHE_DIR.as_ref())?,
        Path::new("years"),
        Path::new(&year.to_string()),
    ]);
    tokio::fs::create_dir_all(&year_path).await?;

    for path in ["transcribe", "temp", "libraries", "bindings"] {
        year_path.push(path);
        if !year_path.exists() {
            tokio::fs::create_dir(&year_path)
                .await
                .context("failed to create necessary directory")?;
        }
        year_path.pop();
    }
    Ok(())
}

async fn no_installation(year: u16) -> anyhow::Result<()> {
    let dir = PathBuf::from_iter([
        into_cache_error(CACHE_DIR.as_ref())?,
        Path::new("years"),
        Path::new(&year.to_string()),
    ]);
    if dir.exists() {
        return Err(anyhow::anyhow!(format!(
            "installation already exists at '{}'",
            dir.display()
        )));
    }
    Ok(())
}

#[tokio::main]
pub async fn fetch_dependencies(_lock: &Lock, year: u16) -> anyhow::Result<()> {
    no_installation(year).await?;
    eprintln!("──── {}", "downloading dependencies".bright_blue().bold());
    let mp = MultiProgress::new();

    let year_info = fetch_year_info(&mp, year).await?;
    create_dirs(year_info.year).await?;
    download_libraries(mp.clone(), year_info.libraries.clone(), year).await?;
    eprintln!("{}", "all dependencies downloaded".bright_green().bold());
    Ok(())
}

#[tokio::main]
pub async fn download_transcribe(_lock: &Lock, year: u16) -> anyhow::Result<Year> {
    eprintln!("{}", "downloading dependencies".bright_blue().bold());

    let mp = MultiProgress::new();
    let year_info = fetch_year_info(&mp, year).await?;
    create_dirs(year_info.year).await?;
    download_sources(mp.clone(), year_info.transcribe.clone(), year).await?;
    eprintln!("{}", "all dependencies downloaded".bright_green().bold());
    Ok(year_info)
}

async fn update_dependencie_cache(mp: &MultiProgress) -> anyhow::Result<()> {
    let response = reqwest::get(DEPENDENCY_URL)
        .await
        .context("failed to connect to github (where the dependency cache is stored)")?;
    let length = response.content_length();
    let mut stream = response.bytes_stream();
    let mut writer = BufWriter::new(
        File::create(PathBuf::from_iter([
            into_cache_error(CACHE_DIR.as_ref())?,
            Path::new("fasimov_dep_cache.json"),
        ]))
        .await?,
    );
    let callback = async |ticker: &mut crate::ui::DownloadTicker| -> anyhow::Result<()> {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            writer.write_all(&chunk).await?;

            ticker.tick(chunk.len() as u64);
        }
        writer.flush().await?;
        Ok(())
    };
    crate::ui::download_visual_callback(&mp, "dependency cache", callback, length).await?;
    Ok(())
}

async fn fetch_year_info(mp: &MultiProgress, year: u16) -> anyhow::Result<Year> {
    let mut updated = false;
    let path = PathBuf::from_iter([
        into_cache_error(CACHE_DIR.as_ref())?,
        Path::new("fasimov_dep_cache.json"),
    ]);

    if !path.exists() {
        updated = true;
        update_dependencie_cache(mp).await?;
    }

    let buf = read_file(&path).await?;

    let mut dependencies: Dependencies = serde_json::from_slice(&buf).with_context(|| {
        format!(
            "failed to parse cache file at '{}', consider clearing the cache with 'fasimov_do remove dep-cache'",
            path.display()
        )
    })?;

    if !dependencies.years.contains_key(&year) && !updated && dependencies.latest_year < year {
        update_dependencie_cache(mp).await?;

        let buf = read_file(&path).await?;
        let mut dependencies: Dependencies = serde_json::from_slice(&buf).with_context(|| {
            format!(
                "failed to parse cache file at '{}', consider clearing the cache with 'fasimov_do remove dep-cache'",
                path.display()
            )
        })?;
        return dependencies
            .years
            .remove(&year)
            .context("failed to find year in cache");
    } else {
        return dependencies
            .years
            .remove(&year)
            .context("failed to find year in cache");
    }
}

pub struct Lock(#[allow(dead_code)] std::fs::File);

pub fn get_lock() -> anyhow::Result<Lock> {
    let cache_dir = into_cache_error(CACHE_DIR.as_ref())?;

    std::fs::create_dir_all(cache_dir)?;

    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(cache_dir.join(".lock"))?;

    if file.try_lock_exclusive().is_err() {
        eprintln!("waiting on file lock");
        file.lock_exclusive().context("failed to obtain lock")?;
    }
    Ok(Lock(file))
}

async fn download_sources(
    mp: MultiProgress,
    transcribes: Arc<Vec<Transcribe>>,
    year: u16,
) -> anyhow::Result<()> {
    let mut handles = Vec::new();
    for (idx, _) in transcribes.iter().enumerate() {
        let mp = mp.clone();
        let transcribes = transcribes.clone();
        handles.push(tokio::spawn(download_source(mp, transcribes, year, idx)));
    }
    for handle in handles {
        handle.await??;
    }
    Ok(())
}

async fn download_source(
    mp: MultiProgress,
    transcribes: Arc<Vec<Transcribe>>,
    year: u16,
    idx: usize,
) -> anyhow::Result<()> {
    let transcribe = &transcribes[idx];
    let get_method = match &transcribe.fetch_method {
        FetchMethod::Github { user, repo, tag } => {
            format!(
                "https://github.com/{}/{}/archive/refs/tags/{}.zip",
                user, repo, tag
            )
        }
    };

    let request = reqwest::get(&get_method).await?;
    let length = request.content_length();
    let mut reader = request.bytes_stream();
    let path = PathBuf::from_iter([
        CACHE_DIR.as_ref().context("failed to get cache dir")?,
        Path::new("years"),
        Path::new(&year.to_string()),
        Path::new("temp"),
        Path::new(&format!("{}.zip", transcribe.name)),
    ]);
    let mut writer = BufWriter::new(File::create(&path).await.unwrap());
    let callback = async move |ticker: &mut DownloadTicker| -> anyhow::Result<()> {
        while let Some(chunk) = reader.next().await {
            let chunk = chunk?;
            writer.write_all(&chunk).await?;
            ticker.tick(chunk.len() as u64);
        }
        writer.flush().await?;
        Ok(())
    };
    ui::download_visual_callback(&mp, &transcribe.name, callback, length).await
}

async fn download_libraries(
    mp: MultiProgress,
    libraries: Arc<Vec<Library>>,
    year: u16,
) -> anyhow::Result<()> {
    let mut handles = Vec::new();
    for (idx, _) in libraries.iter().enumerate() {
        let mp = mp.clone();
        let libraries = libraries.clone();
        handles.push(tokio::spawn(download_library(mp, libraries, year, idx)));
    }
    for handle in handles {
        handle.await??;
    }
    Ok(())
}

async fn download_library(
    mp: MultiProgress,
    libraries: Arc<Vec<Library>>,
    year: u16,
    library_idx: usize,
) -> anyhow::Result<()> {
    let library = &libraries[library_idx];
    let request = reqwest::get(&library.url).await?;
    let length = request.content_length();
    let mut reader = request.bytes_stream();
    let path = PathBuf::from_iter([
        into_cache_error(CACHE_DIR.as_ref())?,
        Path::new("years"),
        Path::new(&year.to_string()),
        Path::new("libraries"),
        Path::new(&library.save_as),
    ]);
    let mut writer = BufWriter::new(File::create(&path).await.unwrap());
    let callback = async move |ticker: &mut DownloadTicker| -> anyhow::Result<()> {
        while let Some(chunk) = reader.next().await {
            let chunk = chunk?;
            writer.write_all(&chunk).await?;
            ticker.tick(chunk.len() as u64);
        }
        writer.flush().await?;
        Ok(())
    };
    ui::download_visual_callback(&mp, &library.link_as, callback, length).await
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Dependencies {
    pub latest_year: u16,
    pub years: BTreeMap<u16, Year>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct Year {
    pub year: u16,
    pub libraries: Arc<Vec<Library>>,
    pub transcribe: Arc<Vec<Transcribe>>,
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
    pub name: String,
    pub fetch_method: FetchMethod,
    pub compile_instructions: Vec<CompileInstruction>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub enum FetchMethod {
    #[serde(rename = "github")]
    Github {
        user: String,
        repo: String,
        tag: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize)]
pub struct CompileInstruction {
    pub header: PathBuf,
    pub includes: Vec<PathBuf>,
    pub allow_list: Vec<String>,
    pub save_as: String,
}

impl FetchMethod {
    pub fn get_path(&self) -> String {
        match self {
            FetchMethod::Github { repo, tag, .. } => {
                format!("{}-{}", repo, tag.strip_prefix('v').unwrap_or(tag))
            }
        }
    }
}
