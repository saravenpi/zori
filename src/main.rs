mod api;
mod config;
mod download;
mod metadata;
mod tui;

use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::Duration;

use config::Settings;
use tui::{App, AppEvent, EventHandler, Screen, is_quit_key, render};

/// Entry point for the Zori media downloader application.
///
/// Initializes the terminal UI, loads settings, and starts the main event loop.
/// Handles terminal setup/cleanup and error reporting.
#[tokio::main]
async fn main() -> Result<()> {
    let settings = Settings::load()?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal, settings).await;

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {}", e);
    }

    Ok(())
}

/// Runs the main application loop with the provided terminal backend.
///
/// # Arguments
/// * `terminal` - Mutable reference to the terminal for rendering
/// * `settings` - Application settings loaded from configuration
///
/// Processes events, updates application state, and renders the UI until the user quits.
async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    settings: Settings,
) -> Result<()> {
    let mut app = App::new(settings);
    let mut events = EventHandler::new(Duration::from_millis(100));

    loop {
        app.process_download_events();
        app.check_search_results();
        app.tick_loading();

        terminal.draw(|frame| render(frame, &app))?;

        if let Some(event) = events.next().await {
            match event {
                AppEvent::Key(key) => {
                    if matches!(key.code, KeyCode::Char('c')) && key.modifiers.contains(KeyModifiers::CONTROL) {
                        break;
                    }

                    if is_quit_key(&key) && app.screen != Screen::Search {
                        break;
                    }

                    handle_key_event(&mut app, key).await?;

                    if app.should_quit {
                        break;
                    }
                }
                AppEvent::Tick => {}
            }
        }
    }

    Ok(())
}

/// Dispatches keyboard events to the appropriate screen-specific handler.
///
/// # Arguments
/// * `app` - Mutable reference to the application state
/// * `key` - The keyboard event to handle
async fn handle_key_event(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    match app.screen {
        Screen::Home => handle_home_keys(app, key).await?,
        Screen::Search => handle_search_keys(app, key).await?,
        Screen::SearchResults => handle_search_results_keys(app, key).await?,
        Screen::Downloads => handle_downloads_keys(app, key).await?,
        Screen::Settings => handle_settings_keys(app, key).await?,
        Screen::AlbumView => handle_album_view_keys(app, key).await?,
        Screen::ArtistView => handle_artist_view_keys(app, key).await?,
    }

    Ok(())
}

/// Handles keyboard input for the Home screen.
///
/// Supports navigation between menu items, focus toggling, and quick shortcuts.
async fn handle_home_keys(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Tab | KeyCode::BackTab => {
            app.toggle_focus();
        }
        KeyCode::Enter => {
            app.menu_select();
        }
        KeyCode::Char('s') => {
            app.navigate_to(Screen::Search);
        }
        KeyCode::Char('d') => {
            app.navigate_to(Screen::Downloads);
        }
        KeyCode::Left | KeyCode::Char('h') => {
            app.menu_previous();
        }
        KeyCode::Right | KeyCode::Char('l') => {
            app.menu_next();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.menu_next();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.menu_previous();
        }
        _ => {}
    }
    Ok(())
}

