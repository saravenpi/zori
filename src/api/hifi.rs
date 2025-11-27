use anyhow::{anyhow, Result};
use base64::Engine;
use rand::seq::SliceRandom;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use super::models::*;

/// Represents an API server with weighted selection for load balancing.
#[derive(Debug, Clone)]
struct ApiServer {
    base_url: &'static str,
    weight: u32,
}

/// Available HIFI API servers with their respective weights for random selection.
const API_SERVERS: &[ApiServer] = &[
    ApiServer { base_url: "https://katze.qqdl.site", weight: 100 },
    ApiServer { base_url: "https://chaos.squid.wtf", weight: 20 },
    ApiServer { base_url: "https://kraken.squid.wtf", weight: 5 },
    ApiServer { base_url: "https://triton.squid.wtf", weight: 5 },
    ApiServer { base_url: "https://phoenix.squid.wtf", weight: 5 },
];

/// Response structure for track information from the HIFI API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiTrackResponse {
    pub id: i64,
    pub title: String,
    pub duration: i64,
    #[serde(rename = "trackNumber")]
    pub track_number: Option<i32>,
    #[serde(rename = "volumeNumber")]
    pub volume_number: Option<i32>,
    pub artists: Option<Vec<HifiArtist>>,
    pub album: Option<HifiAlbum>,
    pub isrc: Option<String>,
    pub explicit: Option<bool>,
    pub manifest: Option<String>,
    pub quality: Option<String>,
    #[serde(rename = "audioQuality")]
    pub audio_quality: Option<String>,
}

/// Artist information from the HIFI API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiArtist {
    pub id: i64,
    pub name: String,
    pub picture: Option<String>,
}

