use serde::{Deserialize, Deserializer, Serialize};
use std::fs;
use std::path::PathBuf;
use anyhow::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AudioQuality {
    Low96k,
    #[default]
    High320k,
    Lossless,
    HiResLossless,
}

impl AudioQuality {
    pub fn display_name(&self) -> &'static str {
        match self {
            AudioQuality::Low96k => "Low (96 kbps)",
            AudioQuality::High320k => "High (320 kbps)",
            AudioQuality::Lossless => "Lossless (FLAC)",
            AudioQuality::HiResLossless => "Hi-Res Lossless",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum VideoQuality {
    Low360p,
    #[default]
    Medium480p,
    High720p,
    Full1080p,
}

impl VideoQuality {
    pub fn display_name(&self) -> &'static str {
        match self {
            VideoQuality::Low360p => "360p",
            VideoQuality::Medium480p => "480p",
            VideoQuality::High720p => "720p",
            VideoQuality::Full1080p => "1080p",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CoverSize {
    Px80,
    Px160,
    #[default]
    Px320,
    Px640,
    Px1280,
}

impl CoverSize {
    pub fn dimension(&self) -> u32 {
        match self {
            CoverSize::Px80 => 80,
            CoverSize::Px160 => 160,
            CoverSize::Px320 => 320,
            CoverSize::Px640 => 640,
            CoverSize::Px1280 => 1280,
        }
    }
}

fn expand_path<'de, D>(deserializer: D) -> Result<PathBuf, D::Error>
where
    D: Deserializer<'de>,
{
    let path_str = String::deserialize(deserializer)?;
    let expanded = shellexpand::full(&path_str)
        .map_err(serde::de::Error::custom)?;
    Ok(PathBuf::from(expanded.as_ref()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(deserialize_with = "expand_path")]
    pub download_path: PathBuf,
    pub audio_quality: AudioQuality,
    pub video_quality: VideoQuality,
    pub download_dolby_atmos: bool,
    pub extract_flac: bool,
    pub cover_size: CoverSize,
    pub embed_cover: bool,
    pub save_cover_file: bool,
    pub embed_lyrics: bool,
    pub save_lyrics_file: bool,
    pub skip_existing: bool,
    pub concurrent_downloads: usize,
    pub segments_per_track: usize,
    pub format_album: String,
    pub format_playlist: String,
    pub format_track: String,
    pub format_video: String,
    pub format_mix: String,
}

impl Default for Settings {
    fn default() -> Self {
        let download_path = dirs::download_dir()
            .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join("Downloads"))
            .join("zori");

        Self {
            download_path,
            audio_quality: AudioQuality::default(),
            video_quality: VideoQuality::default(),
            download_dolby_atmos: false,
            extract_flac: true,
            cover_size: CoverSize::default(),
            embed_cover: true,
            save_cover_file: true,
            embed_lyrics: false,
            save_lyrics_file: false,
            skip_existing: true,
            concurrent_downloads: 3,
            segments_per_track: 20,
            format_album: String::from("{album_artist} - {album_title} - {disc_num}{track_num}. {track_title}"),
            format_playlist: String::from("{position}. {artist_name} - {track_title}"),
            format_track: String::from("{artist_name} - {track_title}"),
            format_video: String::from("{artist_name} - {track_title}"),
            format_mix: String::from("{position}. {artist_name} - {track_title}"),
        }
    }
}

impl Settings {
    pub fn config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".config"))
            .join("zori")
    }

    pub fn config_file() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    pub fn yaml_config_file() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_default()
            .join(".zori.yml")
    }

    pub fn load() -> Result<Self> {
        let yaml_config = Self::yaml_config_file();
        if yaml_config.exists() {
            let content = fs::read_to_string(&yaml_config)?;
            let settings: Settings = serde_yaml::from_str(&content)?;
            return Ok(settings);
        }

        let config_file = Self::config_file();
        if config_file.exists() {
            let content = fs::read_to_string(&config_file)?;
            let settings: Settings = toml::from_str(&content)?;
            Ok(settings)
        } else {
            let settings = Settings::default();
            settings.save()?;
            Ok(settings)
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_dir = Self::config_dir();
        fs::create_dir_all(&config_dir)?;
        let content = toml::to_string_pretty(self)?;
        fs::write(Self::config_file(), content)?;
        Ok(())
    }
}
