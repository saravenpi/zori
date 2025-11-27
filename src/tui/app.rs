use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use anyhow::Result;

use crate::api::{Album, Artist, HifiClient, SoundCloudClient, Track};
use crate::config::Settings;
use crate::download::{DownloadEvent, DownloadItem, DownloadStatus, HifiDownloadManager, SoundCloudDownloadManager};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Search,
    SearchResults,
    Downloads,
    Settings,
    AlbumView,
    ArtistView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusedElement {
    SearchInput,
    ResultsList,
    DownloadsList,
    SettingsList,
    MenuBar,
}

#[derive(Debug, Clone)]
pub enum SearchResultItem {
    Track(Track),
    Album(Album),
    Artist(Artist),
}

impl SearchResultItem {
    pub fn title(&self) -> String {
        match self {
            SearchResultItem::Track(t) => t.title.clone(),
            SearchResultItem::Album(a) => a.title.clone(),
            SearchResultItem::Artist(a) => a.name.clone(),
        }
    }

    pub fn subtitle(&self) -> String {
        match self {
            SearchResultItem::Track(t) => format!("{} - Track", t.artist_name()),
            SearchResultItem::Album(a) => format!("{} - Album", a.artist_name()),
            SearchResultItem::Artist(_) => "Artist".to_string(),
        }
    }
}

pub struct App {
    pub screen: Screen,
    pub previous_screen: Option<Screen>,
    pub focused: FocusedElement,
    pub settings: Settings,
    pub hifi_client: Arc<Mutex<HifiClient>>,
    pub hifi_download_manager: Arc<HifiDownloadManager>,
    pub soundcloud_download_manager: Arc<SoundCloudDownloadManager>,
    pub search_input: String,
    pub search_cursor_pos: usize,
    pub search_results: Vec<SearchResultItem>,
    pub selected_index: usize,
    pub downloads: Vec<DownloadItem>,
    pub download_event_rx: Option<mpsc::Receiver<DownloadEvent>>,
    pub download_event_tx: Option<mpsc::Sender<DownloadEvent>>,
    pub current_album: Option<(Album, Vec<Track>)>,
    pub current_artist: Option<(Artist, Vec<Album>)>,
    pub status_message: Option<String>,
    pub error_message: Option<String>,
    pub settings_selected: usize,
    pub menu_selected: usize,
    pub should_quit: bool,
    pub is_loading: bool,
    pub loading_tick: usize,
    pub search_result_rx: Option<mpsc::Receiver<Vec<SearchResultItem>>>,
}

impl App {
    pub fn new(settings: Settings) -> Self {
        let (tx, rx) = mpsc::channel(1000);
        let hifi_client = Arc::new(Mutex::new(HifiClient::new()));
        let hifi_download_manager = Arc::new(HifiDownloadManager::new(settings.clone()));
        let soundcloud_download_manager = Arc::new(SoundCloudDownloadManager::new(settings.clone()));

        Self {
            screen: Screen::Home,
            previous_screen: None,
            focused: FocusedElement::MenuBar,
            settings,
            hifi_client,
            hifi_download_manager,
            soundcloud_download_manager,
            search_input: String::new(),
            search_cursor_pos: 0,
            search_results: Vec::new(),
            selected_index: 0,
            downloads: Vec::new(),
            download_event_rx: Some(rx),
            download_event_tx: Some(tx),
            current_album: None,
            current_artist: None,
            status_message: None,
            error_message: None,
            settings_selected: 0,
            menu_selected: 0,
            should_quit: false,
            is_loading: false,
            loading_tick: 0,
            search_result_rx: None,
        }
    }

    pub fn tick_loading(&mut self) {
        if self.is_loading {
            self.loading_tick = (self.loading_tick + 1) % 10;
        }
    }

    pub fn navigate_to(&mut self, screen: Screen) {
        self.previous_screen = Some(self.screen);
        self.screen = screen;
        self.error_message = None;

        if self.focused != FocusedElement::MenuBar {
            match screen {
                Screen::Home => {
                    self.focused = FocusedElement::MenuBar;
                }
                Screen::Search => {
                    self.focused = FocusedElement::SearchInput;
                    self.search_cursor_pos = self.search_input.len();
                }
                Screen::SearchResults => {
                    self.focused = FocusedElement::ResultsList;
                    self.selected_index = 0;
                }
                Screen::Downloads => {
                    self.focused = FocusedElement::DownloadsList;
                    self.selected_index = 0;
                }
                Screen::Settings => {
                    self.focused = FocusedElement::SettingsList;
                    self.settings_selected = 0;
                }
                Screen::AlbumView | Screen::ArtistView => {
                    self.focused = FocusedElement::ResultsList;
                    self.selected_index = 0;
                }
            }
        }
    }

