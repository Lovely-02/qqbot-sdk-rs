use crate::{LogFormat, LogTarget, Result, SakuraLogger, WorkerGuard};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindingLogOptions {
    format: Option<BindingLogFormat>,
    ansi: Option<bool>,
    level: Option<String>,
    target: Option<BindingLogTarget>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum BindingLogFormat {
    Pretty,
    Json,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum BindingLogTarget {
    Stdout,
    Stderr,
    FileDaily { path: PathBuf },
    FileHourly { path: PathBuf },
}

impl BindingLogOptions {
    pub fn init(self) -> Result<WorkerGuard> {
        let mut logger = SakuraLogger::builder();
        if let Some(format) = self.format {
            logger = logger.with_format(match format {
                BindingLogFormat::Pretty => LogFormat::Pretty,
                BindingLogFormat::Json => LogFormat::Json,
            });
        }
        if let Some(ansi) = self.ansi {
            logger = logger.with_ansi(ansi);
        }
        if let Some(level) = self.level {
            logger = logger.with_level(level);
        }
        if let Some(target) = self.target {
            logger = logger.with_target(match target {
                BindingLogTarget::Stdout => LogTarget::Stdout,
                BindingLogTarget::Stderr => LogTarget::Stderr,
                BindingLogTarget::FileDaily { path } => LogTarget::FileDaily(path),
                BindingLogTarget::FileHourly { path } => LogTarget::FileHourly(path),
            });
        }
        logger.try_init()
    }
}