/// Album information from the HIFI API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiAlbum {
    pub id: i64,
    pub title: String,
    pub cover: Option<String>,
    #[serde(rename = "numberOfTracks")]
    pub number_of_tracks: Option<i32>,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<String>,
    pub artist: Option<HifiArtist>,
    pub artists: Option<Vec<HifiArtist>>,
    pub upc: Option<String>,
    pub copyright: Option<String>,
    pub explicit: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiAlbumResponse {
    pub id: i64,
    pub title: String,
    pub cover: Option<String>,
    #[serde(rename = "numberOfTracks")]
    pub number_of_tracks: Option<i32>,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<String>,
    pub artist: Option<HifiArtist>,
    pub artists: Option<Vec<HifiArtist>>,
    pub upc: Option<String>,
    pub copyright: Option<String>,
    pub explicit: Option<bool>,
    pub tracks: Option<Vec<HifiTrackResponse>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiSearchResponse {
    pub tracks: Option<Vec<HifiTrackResponse>>,
    pub albums: Option<Vec<HifiAlbum>>,
    pub artists: Option<Vec<HifiArtist>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiSearchItemsResponse {
    pub items: Vec<HifiTrackResponse>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
    #[serde(rename = "totalNumberOfItems")]
    pub total_number_of_items: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiArtistSearchWrapper {
    pub artists: HifiArtistSearchResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiArtistSearchResult {
    pub items: Vec<HifiArtist>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
    #[serde(rename = "totalNumberOfItems")]
    pub total_number_of_items: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiAlbumSearchWrapper {
    pub albums: HifiAlbumSearchResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiCombinedSearchResponse {
    pub artists: Option<HifiArtistSearchResult>,
    pub albums: Option<HifiAlbumSearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HifiAlbumSearchResult {
    pub items: Vec<HifiAlbum>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
    #[serde(rename = "totalNumberOfItems")]
    pub total_number_of_items: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ManifestData {
    urls: Vec<String>,
    #[serde(rename = "mimeType")]
    mime_type: Option<String>,
    codecs: Option<String>,
}

/// Client for interacting with HIFI API servers.
///
/// Manages API requests with automatic server rotation and retry logic for resilience.
pub struct HifiClient {
    client: Client,
    current_server: String,
}

impl HifiClient {
    /// Creates a new HIFI client with a randomly selected server.
    pub fn new() -> Self {
        let server = Self::select_server();
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .expect("Failed to create HTTP client"),
            current_server: server,
        }
    }

    /// Selects an API server using weighted random selection.
    fn select_server() -> String {
        let mut rng = rand::thread_rng();
        let mut weighted: Vec<&ApiServer> = Vec::new();

        for server in API_SERVERS {
            for _ in 0..server.weight {
                weighted.push(server);
            }
        }

        weighted
            .choose(&mut rng)
            .map(|s| s.base_url.to_string())
            .unwrap_or_else(|| API_SERVERS[0].base_url.to_string())
    }

    /// Rotates to a different API server for failover handling.
    pub fn rotate_server(&mut self) {
        self.current_server = Self::select_server();
    }

    /// Searches for tracks, albums, and artists across all categories.
    ///
    /// # Arguments
    /// * `query` - The search query string
    ///
    /// Retries up to 3 times with server rotation if no results are found.
    pub async fn search(&mut self, query: &str) -> Result<HifiSearchResponse> {
        let encoded_query = urlencoding::encode(query);
        let mut attempts = 0;
        const MAX_ATTEMPTS: u8 = 3;

        loop {
            attempts += 1;

            let tracks = self.search_tracks(&encoded_query).await;
            let artists = self.search_artists(&encoded_query).await;
            let albums = self.search_albums(&encoded_query).await;

            let has_results = tracks.as_ref().map(|t| !t.is_empty()).unwrap_or(false)
                || artists.as_ref().map(|a| !a.is_empty()).unwrap_or(false)
                || albums.as_ref().map(|a| !a.is_empty()).unwrap_or(false);

            if has_results || attempts >= MAX_ATTEMPTS {
                return Ok(HifiSearchResponse {
                    tracks,
                    albums,
                    artists,
                });
            }

            self.rotate_server();
        }
    }

    async fn search_tracks(&self, encoded_query: &str) -> Option<Vec<HifiTrackResponse>> {
        let url = format!("{}/search?s={}", self.current_server, encoded_query);
        let resp = self.client.get(&url).send().await.ok()?;

        if !resp.status().is_success() {
            return None;
        }

        let text = resp.text().await.ok()?;

        if let Ok(items_resp) = serde_json::from_str::<HifiSearchItemsResponse>(&text) {
            return Some(items_resp.items);
        }
        if let Ok(search_resp) = serde_json::from_str::<HifiSearchResponse>(&text) {
            return search_resp.tracks;
        }
        if let Ok(tracks) = serde_json::from_str::<Vec<HifiTrackResponse>>(&text) {
            return Some(tracks);
        }

        None
    }

    async fn search_artists(&self, encoded_query: &str) -> Option<Vec<HifiArtist>> {
        let url = format!("{}/search?a={}", self.current_server, encoded_query);
        let resp = self.client.get(&url).send().await.ok()?;

        if !resp.status().is_success() {
            return None;
        }

        let text = resp.text().await.ok()?;

        if let Ok(wrappers) = serde_json::from_str::<Vec<HifiArtistSearchWrapper>>(&text) {
            return Some(wrappers.into_iter().flat_map(|w| w.artists.items).collect());
        }
        if let Ok(combined) = serde_json::from_str::<HifiCombinedSearchResponse>(&text) {
            if let Some(artists) = combined.artists {
                return Some(artists.items);
            }
        }
        if let Ok(wrapper) = serde_json::from_str::<HifiArtistSearchWrapper>(&text) {
            return Some(wrapper.artists.items);
        }
        if let Ok(result) = serde_json::from_str::<HifiArtistSearchResult>(&text) {
            return Some(result.items);
        }
        if let Ok(artists) = serde_json::from_str::<Vec<HifiArtist>>(&text) {
            return Some(artists);
        }

        None
    }

    async fn search_albums(&self, encoded_query: &str) -> Option<Vec<HifiAlbum>> {
        let url = format!("{}/search?al={}", self.current_server, encoded_query);
        let resp = self.client.get(&url).send().await.ok()?;

        if !resp.status().is_success() {
            return None;
        }

        let text = resp.text().await.ok()?;

        if let Ok(combined) = serde_json::from_str::<HifiCombinedSearchResponse>(&text) {
            if let Some(albums) = combined.albums {
                return Some(albums.items);
            }
        }
        if let Ok(wrappers) = serde_json::from_str::<Vec<HifiAlbumSearchWrapper>>(&text) {
            return Some(wrappers.into_iter().flat_map(|w| w.albums.items).collect());
        }
        if let Ok(wrapper) = serde_json::from_str::<HifiAlbumSearchWrapper>(&text) {
            return Some(wrapper.albums.items);
        }
        if let Ok(result) = serde_json::from_str::<HifiAlbumSearchResult>(&text) {
            return Some(result.items);
        }
        if let Ok(albums) = serde_json::from_str::<Vec<HifiAlbum>>(&text) {
            return Some(albums);
        }

        None
    }

    /// Fetches detailed track information including the streaming manifest.
    ///
    /// # Arguments
    /// * `track_id` - The unique identifier for the track
    /// * `quality` - The desired audio quality level
    ///
    /// Retries up to 4 times with exponential backoff and server rotation.
    pub async fn get_track(&mut self, track_id: i64, quality: &str) -> Result<HifiTrackResponse> {
        let mut last_error = None;

        for attempt in 0..4 {
            if attempt > 0 {
                self.rotate_server();
                tokio::time::sleep(tokio::time::Duration::from_millis(500 * attempt as u64)).await;
            }

            let url = format!("{}/track/?id={}&quality={}", self.current_server, track_id, quality);
            let response = match self.client.get(&url).send().await {
                Ok(r) => r,
                Err(e) => {
                    last_error = Some(format!("Request error: {}", e));
                    continue;
                }
            };

            if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
                last_error = Some("Rate limited (429)".to_string());
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                continue;
            }

            if !response.status().is_success() {
                last_error = Some(format!("HTTP {}", response.status()));
                continue;
            }

            let text = response.text().await?;

            if text.contains("Too Many Requests") || text.contains("\"detail\"") {
                last_error = Some("API error response".to_string());
                continue;
            }

            match self.parse_track_response(&text) {
                Ok(track) => return Ok(track),
                Err(e) => {
                    last_error = Some(format!("Parse error: {}", e));
                    continue;
                }
            }
        }

        Err(anyhow!("Get track failed after 4 attempts: {}", last_error.unwrap_or_else(|| "Unknown error".to_string())))
    }

    fn parse_track_response(&self, text: &str) -> Result<HifiTrackResponse> {
        if let Ok(track) = serde_json::from_str::<HifiTrackResponse>(text) {
            if track.manifest.is_some() {
                return Ok(track);
            }
        }

        if let Ok(array) = serde_json::from_str::<Vec<serde_json::Value>>(text) {
            let mut track_response: Option<HifiTrackResponse> = None;
            let mut manifest: Option<String> = None;
            let mut audio_quality: Option<String> = None;

            for item in &array {
                if item.get("manifest").is_some() {
                    manifest = item.get("manifest").and_then(|v| v.as_str()).map(|s| s.to_string());
                    audio_quality = item.get("audioQuality").and_then(|v| v.as_str()).map(|s| s.to_string());
                }

                if item.get("id").is_some() && item.get("title").is_some() {
                    if let Ok(track) = serde_json::from_value::<HifiTrackResponse>(item.clone()) {
                        track_response = Some(track);
                    }
                }
            }

            if let Some(mut track) = track_response {
                if manifest.is_some() {
                    track.manifest = manifest;
                }
                if audio_quality.is_some() {
                    track.audio_quality = audio_quality;
                }
                return Ok(track);
            }

            return Err(anyhow!("Array parsed but no valid track found. Has manifest: {}, Has track: {}",
                manifest.is_some(), track_response.is_some()));
        }

        Err(anyhow!("Failed to parse track response - not a valid JSON object or array"))
    }

    /// Fetches album information including its track list.
    ///
    /// # Arguments
    /// * `album_id` - The unique identifier for the album
    pub async fn get_album(&mut self, album_id: i64) -> Result<HifiAlbumResponse> {
        let url = format!("{}/album/?id={}", self.current_server, album_id);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            self.rotate_server();
            let url = format!("{}/album/?id={}", self.current_server, album_id);
            let response = self.client.get(&url).send().await?;
            if !response.status().is_success() {
                return Err(anyhow!("Get album failed: {}", response.status()));
            }
            return Ok(response.json().await?);
        }

        Ok(response.json().await?)
    }

    /// Fetches artist information.
    ///
    /// # Arguments
    /// * `artist_id` - The unique identifier for the artist
    pub async fn get_artist(&mut self, artist_id: i64) -> Result<HifiArtist> {
        let url = format!("{}/artist/?id={}", self.current_server, artist_id);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            self.rotate_server();
            let url = format!("{}/artist/?id={}", self.current_server, artist_id);
            let response = self.client.get(&url).send().await?;
            if !response.status().is_success() {
                return Err(anyhow!("Get artist failed: {}", response.status()));
            }
            return Ok(response.json().await?);
        }

        Ok(response.json().await?)
    }

    /// Fetches all albums for a given artist.
    ///
    /// # Arguments
    /// * `artist_id` - The unique identifier for the artist
    pub async fn get_artist_albums(&mut self, artist_id: i64) -> Result<Vec<HifiAlbum>> {
        let url = format!("{}/artist/albums/?id={}", self.current_server, artist_id);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            self.rotate_server();
            let url = format!("{}/artist/albums/?id={}", self.current_server, artist_id);
            let response = self.client.get(&url).send().await?;
            if !response.status().is_success() {
                return Err(anyhow!("Get artist albums failed: {}", response.status()));
            }
            return Ok(response.json().await?);
        }

        Ok(response.json().await?)
    }

    /// Extracts the stream URL from a base64-encoded manifest.
    ///
    /// # Arguments
    /// * `manifest` - Base64-encoded manifest containing stream URLs
    pub fn extract_stream_url(&self, manifest: &str) -> Result<String> {
        let decoded = base64::engine::general_purpose::STANDARD.decode(manifest)?;
        let decoded_str = String::from_utf8(decoded)?;

        if let Ok(data) = serde_json::from_str::<ManifestData>(&decoded_str) {
            if let Some(url) = data.urls.first() {
                return Ok(url.clone());
            }
        }

        let url_regex = regex::Regex::new(r"https?://[\w\-.~:?#\[\]@!$&'()*+,;=%/]+")?;
        if let Some(m) = url_regex.find(&decoded_str) {
            return Ok(m.as_str().to_string());
        }

        Err(anyhow!("Could not extract stream URL from manifest"))
    }

    /// Extracts codec information from a base64-encoded manifest.
    ///
    /// # Arguments
    /// * `manifest` - Base64-encoded manifest containing codec information
    pub fn extract_codec(&self, manifest: &str) -> Option<String> {
        let decoded = base64::engine::general_purpose::STANDARD.decode(manifest).ok()?;
        let decoded_str = String::from_utf8(decoded).ok()?;
        let data: ManifestData = serde_json::from_str(&decoded_str).ok()?;
        data.codecs
    }

    /// Downloads the audio stream from the given URL.
    ///
    /// # Arguments
    /// * `url` - The stream URL to download from
    pub async fn download_stream(&self, url: &str) -> Result<Vec<u8>> {
        let response = self.client.get(url).send().await?;

        if !response.status().is_success() {
            return Err(anyhow!("Download failed: {}", response.status()));
        }

        let bytes = response.bytes().await?;
        Ok(bytes.to_vec())
    }
}

impl Default for HifiClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HifiTrackResponse {
    /// Converts the HIFI API track response to the internal Track model.
    pub fn to_track(&self) -> Track {
        Track {
            id: self.id,
            title: self.title.clone(),
            duration: self.duration,
            track_number: self.track_number.unwrap_or(1),
            volume_number: self.volume_number.unwrap_or(1),
            audio_quality: self.audio_quality.clone().or(self.quality.clone()),
            audio_modes: None,
            media_metadata_tags: None,
            artist: self.artists.as_ref().and_then(|a| a.first()).map(|a| Artist {
                id: a.id,
                name: a.name.clone(),
                picture: a.picture.clone(),
                artist_type: None,
            }),
            artists: self.artists.as_ref().map(|artists| {
                artists.iter().map(|a| Artist {
                    id: a.id,
                    name: a.name.clone(),
                    picture: a.picture.clone(),
                    artist_type: None,
                }).collect()
            }),
            album: self.album.as_ref().map(|a| a.to_album()),
            isrc: self.isrc.clone(),
            explicit: self.explicit,
            allow_streaming: Some(true),
        }
    }
}

impl HifiAlbum {
    /// Converts the HIFI API album response to the internal Album model.
    pub fn to_album(&self) -> Album {
        Album {
            id: self.id,
            title: self.title.clone(),
            cover: self.cover.clone(),
            video_cover: None,
            number_of_tracks: self.number_of_tracks,
            number_of_videos: None,
            number_of_volumes: Some(1),
            duration: None,
            release_date: self.release_date.clone(),
            artist: self.artist.as_ref().map(|a| Artist {
                id: a.id,
                name: a.name.clone(),
                picture: a.picture.clone(),
                artist_type: None,
            }),
            artists: self.artists.as_ref().map(|artists| {
                artists.iter().map(|a| Artist {
                    id: a.id,
                    name: a.name.clone(),
                    picture: a.picture.clone(),
                    artist_type: None,
                }).collect()
            }),
            upc: self.upc.clone(),
            copyright: self.copyright.clone(),
            audio_quality: None,
            audio_modes: None,
            explicit: self.explicit,
            popularity: None,
        }
    }
}

impl HifiArtist {
    /// Converts the HIFI API artist response to the internal Artist model.
    pub fn to_artist(&self) -> Artist {
        Artist {
            id: self.id,
            name: self.name.clone(),
            picture: self.picture.clone(),
            artist_type: None,
        }
    }
}