    pub fn go_back(&mut self) {
        if let Some(prev) = self.previous_screen {
            self.screen = prev;
            self.previous_screen = None;
        } else {
            self.screen = Screen::Home;
        }
    }

    pub fn select_next(&mut self) {
        let max = match self.screen {
            Screen::SearchResults => self.search_results.len(),
            Screen::Downloads => self.downloads.len(),
            Screen::AlbumView => self.current_album.as_ref().map(|(_, t)| t.len()).unwrap_or(0),
            Screen::ArtistView => self.current_artist.as_ref().map(|(_, a)| a.len()).unwrap_or(0),
            Screen::Settings => 8,
            _ => 0,
        };

        if max > 0 {
            if self.screen == Screen::Settings {
                if self.settings_selected < max - 1 {
                    self.settings_selected += 1;
                } else {
                    self.settings_selected = 0;
                }
            } else if self.selected_index < max - 1 {
                self.selected_index += 1;
            } else {
                self.selected_index = 0;
            }
        }
    }

    pub fn select_previous(&mut self) {
        let max = match self.screen {
            Screen::SearchResults => self.search_results.len(),
            Screen::Downloads => self.downloads.len(),
            Screen::AlbumView => self.current_album.as_ref().map(|(_, t)| t.len()).unwrap_or(0),
            Screen::ArtistView => self.current_artist.as_ref().map(|(_, a)| a.len()).unwrap_or(0),
            Screen::Settings => 8,
            _ => 0,
        };

        if max > 0 {
            if self.screen == Screen::Settings {
                if self.settings_selected > 0 {
                    self.settings_selected -= 1;
                } else {
                    self.settings_selected = max - 1;
                }
            } else if self.selected_index > 0 {
                self.selected_index -= 1;
            } else {
                self.selected_index = max - 1;
            }
        }
    }

