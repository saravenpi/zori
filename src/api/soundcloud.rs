use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::process::Command;

/// Represents track information from SoundCloud, YouTube, or Instagram.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundCloudTrack {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: Option<i64>,
    pub url: String,
}

/// Client for handling downloads from SoundCloud, YouTube, and Instagram using yt-dlp.
pub struct SoundCloudClient;

impl SoundCloudClient {
    /// Creates a new SoundCloud client instance.
    pub fn new() -> Self {
        Self
    }

    /// Checks if the provided URL is a SoundCloud URL.
    pub fn is_soundcloud_url(url: &str) -> bool {
        url.contains("soundcloud.com/")
    }

    /// Checks if the provided URL is a YouTube URL.
    ///
    /// Supports various YouTube URL formats including watch, shorts, embeds, and music.
    pub fn is_youtube_url(url: &str) -> bool {
        let lower = url.to_lowercase();
        lower.contains("youtube.com/watch") ||
        lower.contains("youtube.com/v/") ||
        lower.contains("youtube.com/embed/") ||
        lower.contains("youtube.com/shorts/") ||
        lower.contains("youtu.be/") ||
        lower.contains("youtube.com/live/") ||
        lower.contains("m.youtube.com/") ||
        lower.contains("music.youtube.com/watch")
    }

    /// Checks if the provided URL is an Instagram URL.
    ///
    /// Supports posts, reels, and IGTV formats.
    pub fn is_instagram_url(url: &str) -> bool {
        let lower = url.to_lowercase();
        lower.contains("instagram.com/p/") ||
        lower.contains("instagram.com/reel/") ||
        lower.contains("instagram.com/tv/")
    }

    /// Checks if the URL is supported by this client (SoundCloud, YouTube, or Instagram).
    pub fn is_supported_url(url: &str) -> bool {
        Self::is_soundcloud_url(url) || Self::is_youtube_url(url) || Self::is_instagram_url(url)
    }

    /// Identifies the platform from the URL.
    ///
    /// # Returns
    /// The platform name ("YouTube", "Instagram", or "SoundCloud"), or None if unsupported.
    pub fn get_url_platform(url: &str) -> Option<&'static str> {
        if Self::is_youtube_url(url) {
            Some("YouTube")
        } else if Self::is_instagram_url(url) {
            Some("Instagram")
        } else if Self::is_soundcloud_url(url) {
            Some("SoundCloud")
        } else {
            None
        }
    }

    /// Fetches track metadata from the URL using yt-dlp.
    ///
    /// # Arguments
    /// * `url` - The URL to fetch metadata from (SoundCloud, YouTube, or Instagram)
    ///
    /// # Errors
    /// Returns an error if yt-dlp is not installed or if the fetch fails.
    pub async fn get_track_info(url: &str) -> Result<SoundCloudTrack> {
        let output = Command::new("yt-dlp")
            .args(&[
                "--dump-json",
                "--no-playlist",
                url,
            ])
            .output()
            .map_err(|e| anyhow!("Failed to run yt-dlp. Make sure it's installed: {}", e))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("yt-dlp failed: {}", error));
        }

        let json_str = String::from_utf8(output.stdout)?;
        let info: serde_json::Value = serde_json::from_str(&json_str)?;

        Ok(SoundCloudTrack {
            id: info["id"].as_str().unwrap_or("unknown").to_string(),
            title: info["title"].as_str().unwrap_or("Unknown Title").to_string(),
            artist: info["uploader"].as_str().unwrap_or("Unknown Artist").to_string(),
            duration: info["duration"].as_i64(),
            url: url.to_string(),
        })
    }
}

impl Default for SoundCloudClient {
    fn default() -> Self {
        Self::new()
    }
}
