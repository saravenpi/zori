use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artist {
    pub id: i64,
    pub name: String,
    pub picture: Option<String>,
    #[serde(rename = "type")]
    pub artist_type: Option<String>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Album {
    pub id: i64,
    pub title: String,
    pub cover: Option<String>,
    #[serde(rename = "videoCover")]
    pub video_cover: Option<String>,
    #[serde(rename = "numberOfTracks")]
    pub number_of_tracks: Option<i32>,
    #[serde(rename = "numberOfVideos")]
    pub number_of_videos: Option<i32>,
    #[serde(rename = "numberOfVolumes")]
    pub number_of_volumes: Option<i32>,
    pub duration: Option<i64>,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<String>,
    pub artist: Option<Artist>,
    pub artists: Option<Vec<Artist>>,
    pub upc: Option<String>,
    pub copyright: Option<String>,
    #[serde(rename = "audioQuality")]
    pub audio_quality: Option<String>,
    #[serde(rename = "audioModes")]
    pub audio_modes: Option<Vec<String>>,
    pub explicit: Option<bool>,
    pub popularity: Option<i32>,
}

impl Album {
    pub fn cover_url(&self, size: u32) -> Option<String> {
        self.cover.as_ref().map(|c| {
            format!(
                "https://resources.tidal.com/images/{}/{size}x{size}.jpg",
                c.replace('-', "/")
            )
        })
    }

    pub fn artist_name(&self) -> String {
        self.artist
            .as_ref()
            .map(|a| a.name.clone())
            .unwrap_or_else(|| String::from("Unknown Artist"))
    }

    pub fn year(&self) -> Option<i32> {
        self.release_date
            .as_ref()
            .and_then(|d| d.split('-').next())
            .and_then(|y| y.parse().ok())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: i64,
    pub title: String,
    pub duration: i64,
    #[serde(rename = "trackNumber")]
    pub track_number: i32,
    #[serde(rename = "volumeNumber")]
    pub volume_number: i32,
    #[serde(rename = "audioQuality")]
    pub audio_quality: Option<String>,
    #[serde(rename = "audioModes")]
    pub audio_modes: Option<Vec<String>>,
    #[serde(rename = "mediaMetadataTags")]
    pub media_metadata_tags: Option<Vec<String>>,
    pub artist: Option<Artist>,
    pub artists: Option<Vec<Artist>>,
    pub album: Option<Album>,
    pub isrc: Option<String>,
    pub explicit: Option<bool>,
    #[serde(rename = "allowStreaming")]
    pub allow_streaming: Option<bool>,
}

impl Track {
    pub fn artist_name(&self) -> String {
        self.artist
            .as_ref()
            .map(|a| a.name.clone())
            .or_else(|| {
                self.artists
                    .as_ref()
                    .and_then(|artists| artists.first())
                    .map(|a| a.name.clone())
            })
            .unwrap_or_else(|| String::from("Unknown Artist"))
    }

    pub fn artists_names(&self) -> String {
        self.artists
            .as_ref()
            .map(|artists| {
                artists
                    .iter()
                    .map(|a| a.name.clone())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_else(|| self.artist_name())
    }

    pub fn album_title(&self) -> String {
        self.album
            .as_ref()
            .map(|a| a.title.clone())
            .unwrap_or_else(|| String::from("Unknown Album"))
    }

    pub fn album_artist(&self) -> String {
        self.album
            .as_ref()
            .and_then(|a| a.artist.as_ref())
            .map(|a| a.name.clone())
            .unwrap_or_else(|| self.artist_name())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Video {
    pub id: i64,
    pub title: String,
    pub duration: i64,
    pub quality: Option<String>,
    pub artist: Option<Artist>,
    pub artists: Option<Vec<Artist>>,
    pub album: Option<Album>,
    #[serde(rename = "imageId")]
    pub image_id: Option<String>,
    #[serde(rename = "imagePath")]
    pub image_path: Option<String>,
    pub explicit: Option<bool>,
    #[serde(rename = "allowStreaming")]
    pub allow_streaming: Option<bool>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistCreator {
    pub id: Option<i64>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub creator_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub uuid: String,
    pub title: String,
    pub description: Option<String>,
    #[serde(rename = "numberOfTracks")]
    pub number_of_tracks: Option<i32>,
    #[serde(rename = "numberOfVideos")]
    pub number_of_videos: Option<i32>,
    pub duration: Option<i64>,
    pub created: Option<DateTime<Utc>>,
    #[serde(rename = "lastUpdated")]
    pub last_updated: Option<DateTime<Utc>>,
    pub creator: Option<PlaylistCreator>,
    #[serde(rename = "publicPlaylist")]
    pub public_playlist: Option<bool>,
    pub image: Option<String>,
    #[serde(rename = "squareImage")]
    pub square_image: Option<String>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mix {
    pub id: String,
    pub title: Option<String>,
    #[serde(rename = "subTitle")]
    pub sub_title: Option<String>,
    pub images: Option<MixImages>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixImages {
    #[serde(rename = "SMALL")]
    pub small: Option<MixImage>,
    #[serde(rename = "MEDIUM")]
    pub medium: Option<MixImage>,
    #[serde(rename = "LARGE")]
    pub large: Option<MixImage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixImage {
    pub url: String,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackInfo {
    #[serde(rename = "trackId")]
    pub track_id: i64,
    #[serde(rename = "assetPresentation")]
    pub asset_presentation: String,
    #[serde(rename = "audioMode")]
    pub audio_mode: Option<String>,
    #[serde(rename = "audioQuality")]
    pub audio_quality: String,
    #[serde(rename = "manifestMimeType")]
    pub manifest_mime_type: String,
    pub manifest: String,
    #[serde(rename = "manifestHash")]
    pub manifest_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamManifest {
    #[serde(rename = "mimeType")]
    pub mime_type: String,
    pub codecs: String,
    #[serde(rename = "encryptionType")]
    pub encryption_type: Option<String>,
    #[serde(rename = "keyId")]
    pub key_id: Option<String>,
    pub urls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoPlaybackInfo {
    #[serde(rename = "videoId")]
    pub video_id: i64,
    #[serde(rename = "streamType")]
    pub stream_type: String,
    #[serde(rename = "videoQuality")]
    pub video_quality: String,
    #[serde(rename = "manifestMimeType")]
    pub manifest_mime_type: String,
    pub manifest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lyrics {
    #[serde(rename = "trackId")]
    pub track_id: i64,
    #[serde(rename = "lyricsProvider")]
    pub lyrics_provider: Option<String>,
    #[serde(rename = "providerCommontrackId")]
    pub provider_commontrack_id: Option<String>,
    #[serde(rename = "providerLyricsId")]
    pub provider_lyrics_id: Option<String>,
    pub lyrics: Option<String>,
    pub subtitles: Option<String>,
    #[serde(rename = "isRightToLeft")]
    pub is_right_to_left: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PagedResponse<T> {
    pub limit: i32,
    pub offset: i32,
    #[serde(rename = "totalNumberOfItems")]
    pub total_number_of_items: i32,
    pub items: Vec<T>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistItem {
    pub item: PlaylistItemContent,
    #[serde(rename = "type")]
    pub item_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PlaylistItemContent {
    Track(Track),
    Video(Video),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub artists: Option<PagedResponse<Artist>>,
    pub albums: Option<PagedResponse<Album>>,
    pub tracks: Option<PagedResponse<Track>>,
    pub videos: Option<PagedResponse<Video>>,
    pub playlists: Option<PagedResponse<Playlist>>,
}