    pub fn menu_items() -> Vec<&'static str> {
        vec!["Home", "Search", "Downloads", "Settings"]
    }

    pub fn menu_next(&mut self) {
        let items = Self::menu_items();
        if self.menu_selected < items.len() - 1 {
            self.menu_selected += 1;
        } else {
            self.menu_selected = 0;
        }
    }

    pub fn menu_previous(&mut self) {
        let items = Self::menu_items();
        if self.menu_selected > 0 {
            self.menu_selected -= 1;
        } else {
            self.menu_selected = items.len() - 1;
        }
    }

    pub fn menu_select(&mut self) {
        match self.menu_selected {
            0 => self.navigate_to(Screen::Home),
            1 => self.navigate_to(Screen::Search),
            2 => self.navigate_to(Screen::Downloads),
            3 => self.navigate_to(Screen::Settings),
            _ => {}
        }
    }

    pub fn toggle_focus(&mut self) {
        self.focused = match self.focused {
            FocusedElement::MenuBar => {
                match self.screen {
                    Screen::Home => FocusedElement::MenuBar,
                    Screen::Search => FocusedElement::SearchInput,
                    Screen::SearchResults => FocusedElement::ResultsList,
                    Screen::Downloads => FocusedElement::DownloadsList,
                    Screen::Settings => FocusedElement::SettingsList,
                    Screen::AlbumView => FocusedElement::ResultsList,
                    Screen::ArtistView => FocusedElement::ResultsList,
                }
            }
            _ => FocusedElement::MenuBar,
        };
    }

    pub fn start_search(&mut self) {
        if self.search_input.is_empty() || self.is_loading {
            return;
        }

        let input = self.search_input.trim();
        let looks_like_url = input.contains("://") ||
                            input.starts_with("www.") ||
                            input.contains(".com/") ||
                            input.contains(".org/") ||
                            input.contains(".net/") ||
                            input.contains(".io/") ||
                            input.contains(".be/") ||
                            input.contains(".tv/") ||
                            (input.contains('.') && (input.contains('/') || input.contains('=')));

        if looks_like_url {
            if SoundCloudClient::is_supported_url(input) {
                self.start_url_download();
                return;
            } else {
                self.error_message = Some("Unsupported URL. Only YouTube, Instagram, and SoundCloud links are supported.".to_string());
                self.status_message = None;
                return;
            }
        }

        self.is_loading = true;
        self.loading_tick = 0;
        self.status_message = Some("Searching...".to_string());
        self.error_message = None;
        self.search_results.clear();

        let (tx, rx) = mpsc::channel(10);
        self.search_result_rx = Some(rx);

        let client = self.hifi_client.clone();
        let query = self.search_input.clone();

        tokio::spawn(async move {
            let result = {
                let mut c = client.lock().await;
                c.search(&query).await
            };

            match result {
                Ok(response) => {
                    let mut items = Vec::new();

                    if let Some(tracks) = response.tracks {
                        for track in tracks {
                            items.push(SearchResultItem::Track(track.to_track()));
                        }
                    }

                    if let Some(albums) = response.albums {
                        for album in albums {
                            items.push(SearchResultItem::Album(album.to_album()));
                        }
                    }

                    if let Some(artists) = response.artists {
                        for artist in artists {
                            items.push(SearchResultItem::Artist(artist.to_artist()));
                        }
                    }

                    let _ = tx.send(items).await;
                }
                Err(_) => {
                    let _ = tx.send(Vec::new()).await;
                }
            }
        });
    }

    fn start_url_download(&mut self) {
        let url = self.search_input.clone();
        let manager = self.soundcloud_download_manager.clone();
        let event_tx = self.download_event_tx.clone();

        let platform = SoundCloudClient::get_url_platform(&url).unwrap_or("URL");
        self.status_message = Some(format!("Starting {} download...", platform));

        let prefix = if SoundCloudClient::is_youtube_url(&url) {
            "yt"
        } else if SoundCloudClient::is_instagram_url(&url) {
            "ig"
        } else {
            "sc"
        };

        let download_id = format!("{}_{}", prefix, uuid::Uuid::new_v4());
        self.downloads.push(DownloadItem {
            id: download_id.clone(),
            title: format!("{} Track", platform),
            artist: "Loading...".to_string(),
            status: DownloadStatus::Pending,
            output_path: None,
        });

        self.navigate_to(Screen::Downloads);
        self.menu_selected = 2;

        tokio::spawn(async move {
            match manager.download_track(&url, download_id, event_tx).await {
                Ok(_) => {},
                Err(e) => {
                    eprintln!("SoundCloud download error: {}", e);
                }
            }
        });
    }

    pub fn check_search_results(&mut self) {
        if let Some(ref mut rx) = self.search_result_rx {
            match rx.try_recv() {
                Ok(items) => {
                    self.is_loading = false;
                    self.search_results = items;
                    self.status_message = Some(format!("Found {} results", self.search_results.len()));
                    self.navigate_to(Screen::SearchResults);
                    self.search_result_rx = None;
                }
                Err(mpsc::error::TryRecvError::Empty) => {}
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    self.is_loading = false;
                    self.error_message = Some("Search failed".to_string());
                    self.search_result_rx = None;
                }
            }
        }
    }

    pub fn cancel_search(&mut self) {
        self.is_loading = false;
        self.search_result_rx = None;
        self.status_message = Some("Search cancelled".to_string());
    }

    pub async fn download_selected(&mut self) -> Result<()> {
        if self.selected_index >= self.search_results.len() {
            return Ok(());
        }

        let item = self.search_results[self.selected_index].clone();
        let event_tx = self.download_event_tx.clone();
        let hifi_manager = self.hifi_download_manager.clone();
        let hifi_client = self.hifi_client.clone();

        match item {
            SearchResultItem::Track(track) => {
                self.downloads.push(DownloadItem {
                    id: track.id.to_string(),
                    title: track.title.clone(),
                    artist: track.artist_name(),
                    status: DownloadStatus::Pending,
                    output_path: None,
                });
                let track_id = track.id;
                let track_id_str = track.id.to_string();
                tokio::spawn(async move {
                    if let Err(e) = hifi_manager.download_track(track_id, None, None, event_tx.clone()).await {
                        if let Some(tx) = event_tx {
                            let _ = tx.send(DownloadEvent::StatusChange {
                                id: track_id_str,
                                status: DownloadStatus::Failed(e.to_string()),
                            }).await;
                        }
                    }
                });
            }
            SearchResultItem::Album(album) => {
                let album_response = {
                    let mut client = hifi_client.lock().await;
                    client.get_album(album.id).await?
                };

                if let Some(tracks) = album_response.tracks {
                    for track in tracks {
                        self.downloads.push(DownloadItem {
                            id: track.id.to_string(),
                            title: track.title.clone(),
                            artist: track.artists.as_ref()
                                .and_then(|a| a.first())
                                .map(|a| a.name.clone())
                                .unwrap_or_default(),
                            status: DownloadStatus::Pending,
                            output_path: None,
                        });

                        let hifi_manager = hifi_manager.clone();
                        let album_title = album.title.clone();
                        let album_artist = album.artist_name();
                        let year = album.year();
                        let event_tx = event_tx.clone();
                        let track_id = track.id;
                        let track_id_str = track.id.to_string();

                        tokio::spawn(async move {
                            if let Err(e) = hifi_manager
                                .download_track(track_id, Some((&album_title, &album_artist, year)), None, event_tx.clone())
                                .await {
                                if let Some(tx) = event_tx {
                                    let _ = tx.send(DownloadEvent::StatusChange {
                                        id: track_id_str,
                                        status: DownloadStatus::Failed(e.to_string()),
                                    }).await;
                                }
                            }
                        });
                    }
                }
            }
            SearchResultItem::Artist(artist) => {
                let albums = {
                    let mut client = hifi_client.lock().await;
                    client.get_artist_albums(artist.id).await?
                };

                for album in albums {
                    let album_response = {
                        let mut client = hifi_client.lock().await;
                        client.get_album(album.id).await?
                    };

                    if let Some(tracks) = album_response.tracks {
                        for track in tracks {
                            self.downloads.push(DownloadItem {
                                id: track.id.to_string(),
                                title: track.title.clone(),
                                artist: track.artists.as_ref()
                                    .and_then(|a| a.first())
                                    .map(|a| a.name.clone())
                                    .unwrap_or_default(),
                                status: DownloadStatus::Pending,
                                output_path: None,
                            });

                            let hifi_manager = hifi_manager.clone();
                            let album_title = album.title.clone();
                            let album_artist = album.artist.as_ref()
                                .map(|a| a.name.clone())
                                .unwrap_or_default();
                            let year = album.release_date.as_ref()
                                .and_then(|d| d.split('-').next())
                                .and_then(|y| y.parse().ok());
                            let event_tx = event_tx.clone();
                            let track_id = track.id;
                            let track_id_str = track.id.to_string();

                            tokio::spawn(async move {
                                if let Err(e) = hifi_manager
                                    .download_track(track_id, Some((&album_title, &album_artist, year)), None, event_tx.clone())
                                    .await {
                                    if let Some(tx) = event_tx {
                                        let _ = tx.send(DownloadEvent::StatusChange {
                                            id: track_id_str,
                                            status: DownloadStatus::Failed(e.to_string()),
                                        }).await;
                                    }
                                }
                            });
                        }
                    }
                }
            }
        }

        self.status_message = Some("Download started!".to_string());
        Ok(())
    }

    pub fn process_download_events(&mut self) {
        if let Some(rx) = &mut self.download_event_rx {
            while let Ok(event) = rx.try_recv() {
                match event {
                    DownloadEvent::Progress { id, progress } => {
                        if let Some(item) = self.downloads.iter_mut().find(|d| d.id == id) {
                            item.status = DownloadStatus::Downloading { progress };
                        }
                    }
                    DownloadEvent::StatusChange { id, status } => {
                        if let Some(item) = self.downloads.iter_mut().find(|d| d.id == id) {
                            item.status = status;
                        }
                    }
                    DownloadEvent::Completed { id, path } => {
                        if let Some(item) = self.downloads.iter_mut().find(|d| d.id == id) {
                            item.status = DownloadStatus::Completed;
                            item.output_path = Some(path);
                        }
                    }
                    DownloadEvent::UpdateInfo { id, title, artist } => {
                        if let Some(item) = self.downloads.iter_mut().find(|d| d.id == id) {
                            item.title = title;
                            item.artist = artist;
                        }
                    }
                }
            }
        }
    }

    pub async fn view_album(&mut self, album_id: i64) -> Result<()> {
        let album_response = {
            let mut client = self.hifi_client.lock().await;
            client.get_album(album_id).await?
        };

        let album = crate::api::HifiAlbum {
            id: album_response.id,
            title: album_response.title.clone(),
            cover: album_response.cover.clone(),
            number_of_tracks: album_response.number_of_tracks,
            release_date: album_response.release_date.clone(),
            artist: album_response.artist.clone(),
            artists: album_response.artists.clone(),
            upc: album_response.upc.clone(),
            copyright: album_response.copyright.clone(),
            explicit: album_response.explicit,
        }.to_album();

        let tracks: Vec<Track> = album_response.tracks
            .unwrap_or_default()
            .into_iter()
            .map(|t| t.to_track())
            .collect();

        self.current_album = Some((album, tracks));
        self.navigate_to(Screen::AlbumView);

        Ok(())
    }

    pub async fn view_artist(&mut self, artist_id: i64) -> Result<()> {
        let (artist, albums) = {
            let mut client = self.hifi_client.lock().await;
            let artist = client.get_artist(artist_id).await?;
            let albums = client.get_artist_albums(artist_id).await?;
            (artist, albums)
        };

        let artist_model = artist.to_artist();
        let albums_model: Vec<Album> = albums.into_iter().map(|a| a.to_album()).collect();

        self.current_artist = Some((artist_model, albums_model));
        self.navigate_to(Screen::ArtistView);

        Ok(())
    }
}