/// Handles keyboard input for the Search screen.
///
/// Manages text input, cursor navigation, and menu bar focus switching.
/// Routes keys to menu navigation when MenuBar is focused.
async fn handle_search_keys(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    use tui::FocusedElement;

    if app.focused == FocusedElement::MenuBar {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                app.menu_next();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                app.menu_previous();
            }
            KeyCode::Enter => {
                app.menu_select();
            }
            KeyCode::Tab | KeyCode::BackTab => {
                app.toggle_focus();
            }
            _ => {}
        }
        return Ok(());
    }

    match key.code {
        KeyCode::Enter => {
            if !app.is_loading {
                app.start_search();
            }
        }
        KeyCode::Esc => {
            if app.is_loading {
                app.cancel_search();
            } else {
                app.go_back();
            }
        }
        KeyCode::Char(c) => {
            if !app.is_loading {
                app.search_input.insert(app.search_cursor_pos, c);
                app.search_cursor_pos += 1;
            }
        }
        KeyCode::Backspace => {
            if !app.is_loading && app.search_cursor_pos > 0 {
                app.search_cursor_pos -= 1;
                app.search_input.remove(app.search_cursor_pos);
            }
        }
        KeyCode::Delete => {
            if !app.is_loading && app.search_cursor_pos < app.search_input.len() {
                app.search_input.remove(app.search_cursor_pos);
            }
        }
        KeyCode::Left => {
            if !app.is_loading && app.search_cursor_pos > 0 {
                app.search_cursor_pos -= 1;
            }
        }
        KeyCode::Right => {
            if !app.is_loading && app.search_cursor_pos < app.search_input.len() {
                app.search_cursor_pos += 1;
            }
        }
        KeyCode::Home => {
            if !app.is_loading {
                app.search_cursor_pos = 0;
            }
        }
        KeyCode::End => {
            if !app.is_loading {
                app.search_cursor_pos = app.search_input.len();
            }
        }
        KeyCode::Tab | KeyCode::BackTab => {
            app.toggle_focus();
        }
        _ => {}
    }
    Ok(())
}

/// Handles keyboard input for the Search Results screen.
///
/// Supports navigating results, downloading tracks, viewing albums/artists, and menu navigation.
async fn handle_search_results_keys(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    use tui::FocusedElement;

    if app.focused == FocusedElement::MenuBar {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                app.menu_next();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                app.menu_previous();
            }
            KeyCode::Enter => {
                app.menu_select();
            }
            KeyCode::Tab | KeyCode::BackTab => {
                app.toggle_focus();
            }
            _ => {}
        }
        return Ok(());
    }

    match key.code {
        KeyCode::Enter | KeyCode::Char('d') => {
            if let Err(e) = app.download_selected().await {
                app.error_message = Some(e.to_string());
            }
        }
        KeyCode::Esc => {
            app.navigate_to(Screen::Search);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_previous();
        }
        KeyCode::Char('v') => {
            if app.selected_index < app.search_results.len() {
                let item = app.search_results[app.selected_index].clone();
                match item {
                    tui::SearchResultItem::Album(album) => {
                        if let Err(e) = app.view_album(album.id).await {
                            app.error_message = Some(e.to_string());
                        }
                    }
                    tui::SearchResultItem::Artist(artist) => {
                        if let Err(e) = app.view_artist(artist.id).await {
                            app.error_message = Some(e.to_string());
                        }
                    }
                    tui::SearchResultItem::Track(_) => {}
                }
            }
        }
        KeyCode::Tab | KeyCode::BackTab => {
            app.toggle_focus();
        }
        _ => {}
    }
    Ok(())
}

/// Handles keyboard input for the Downloads screen.
///
/// Allows navigation through downloads, clearing completed items, and menu navigation.
async fn handle_downloads_keys(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    use tui::FocusedElement;

    if app.focused == FocusedElement::MenuBar {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                app.menu_next();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                app.menu_previous();
            }
            KeyCode::Enter => {
                app.menu_select();
            }
            KeyCode::Tab | KeyCode::BackTab => {
                app.toggle_focus();
            }
            _ => {}
        }
        return Ok(());
    }

    match key.code {
        KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_previous();
        }
        KeyCode::Char('c') => {
            app.downloads.retain(|d| {
                !matches!(d.status, download::DownloadStatus::Completed | download::DownloadStatus::Skipped)
            });
            app.selected_index = 0;
        }
        KeyCode::Tab | KeyCode::BackTab => {
            app.toggle_focus();
        }
        _ => {}
    }
    Ok(())
}

