use colored::Colorize;
use indicatif::ProgressBar;
use indicatif::{MultiProgress, ProgressFinish, ProgressStyle};
use std::path::Path;
use std::time::Duration;

static SPINNER_STRS: &[&str] = &[
    "==                  ",
    " ==                 ",
    "  ==                ",
    "   ==               ",
    "    ==              ",
    "     ==             ",
    "      ==            ",
    "       ==           ",
    "        ==          ",
    "         ==         ",
    "          ==        ",
    "           ==       ",
    "            ==      ",
    "             ==     ",
    "              ==    ",
    "               ==   ",
    "                ==  ",
    "                 == ",
    "                  ==",
    "                 == ",
    "                ==  ",
    "               ==   ",
    "              ==    ",
    "             ==     ",
    "            ==      ",
    "           ==       ",
    "          ==        ",
    "         ==         ",
    "        ==          ",
    "       ==           ",
    "      ==            ",
    "     ==             ",
    "    ==              ",
    "   ==               ",
    "  ==                ",
    "-==                 ",
    "====================",
];

pub struct DownloadTicker<'a>(&'a mut ProgressBar, bool);
impl<'a> DownloadTicker<'a> {
    pub fn tick(&mut self, amount: u64) {
        if !self.1 {
            self.0.inc(amount)
        }
    }
    pub fn new(pb: &'a mut ProgressBar, is_spinner: bool) -> Self {
        if is_spinner {
            pb.enable_steady_tick(Duration::from_millis(50));
        }
        Self(pb, is_spinner)
    }
}

async fn download_bar_with_update<F: AsyncFnOnce(&mut DownloadTicker) -> anyhow::Result<()>>(
    mp: &MultiProgress,
    callback: F,
    resource_name: &str,
    total_bytes: u64,
) -> anyhow::Result<()> {
    let pb = ProgressBar::new(total_bytes)
        .with_style(
            ProgressStyle::default_bar()
                .progress_chars("=> ")
                .template("     └─── [{bar}] {msg} | {bytes}/{total_bytes}")?,
        )
        .with_message(
            format!("downloading {resource_name}")
                .bright_blue()
                .bold()
                .to_string(),
        )
        .with_finish(ProgressFinish::AndLeave);
    let mut pb = mp.add(pb);
    let mut ticker = DownloadTicker::new(&mut pb, false);
    callback(&mut ticker).await?;
    pb.finish_with_message(
        format!("downloaded {resource_name}")
            .bright_green()
            .bold()
            .to_string(),
    );
    Ok(())
}
async fn download_spinner_with_callback<
    F: AsyncFnOnce(&mut DownloadTicker) -> anyhow::Result<()>,
>(
    mp: &MultiProgress,
    resource_name: &str,
    callback: F,
) -> anyhow::Result<()> {
    let mut pb = mp.add(
        ProgressBar::new_spinner()
            .with_style(
                ProgressStyle::default_spinner()
                    .tick_strings(SPINNER_STRS)
                    .template("     └─── [{spinner}] {msg}")?,
            )
            .with_finish(ProgressFinish::AndLeave)
            .with_message(
                format!("downloading {resource_name}")
                    .bright_blue()
                    .bold()
                    .to_string(),
            ),
    );
    let mut ticker = DownloadTicker::new(&mut pb, true);
    callback(&mut ticker).await?;
    pb.finish_with_message(
        format!("downloaded {resource_name}")
            .bright_green()
            .bold()
            .to_string(),
    );
    Ok(())
}
pub async fn download_visual_callback<F: AsyncFnOnce(&mut DownloadTicker) -> anyhow::Result<()>>(
    mp: &MultiProgress,
    resource_name: &str,
    callback: F,
    length: Option<u64>,
) -> anyhow::Result<()> {
    match length {
        Some(length) => download_bar_with_update(mp, callback, resource_name, length).await,
        None => download_spinner_with_callback(mp, resource_name, callback).await,
    }
}
pub enum TranspileTask {
    Unzip,
    Transpile,
}
impl TranspileTask {
    pub fn active(&self) -> &str {
        match self {
            TranspileTask::Unzip => "unzipping",
            TranspileTask::Transpile => "transpiling",
        }
    }
    pub fn finished(&self) -> &str {
        match self {
            TranspileTask::Unzip => "unzipped",
            TranspileTask::Transpile => "transpiled",
        }
    }
}

pub struct Notifier<'a> {
    progress: ProgressBar,
    task: TranspileTask,
    file_name: &'a Path,
    name: &'a str,
}

impl<'a> Notifier<'a> {
    pub fn new(
        mp: &MultiProgress,
        file_name: &'a Path,
        name: &'a str,
        task: TranspileTask,
    ) -> anyhow::Result<Self> {
        let s = Self {
            progress: mp.add(
                ProgressBar::new_spinner()
                    .with_style(
                        ProgressStyle::default_spinner()
                            .tick_strings(SPINNER_STRS)
                            .template("     └─── [{spinner}] {msg}")?,
                    )
                    .with_message(format!(
                        "{} [{}]",
                        format!("{} '{}'", task.active(), file_name.display())
                            .bright_yellow()
                            .bold(),
                        name
                    ))
                    .with_finish(ProgressFinish::AndLeave),
            ),
            task,
            file_name,
            name,
        };
        s.progress.enable_steady_tick(Duration::from_millis(50));
        Ok(s)
    }
    pub fn finish(self) {
        self.progress.finish_with_message(format!(
            "{} [{}]",
            format!("{} '{}'", self.task.finished(), self.file_name.display())
                .bright_green()
                .bold(),
            self.name
        ));
    }
}
