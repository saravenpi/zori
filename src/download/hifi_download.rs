use anyhow::{anyhow, Result};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};

use crate::api::{HifiClient, Track};
use crate::config::{PathFormatter, Settings};
use crate::metadata::MetadataWriter;

#[derive(Debug, Clone)]
pub enum DownloadStatus {
    Pending,
    Downloading { progress: f32 },
    Processing,
    Completed,
    Failed(String),
    Skipped,
}

#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub status: DownloadStatus,
    pub output_path: Option<PathBuf>,
}

#[derive(Debug)]
pub enum DownloadEvent {
    Progress { id: String, progress: f32 },
    StatusChange { id: String, status: DownloadStatus },
    Completed { id: String, path: PathBuf },
    UpdateInfo { id: String, title: String, artist: String },
}

pub struct HifiDownloadManager {
    client: Arc<Mutex<HifiClient>>,
    settings: Settings,
}

impl HifiDownloadManager {
    pub fn new(settings: Settings) -> Self {
        Self {
            client: Arc::new(Mutex::new(HifiClient::new())),
            settings,
        }
    }

    fn quality_string(&self) -> &'static str {
        match self.settings.audio_quality {
            crate::config::AudioQuality::Low96k => "LOW",
            crate::config::AudioQuality::High320k => "HIGH",
            crate::config::AudioQuality::Lossless => "LOSSLESS",
            crate::config::AudioQuality::HiResLossless => "HI_RES_LOSSLESS",
        }
    }

    pub async fn download_track(
        &self,
        track_id: i64,
        album_info: Option<(&str, &str, Option<i32>)>,
        position: Option<u32>,
        event_tx: Option<mpsc::Sender<DownloadEvent>>,
    ) -> Result<PathBuf> {
        let track_id_str = track_id.to_string();

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::StatusChange {
                    id: track_id_str.clone(),
                    status: DownloadStatus::Downloading { progress: 0.0 },
                })
                .await;
        }

        let quality = self.quality_string();

        let mut last_error = None;
        let mut track_response = None;

        for attempt in 0..3 {
            let result = {
                let mut client = self.client.lock().await;
                if attempt > 0 {
                    client.rotate_server();
                }
                client.get_track(track_id, quality).await
            };

            match result {
                Ok(resp) => {
                    track_response = Some(resp);
                    break;
                }
                Err(e) => {
                    last_error = Some(e);
                    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                }
            }
        }

        let track_response = track_response
            .ok_or_else(|| last_error.unwrap_or_else(|| anyhow!("Failed to get track after 3 attempts")))?;

        let track = track_response.to_track();

        let output_path = self.get_track_output_path(&track, album_info, position)?;

        if self.settings.skip_existing && output_path.exists() {
            if let Some(tx) = &event_tx {
                let _ = tx
                    .send(DownloadEvent::StatusChange {
                        id: track_id_str.clone(),
                        status: DownloadStatus::Skipped,
                    })
                    .await;
            }
            return Ok(output_path);
        }

        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let manifest = track_response
            .manifest
            .ok_or_else(|| anyhow!("No manifest in track response"))?;

        let stream_url = {
            let client = self.client.lock().await;
            client.extract_stream_url(&manifest)?
        };

        let codec = {
            let client = self.client.lock().await;
            client.extract_codec(&manifest)
        };

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::Progress {
                    id: track_id_str.clone(),
                    progress: 0.3,
                })
                .await;
        }

        let mut audio_data = None;
        let mut download_error = None;

        for attempt in 0..3 {
            let result = {
                let client = self.client.lock().await;
                client.download_stream(&stream_url).await
            };

            match result {
                Ok(data) => {
                    audio_data = Some(data);
                    break;
                }
                Err(e) => {
                    download_error = Some(e);
                    if attempt < 2 {
                        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                    }
                }
            }
        }

        let audio_data = audio_data
            .ok_or_else(|| download_error.unwrap_or_else(|| anyhow!("Download failed after 3 attempts")))?;

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::Progress {
                    id: track_id_str.clone(),
                    progress: 0.8,
                })
                .await;
        }

        let ext = codec
            .as_deref()
            .map(PathFormatter::get_extension)
            .unwrap_or("m4a");

        let final_path = output_path.with_extension(ext);

        let mut file = File::create(&final_path)?;
        file.write_all(&audio_data)?;

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::StatusChange {
                    id: track_id_str.clone(),
                    status: DownloadStatus::Processing,
                })
                .await;
        }

        self.write_track_metadata(&track, &final_path, album_info)
            .await?;

        if self.settings.save_cover_file {
            self.save_cover_file(&track, &final_path).await?;
        }

        if let Some(tx) = &event_tx {
            let _ = tx
                .send(DownloadEvent::Completed {
                    id: track_id_str,
                    path: final_path.clone(),
                })
                .await;
        }

        Ok(final_path)
    }

    fn get_track_output_path(
        &self,
        track: &Track,
        album_info: Option<(&str, &str, Option<i32>)>,
        position: Option<u32>,
    ) -> Result<PathBuf> {
        let base_path = &self.settings.download_path;

        let relative_path = if let Some((album_title, album_artist, year)) = album_info {
            PathFormatter::format_album_path(
                &self.settings.format_album,
                album_artist,
                album_title,
                &track.title,
                &track.artist_name(),
                track.track_number as u32,
                track.volume_number as u32,
                year,
                track.isrc.as_deref(),
                self.quality_string(),
                track.explicit.unwrap_or(false),
            )
        } else if let Some(pos) = position {
            PathFormatter::format_playlist_path(
                &self.settings.format_playlist,
                "Tracks",
                &track.title,
                &track.artist_name(),
                pos,
            )
        } else {
            PathFormatter::format_track_path(
                &self.settings.format_track,
                &track.title,
                &track.artist_name(),
                self.quality_string(),
                track.explicit.unwrap_or(false),
            )
        };

        Ok(base_path.join(relative_path))
    }

    async fn write_track_metadata(
        &self,
        track: &Track,
        path: &Path,
        album_info: Option<(&str, &str, Option<i32>)>,
    ) -> Result<()> {
        let cover_data = if self.settings.embed_cover {
            self.fetch_cover(track).await.ok()
        } else {
            None
        };

        let (album_title, album_artist, year) = album_info
            .map(|(t, a, y)| (t.to_string(), a.to_string(), y))
            .unwrap_or_else(|| {
                (
                    track.album_title(),
                    track.album_artist(),
                    track.album.as_ref().and_then(|a| a.year()),
                )
            });

        MetadataWriter::write(
            path,
            &track.title,
            &track.artist_name(),
            &track.artists_names(),
            &album_title,
            &album_artist,
            track.track_number as u32,
            track.volume_number as u32,
            track
                .album
                .as_ref()
                .and_then(|a| a.number_of_tracks)
                .unwrap_or(0) as u32,
            track
                .album
                .as_ref()
                .and_then(|a| a.number_of_volumes)
                .unwrap_or(1) as u32,
            year,
            track.isrc.as_deref(),
            track
                .album
                .as_ref()
                .and_then(|a| a.upc.as_deref()),
            track
                .album
                .as_ref()
                .and_then(|a| a.copyright.as_deref()),
            cover_data.as_deref(),
            None,
        )
    }

    async fn fetch_cover(&self, track: &Track) -> Result<Vec<u8>> {
        let cover_url = track
            .album
            .as_ref()
            .and_then(|a| a.cover_url(self.settings.cover_size.dimension()))
            .ok_or_else(|| anyhow!("No cover available"))?;

        let client = reqwest::Client::new();
        let response = client.get(&cover_url).send().await?;
        let bytes = response.bytes().await?;
        Ok(bytes.to_vec())
    }

    async fn save_cover_file(&self, track: &Track, audio_path: &Path) -> Result<()> {
        if let Ok(cover_data) = self.fetch_cover(track).await {
            if let Some(parent) = audio_path.parent() {
                let cover_path = parent.join("cover.jpg");
                if !cover_path.exists() {
                    fs::write(cover_path, cover_data)?;
                }
            }
        }
        Ok(())
    }
}