/// Handles keyboard input for the Settings screen.
///
/// Manages navigation through settings and toggling configuration values.
async fn handle_settings_keys(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    use tui::FocusedElement;

    if app.focused == FocusedElement::MenuBar {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                app.menu_next();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                app.menu_previous();
            }
            KeyCode::Enter => {
                app.menu_select();
            }
            KeyCode::Tab | KeyCode::BackTab => {
                app.toggle_focus();
            }
            _ => {}
        }
        return Ok(());
    }

    match key.code {
        KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if app.settings_selected < 7 {
                app.settings_selected += 1;
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if app.settings_selected > 0 {
                app.settings_selected -= 1;
            }
        }
        KeyCode::Enter => {
            match app.settings_selected {
                1 => {
                    app.settings.audio_quality = match app.settings.audio_quality {
                        config::AudioQuality::Low96k => config::AudioQuality::High320k,
                        config::AudioQuality::High320k => config::AudioQuality::Lossless,
                        config::AudioQuality::Lossless => config::AudioQuality::HiResLossless,
                        config::AudioQuality::HiResLossless => config::AudioQuality::Low96k,
                    };
                    app.settings.save()?;
                }
                2 => {
                    app.settings.video_quality = match app.settings.video_quality {
                        config::VideoQuality::Low360p => config::VideoQuality::Medium480p,
                        config::VideoQuality::Medium480p => config::VideoQuality::High720p,
                        config::VideoQuality::High720p => config::VideoQuality::Full1080p,
                        config::VideoQuality::Full1080p => config::VideoQuality::Low360p,
                    };
                    app.settings.save()?;
                }
                3 => {
                    app.settings.embed_cover = !app.settings.embed_cover;
                    app.settings.save()?;
                }
                4 => {
                    app.settings.save_cover_file = !app.settings.save_cover_file;
                    app.settings.save()?;
                }
                5 => {
                    app.settings.embed_lyrics = !app.settings.embed_lyrics;
                    app.settings.save()?;
                }
                6 => {
                    app.settings.skip_existing = !app.settings.skip_existing;
                    app.settings.save()?;
                }
                7 => {
                    app.settings.extract_flac = !app.settings.extract_flac;
                    app.settings.save()?;
                }
                _ => {}
            }
        }
        KeyCode::Tab | KeyCode::BackTab => {
            app.toggle_focus();
        }
        _ => {}
    }
    Ok(())
}

/// Handles keyboard input for the Album View screen.
///
/// Supports downloading individual tracks or the entire album.
async fn handle_album_view_keys(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    use tui::FocusedElement;

    if app.focused == FocusedElement::MenuBar {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                app.menu_next();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                app.menu_previous();
            }
            KeyCode::Enter => {
                app.menu_select();
            }
            KeyCode::Tab | KeyCode::BackTab => {
                app.toggle_focus();
            }
            _ => {}
        }
        return Ok(());
    }

    match key.code {
        KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_previous();
        }
        KeyCode::Enter | KeyCode::Char('d') => {
            if let Some((album, tracks)) = &app.current_album {
                if app.selected_index < tracks.len() {
                    let track = tracks[app.selected_index].clone();
                    let album_title = album.title.clone();
                    let album_artist = album.artist_name();
                    let year = album.year();

                    let manager = app.hifi_download_manager.clone();
                    let event_tx = app.download_event_tx.clone();
                    let track_id = track.id;
                    let track_id_str = track.id.to_string();

                    app.downloads.push(download::DownloadItem {
                        id: track_id_str.clone(),
                        title: track.title.clone(),
                        artist: track.artist_name(),
                        status: download::DownloadStatus::Pending,
                        output_path: None,
                    });

                    tokio::spawn(async move {
                        if let Err(e) = manager
                            .download_track(track_id, Some((&album_title, &album_artist, year)), None, event_tx.clone())
                            .await {
                            if let Some(tx) = event_tx {
                                let _ = tx.send(download::DownloadEvent::StatusChange {
                                    id: track_id_str,
                                    status: download::DownloadStatus::Failed(e.to_string()),
                                }).await;
                            }
                        }
                    });

                    app.status_message = Some("Download started!".to_string());
                }
            }
        }
        KeyCode::Char('a') => {
            if let Some((album, tracks)) = &app.current_album {
                let manager = app.hifi_download_manager.clone();
                let album_title = album.title.clone();
                let album_artist = album.artist_name();
                let year = album.year();

                for track in tracks.clone() {
                    let track_id_str = track.id.to_string();
                    app.downloads.push(download::DownloadItem {
                        id: track_id_str.clone(),
                        title: track.title.clone(),
                        artist: track.artist_name(),
                        status: download::DownloadStatus::Pending,
                        output_path: None,
                    });

                    let manager = manager.clone();
                    let album_title = album_title.clone();
                    let album_artist = album_artist.clone();
                    let event_tx = app.download_event_tx.clone();
                    let track_id = track.id;

                    tokio::spawn(async move {
                        if let Err(e) = manager
                            .download_track(track_id, Some((&album_title, &album_artist, year)), None, event_tx.clone())
                            .await {
                            if let Some(tx) = event_tx {
                                let _ = tx.send(download::DownloadEvent::StatusChange {
                                    id: track_id_str,
                                    status: download::DownloadStatus::Failed(e.to_string()),
                                }).await;
                            }
                        }
                    });
                }

                app.status_message = Some("Album download started!".to_string());
            }
        }
        KeyCode::Tab | KeyCode::BackTab => {
            app.toggle_focus();
        }
        _ => {}
    }
    Ok(())
}

