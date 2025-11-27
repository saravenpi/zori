use anyhow::{anyhow, Result};
use std::path::PathBuf;
use std::process::Command;
use tokio::sync::mpsc;

use crate::api::SoundCloudClient;
use crate::config::Settings;
use super::{DownloadEvent, DownloadStatus};

pub struct SoundCloudDownloadManager {
    settings: Settings,
}

impl SoundCloudDownloadManager {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }

    pub async fn download_track(
        &self,
        url: &str,
        track_id: String,
        event_tx: Option<mpsc::Sender<DownloadEvent>>,
    ) -> Result<PathBuf> {
        let track_info = SoundCloudClient::get_track_info(url).await?;

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::UpdateInfo {
                    id: track_id.clone(),
                    title: track_info.title.clone(),
                    artist: track_info.artist.clone(),
                })
                .await;
        }

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::StatusChange {
                    id: track_id.clone(),
                    status: DownloadStatus::Downloading { progress: 0.1 },
                })
                .await;
        }

        let output_template = self.get_output_template(&track_info.title, &track_info.artist);

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::Progress {
                    id: track_id.clone(),
                    progress: 0.3,
                })
                .await;
        }

        let output = tokio::task::spawn_blocking({
            let url = url.to_string();
            let output_template = output_template.clone();
            move || {
                Command::new("yt-dlp")
                    .args(&[
                        "--extract-audio",
                        "--audio-format", "mp3",
                        "--audio-quality", "0",
                        "--embed-thumbnail",
                        "--add-metadata",
                        "--newline",
                        "-o", &output_template,
                        &url,
                    ])
                    .output()
            }
        })
        .await
        .map_err(|e| anyhow!("Task join error: {}", e))?
        .map_err(|e| anyhow!("Failed to run yt-dlp: {}", e))?;

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::Progress {
                    id: track_id.clone(),
                    progress: 0.8,
                })
                .await;
        }

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            if let Some(tx) = &event_tx {
                let _ = tx
                    .send(DownloadEvent::StatusChange {
                        id: track_id.clone(),
                        status: DownloadStatus::Failed(error.to_string()),
                    })
                    .await;
            }
            return Err(anyhow!("Download failed: {}", error));
        }

        let final_path = PathBuf::from(format!("{}.mp3", output_template));

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::StatusChange {
                    id: track_id.clone(),
                    status: DownloadStatus::Processing,
                })
                .await;
        }

        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::Completed {
                    id: track_id,
                    path: final_path.clone(),
                })
                .await;
        }

        Ok(final_path)
    }

    fn get_output_template(&self, title: &str, artist: &str) -> String {
        let base_path = &self.settings.download_path;
        let sanitized_artist = sanitize_filename::sanitize(artist);
        let sanitized_title = sanitize_filename::sanitize(title);

        let filename = format!("{} - {}", sanitized_artist, sanitized_title);
        base_path.join(filename).to_string_lossy().to_string()
    }
}