/// Handles keyboard input for the Artist View screen.
///
/// Supports viewing individual albums or downloading the artist's entire discography.
async fn handle_artist_view_keys(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    use tui::FocusedElement;

    if app.focused == FocusedElement::MenuBar {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                app.menu_next();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                app.menu_previous();
            }
            KeyCode::Enter => {
                app.menu_select();
            }
            KeyCode::Tab | KeyCode::BackTab => {
                app.toggle_focus();
            }
            _ => {}
        }
        return Ok(());
    }

    match key.code {
        KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_previous();
        }
        KeyCode::Enter | KeyCode::Char('v') => {
            if let Some((_, albums)) = &app.current_artist {
                if app.selected_index < albums.len() {
                    let album_id = albums[app.selected_index].id;
                    if let Err(e) = app.view_album(album_id).await {
                        app.error_message = Some(e.to_string());
                    }
                }
            }
        }
        KeyCode::Char('a') => {
            if let Some((_, albums)) = &app.current_artist {
                let hifi_client = app.hifi_client.clone();
                let manager = app.hifi_download_manager.clone();

                for album in albums.clone() {
                    let album_response = {
                        let mut client = hifi_client.lock().await;
                        match client.get_album(album.id).await {
                            Ok(resp) => resp,
                            Err(e) => {
                                app.error_message = Some(format!("Failed to get album: {}", e));
                                continue;
                            }
                        }
                    };

                    if let Some(tracks) = album_response.tracks {
                        for track in tracks {
                            let track_id_str = track.id.to_string();
                            app.downloads.push(download::DownloadItem {
                                id: track_id_str.clone(),
                                title: track.title.clone(),
                                artist: track.artists.as_ref()
                                    .and_then(|a| a.first())
                                    .map(|a| a.name.clone())
                                    .unwrap_or_default(),
                                status: download::DownloadStatus::Pending,
                                output_path: None,
                            });

                            let manager = manager.clone();
                            let album_title = album.title.clone();
                            let album_artist = album.artist_name();
                            let year = album.year();
                            let event_tx = app.download_event_tx.clone();
                            let track_id = track.id;

                            tokio::spawn(async move {
                                if let Err(e) = manager
                                    .download_track(track_id, Some((&album_title, &album_artist, year)), None, event_tx.clone())
                                    .await {
                                    if let Some(tx) = event_tx {
                                        let _ = tx.send(download::DownloadEvent::StatusChange {
                                            id: track_id_str,
                                            status: download::DownloadStatus::Failed(e.to_string()),
                                        }).await;
                                    }
                                }
                            });
                        }
                    }
                }

                app.status_message = Some("Artist discography download started!".to_string());
            }
        }
        KeyCode::Tab | KeyCode::BackTab => {
            app.toggle_focus();
        }
        _ => {}
    }
    Ok(())
}
