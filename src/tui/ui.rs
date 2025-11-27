use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph},
    Frame,
};

use super::app::{App, FocusedElement, Screen};
use crate::download::DownloadStatus;

const PRIMARY_COLOR: Color = Color::Rgb(138, 180, 248);
const SECONDARY_COLOR: Color = Color::Rgb(187, 134, 252);
const SUCCESS_COLOR: Color = Color::Rgb(129, 199, 132);
const ERROR_COLOR: Color = Color::Rgb(244, 67, 54);
const WARNING_COLOR: Color = Color::Rgb(255, 183, 77);
const DIM_COLOR: Color = Color::Rgb(117, 117, 117);
const BG_DARK: Color = Color::Reset;
const BG_SIDEBAR: Color = Color::Reset;
const ACCENT_COLOR: Color = Color::Rgb(0, 188, 212);

/// Main render function that orchestrates the entire UI layout.
///
/// Renders the sidebar, main content area, download progress (if active), and footer.
pub fn render(frame: &mut Frame, app: &App) {
    let main_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(24), Constraint::Min(0)])
        .split(frame.area());

    render_sidebar(frame, app, main_layout[0]);

    let right_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(if has_active_download(app) { 4 } else { 0 }),
            Constraint::Length(2),
        ])
        .split(main_layout[1]);

    render_main_content(frame, app, right_layout[0]);

    if has_active_download(app) {
        render_now_downloading(frame, app, right_layout[1]);
    }

    render_footer(frame, app, right_layout[2]);
}

/// Checks if there are any active downloads (downloading or processing).
fn has_active_download(app: &App) -> bool {
    app.downloads.iter().any(|d| {
        matches!(
            d.status,
            DownloadStatus::Downloading { .. } | DownloadStatus::Processing
        )
    })
}

/// Returns the first active download item if any.
fn get_active_download(app: &App) -> Option<&crate::download::DownloadItem> {
    app.downloads.iter().find(|d| {
        matches!(
            d.status,
            DownloadStatus::Downloading { .. } | DownloadStatus::Processing
        )
    })
}

/// Renders the left sidebar with logo, menu, and download statistics.
fn render_sidebar(frame: &mut Frame, app: &App, area: Rect) {
    let sidebar_block = Block::default()
        .borders(Borders::RIGHT)
        .border_style(Style::default().fg(DIM_COLOR))
        .style(Style::default().bg(BG_SIDEBAR));

    frame.render_widget(sidebar_block, area);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(6),
        ])
        .margin(1)
        .split(area);

    let logo = Paragraph::new(vec![
        Line::from(Span::styled(
            "  ♪ ZORI",
            Style::default().fg(PRIMARY_COLOR).bold(),
        )),
        Line::from(Span::styled(
            "  Media Downloader",
            Style::default().fg(DIM_COLOR),
        )),
    ]);
    frame.render_widget(logo, inner[0]);

    let menu_items = App::menu_items();
    let menu_list: Vec<ListItem> = menu_items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let icon = match i {
                0 => "⌂ ",
                1 => "◎ ",
                2 => "↓ ",
                3 => "⚙ ",
                _ => "  ",
            };

            let is_selected = i == app.menu_selected;
            let is_focused = app.focused == FocusedElement::MenuBar;

            let style = if is_selected && is_focused {
                Style::default()
                    .fg(Color::Black)
                    .bg(PRIMARY_COLOR)
                    .bold()
            } else if is_selected {
                Style::default().fg(PRIMARY_COLOR).bold()
            } else {
                Style::default().fg(Color::White)
            };

            let content = format!(" {}{}", icon, item);
            ListItem::new(Line::from(Span::styled(content, style)))
        })
        .collect();

    let menu = List::new(menu_list);
    frame.render_widget(menu, inner[2]);

    let stats = get_download_stats(app);
    let stats_widget = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  ", Style::default().fg(SUCCESS_COLOR)),
            Span::styled(
                format!("{} done", stats.0),
                Style::default().fg(DIM_COLOR),
            ),
        ]),
        Line::from(vec![
            Span::styled("  ", Style::default().fg(WARNING_COLOR)),
            Span::styled(
                format!("{} pending", stats.1),
                Style::default().fg(DIM_COLOR),
            ),
        ]),
        Line::from(vec![
            Span::styled("  ", Style::default().fg(ERROR_COLOR)),
            Span::styled(
                format!("{} failed", stats.2),
                Style::default().fg(DIM_COLOR),
            ),
        ]),
    ]);
    frame.render_widget(stats_widget, inner[3]);
}

/// Calculates download statistics (completed, pending, failed).
///
/// # Returns
/// A tuple of (completed_count, pending_count, failed_count).
fn get_download_stats(app: &App) -> (usize, usize, usize) {
    let completed = app
        .downloads
        .iter()
        .filter(|d| matches!(d.status, DownloadStatus::Completed))
        .count();
    let pending = app
        .downloads
        .iter()
        .filter(|d| {
            matches!(
                d.status,
                DownloadStatus::Pending | DownloadStatus::Downloading { .. } | DownloadStatus::Processing
            )
        })
        .count();
    let failed = app
        .downloads
        .iter()
        .filter(|d| matches!(d.status, DownloadStatus::Failed(_)))
        .count();
    (completed, pending, failed)
}

/// Dispatches rendering to the appropriate screen handler based on current screen.
fn render_main_content(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default().style(Style::default().bg(BG_DARK));
    frame.render_widget(block, area);

    match app.screen {
        Screen::Home => render_home_screen(frame, app, area),
        Screen::Search => render_search_screen(frame, app, area),
        Screen::SearchResults => render_search_results_screen(frame, app, area),
        Screen::Downloads => render_downloads_screen(frame, app, area),
        Screen::Settings => render_settings_screen(frame, app, area),
        Screen::AlbumView => render_album_view(frame, app, area),
        Screen::ArtistView => render_artist_view(frame, app, area),
    }
}

/// Renders the currently active download with progress bar.
fn render_now_downloading(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(DIM_COLOR))
        .style(Style::default().bg(BG_DARK));

    frame.render_widget(block.clone(), area);

    if let Some(download) = get_active_download(app) {
        let inner = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Length(2)])
            .margin(1)
            .horizontal_margin(2)
            .split(area);

        let status_icon = match &download.status {
            DownloadStatus::Downloading { .. } => "󰇚",
            DownloadStatus::Processing => "󰓦",
            _ => "",
        };

        let title_line = Line::from(vec![
            Span::styled(
                format!("{} ", status_icon),
                Style::default().fg(ACCENT_COLOR),
            ),
            Span::styled(&download.title, Style::default().fg(Color::White).bold()),
            Span::styled(" - ", Style::default().fg(DIM_COLOR)),
            Span::styled(&download.artist, Style::default().fg(DIM_COLOR)),
        ]);

        frame.render_widget(Paragraph::new(title_line), inner[0]);

        let progress = match &download.status {
            DownloadStatus::Downloading { progress } => *progress,
            DownloadStatus::Processing => 1.0,
            _ => 0.0,
        };

        let label = match &download.status {
            DownloadStatus::Downloading { progress } => format!("{}%", (progress * 100.0) as u8),
            DownloadStatus::Processing => "Processing...".to_string(),
            _ => String::new(),
        };

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(ACCENT_COLOR).bg(BG_SIDEBAR))
            .ratio(progress as f64)
            .label(Span::styled(label, Style::default().fg(Color::White)));

        frame.render_widget(gauge, inner[1]);
    }
}

/// Renders the footer with help text, status messages, and errors.
fn render_footer(frame: &mut Frame, app: &App, area: Rect) {
    let help_text = match app.screen {
        Screen::Home => "Tab: Navigate  Enter: Select  q: Quit",
        Screen::Search => "Enter: Search/Download  Esc: Back  Tab: Navigate",
        Screen::SearchResults => "Enter: Download  v: View  Esc: Back  j/k: Navigate",
        Screen::Downloads => "Esc: Back  j/k: Navigate  c: Clear completed",
        Screen::Settings => "Enter: Toggle  Esc: Back  j/k: Navigate",
        Screen::AlbumView => "Enter: Download  a: Download all  Esc: Back",
        Screen::ArtistView => "Enter: View album  a: Download all  Esc: Back",
    };

    let status = app
        .status_message
        .as_ref()
        .map(|s| format!("  {}  ", s))
        .unwrap_or_default();

    let error = app
        .error_message
        .as_ref()
        .map(|e| format!("  {}  ", e))
        .unwrap_or_default();

    let footer_line = Line::from(vec![
        Span::styled(format!(" {} ", help_text), Style::default().fg(DIM_COLOR)),
        if !status.is_empty() {
            Span::styled(status, Style::default().fg(SUCCESS_COLOR))
        } else {
            Span::raw("")
        },
        if !error.is_empty() {
            Span::styled(error, Style::default().fg(ERROR_COLOR))
        } else {
            Span::raw("")
        },
    ]);

    let footer = Paragraph::new(footer_line).style(Style::default().bg(BG_SIDEBAR));
    frame.render_widget(footer, area);
}

/// Renders the Home screen with welcome message and quick tips.
fn render_home_screen(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(10), Constraint::Min(0)])
        .margin(2)
        .split(area);

    let welcome_text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Welcome to Zori!",
            Style::default().fg(PRIMARY_COLOR).bold().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(" ", Style::default().fg(SUCCESS_COLOR)),
            Span::styled(
                " No login required - using HIFI API",
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(" ", Style::default().fg(SECONDARY_COLOR)),
            Span::styled(" Quality: ", Style::default().fg(DIM_COLOR)),
            Span::styled(
                app.settings.audio_quality.display_name(),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("󰉋 ", Style::default().fg(WARNING_COLOR)),
            Span::styled(" Path: ", Style::default().fg(DIM_COLOR)),
            Span::styled(
                app.settings.download_path.display().to_string(),
                Style::default().fg(Color::White),
            ),
        ]),
    ];

    let welcome = Paragraph::new(welcome_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(DIM_COLOR))
            .title(Span::styled(" Home ", Style::default().fg(PRIMARY_COLOR))),
    );

    frame.render_widget(welcome, chunks[0]);

    let tip_text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Quick Tips:",
            Style::default().fg(SECONDARY_COLOR).bold(),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  ", Style::default().fg(PRIMARY_COLOR)),
            Span::raw(" Press "),
            Span::styled("Tab", Style::default().fg(ACCENT_COLOR)),
            Span::raw(" to navigate between sidebar and content"),
        ]),
        Line::from(vec![
            Span::styled("  󰍉", Style::default().fg(PRIMARY_COLOR)),
            Span::raw(" Use "),
            Span::styled("Search", Style::default().fg(ACCENT_COLOR)),
            Span::raw(" for Tidal or paste SoundCloud URLs"),
        ]),
        Line::from(vec![
            Span::styled("  󰇚", Style::default().fg(PRIMARY_COLOR)),
            Span::raw(" Check "),
            Span::styled("Downloads", Style::default().fg(ACCENT_COLOR)),
            Span::raw(" to monitor progress"),
        ]),
    ];

    let tips = Paragraph::new(tip_text);
    frame.render_widget(tips, chunks[1]);
}

/// Renders the Search screen with input field and platform information.
fn render_search_screen(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .margin(2)
        .split(area);

    let input_focused = app.focused == FocusedElement::SearchInput;
    let border_color = if app.is_loading {
        ACCENT_COLOR
    } else if input_focused {
        PRIMARY_COLOR
    } else {
        DIM_COLOR
    };

    let title = if app.is_loading {
        let spinner = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        let spinner_char = spinner[app.loading_tick % spinner.len()];

        use crate::api::SoundCloudClient;
        let platform = if SoundCloudClient::is_youtube_url(&app.search_input) {
            "YouTube"
        } else if SoundCloudClient::is_instagram_url(&app.search_input) {
            "Instagram"
        } else if SoundCloudClient::is_soundcloud_url(&app.search_input) {
            "SoundCloud"
        } else {
            "Tidal"
        };

        format!(" {} Searching {}... ", spinner_char, platform)
    } else if input_focused {
        " ◎ Search (typing) ".to_string()
    } else {
        " ◎ Search ".to_string()
    };

    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .title(Span::styled(title, Style::default().fg(border_color)));

    let input_text = if input_focused && !app.is_loading {
        let (before, after) = app.search_input.split_at(app.search_cursor_pos);
        format!("{}▌{}", before, after)
    } else {
        app.search_input.clone()
    };
    let input = Paragraph::new(input_text)
        .style(Style::default().fg(Color::White))
        .block(input_block);

    frame.render_widget(input, chunks[0]);

    let help_text = if app.is_loading {
        use crate::api::SoundCloudClient;
        let platform = if SoundCloudClient::is_youtube_url(&app.search_input) {
            "YouTube"
        } else if SoundCloudClient::is_instagram_url(&app.search_input) {
            "Instagram"
        } else if SoundCloudClient::is_soundcloud_url(&app.search_input) {
            "SoundCloud"
        } else {
            "Tidal"
        };

        vec![
            Line::from(""),
            Line::from(""),
            Line::from(Span::styled(
                format!("Searching {}...", platform),
                Style::default().fg(ACCENT_COLOR).bold(),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press ESC to cancel",
                Style::default().fg(DIM_COLOR),
            )),
        ]
    } else {
        vec![
            Line::from(""),
            Line::from(Span::styled(
                "Search Tidal or paste YouTube/Instagram/SoundCloud URL",
                Style::default().fg(Color::White).bold(),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled("  ♪ ", Style::default().fg(PRIMARY_COLOR)),
                Span::styled("Tidal: ", Style::default().fg(PRIMARY_COLOR).bold()),
                Span::raw("Enter artist, album, or track name"),
            ]),
            Line::from(vec![
                Span::styled("  󰗃 ", Style::default().fg(Color::Red)),
                Span::styled("YouTube: ", Style::default().fg(Color::Red).bold()),
                Span::raw("Paste video URL"),
            ]),
            Line::from(vec![
                Span::styled("  󰋾 ", Style::default().fg(Color::Magenta)),
                Span::styled("Instagram: ", Style::default().fg(Color::Magenta).bold()),
                Span::raw("Paste reel/post URL"),
            ]),
            Line::from(vec![
                Span::styled("  󰓁 ", Style::default().fg(SECONDARY_COLOR)),
                Span::styled("SoundCloud: ", Style::default().fg(SECONDARY_COLOR).bold()),
                Span::raw("Paste track URL"),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                "  Examples:",
                Style::default().fg(DIM_COLOR),
            )),
            Line::from(Span::styled(
                "    youtube.com/watch?v=...",
                Style::default().fg(Color::Red),
            )),
            Line::from(Span::styled(
                "    instagram.com/reel/...",
                Style::default().fg(Color::Magenta),
            )),
            Line::from(Span::styled(
                "    soundcloud.com/artist/track-name",
                Style::default().fg(SECONDARY_COLOR),
            )),
        ]
    };

    let help = Paragraph::new(help_text).alignment(Alignment::Center);
    frame.render_widget(help, chunks[1]);
}

/// Renders the Search Results screen with list of tracks, albums, and artists.
fn render_search_results_screen(frame: &mut Frame, app: &App, area: Rect) {
    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0)])
        .margin(1)
        .split(area);

    let title = format!(
        "  Search Results ({}) - \"{}\" ",
        app.search_results.len(),
        truncate_string(&app.search_input, 20)
    );

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DIM_COLOR))
        .title(Span::styled(title, Style::default().fg(PRIMARY_COLOR)));

    if app.search_results.is_empty() {
        let empty = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No results found",
                Style::default().fg(DIM_COLOR),
            )),
            Line::from(""),
            Line::from("Try a different search term"),
        ])
        .block(block)
        .alignment(Alignment::Center);
        frame.render_widget(empty, inner[0]);
        return;
    }

    let items: Vec<ListItem> = app
        .search_results
        .iter()
        .enumerate()
        .map(|(i, result)| {
            let is_selected = i == app.selected_index;

            let icon = match result {
                super::app::SearchResultItem::Track(_) => ("♪", ACCENT_COLOR),
                super::app::SearchResultItem::Album(_) => ("󰀥", SECONDARY_COLOR),
                super::app::SearchResultItem::Artist(_) => ("", WARNING_COLOR),
            };

            let title = result.title();
            let subtitle = result.subtitle();

            let (title_style, subtitle_style) = if is_selected {
                (
                    Style::default().fg(PRIMARY_COLOR).bold(),
                    Style::default().fg(DIM_COLOR),
                )
            } else {
                (
                    Style::default().fg(Color::White),
                    Style::default().fg(DIM_COLOR),
                )
            };

            let icon_style = Style::default().fg(icon.1);
            let prefix = if is_selected { "▸ " } else { "  " };

            let line = Line::from(vec![
                Span::styled(prefix, Style::default().fg(PRIMARY_COLOR)),
                Span::styled(format!("{} ", icon.0), icon_style),
                Span::styled(title, title_style),
                Span::styled(format!("  {}", subtitle), subtitle_style),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, inner[0]);
}

/// Renders the Downloads screen with all download items and their statuses.
fn render_downloads_screen(frame: &mut Frame, app: &App, area: Rect) {
    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0)])
        .margin(1)
        .split(area);

    let stats = get_download_stats(app);
    let title = format!(
        " 󰇚 Downloads  {} done  {} pending ",
        stats.0, stats.1
    );

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DIM_COLOR))
        .title(Span::styled(title, Style::default().fg(PRIMARY_COLOR)));

    if app.downloads.is_empty() {
        let empty = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No downloads yet",
                Style::default().fg(DIM_COLOR),
            )),
            Line::from(""),
            Line::from("Search for music and press Enter to download"),
        ])
        .block(block)
        .alignment(Alignment::Center);
        frame.render_widget(empty, inner[0]);
        return;
    }

    let items: Vec<ListItem> = app
        .downloads
        .iter()
        .enumerate()
        .map(|(i, download)| {
            let is_selected = i == app.selected_index;

            let (status_icon, status_color) = match &download.status {
                DownloadStatus::Pending => ("󰦖", DIM_COLOR),
                DownloadStatus::Downloading { .. } => ("󰇚", ACCENT_COLOR),
                DownloadStatus::Processing => ("󰓦", WARNING_COLOR),
                DownloadStatus::Completed => ("", SUCCESS_COLOR),
                DownloadStatus::Failed(_) => ("", ERROR_COLOR),
                DownloadStatus::Skipped => ("󰜺", DIM_COLOR),
            };

            let (platform_icon, platform_color) = if download.id.starts_with("yt_") {
                ("󰗃", Color::Red)
            } else if download.id.starts_with("ig_") {
                ("󰋾", Color::Magenta)
            } else if download.id.starts_with("sc_") {
                ("󰓁", SECONDARY_COLOR)
            } else {
                ("♪", PRIMARY_COLOR)
            };

            let status_text = match &download.status {
                DownloadStatus::Pending => "Pending".to_string(),
                DownloadStatus::Downloading { progress } => format!("{}%", (progress * 100.0) as u8),
                DownloadStatus::Processing => "Processing".to_string(),
                DownloadStatus::Completed => "Done".to_string(),
                DownloadStatus::Failed(e) => truncate_string(e, 20),
                DownloadStatus::Skipped => "Skipped".to_string(),
            };

            let (title_style, artist_style) = if is_selected {
                (
                    Style::default().fg(PRIMARY_COLOR).bold(),
                    Style::default().fg(DIM_COLOR),
                )
            } else {
                (
                    Style::default().fg(Color::White),
                    Style::default().fg(DIM_COLOR),
                )
            };

            let prefix = if is_selected { "▸" } else { " " };

            let line = Line::from(vec![
                Span::styled(prefix, Style::default().fg(PRIMARY_COLOR)),
                Span::styled(format!(" {} ", platform_icon), Style::default().fg(platform_color)),
                Span::styled(format!("{} ", status_icon), Style::default().fg(status_color)),
                Span::styled(&download.title, title_style),
                Span::styled(format!(" - {}", download.artist), artist_style),
                Span::styled(format!("  [{}]", status_text), Style::default().fg(status_color)),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, inner[0]);
}

/// Renders the Settings screen with configurable options.
fn render_settings_screen(frame: &mut Frame, app: &App, area: Rect) {
    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0)])
        .margin(1)
        .split(area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DIM_COLOR))
        .title(Span::styled(
            "  Settings ",
            Style::default().fg(PRIMARY_COLOR),
        ));

    let settings = vec![
        ("", "GENERAL", "".to_string()),
        ("󰉋", "  Download Path", app.settings.download_path.display().to_string()),
        ("󰜺", "  Skip Existing", if app.settings.skip_existing { "Yes" } else { "No" }.to_string()),
        ("", "", "".to_string()),
        ("", "TIDAL", "".to_string()),
        ("󰎆", "  Tidal Audio Quality", app.settings.audio_quality.display_name().to_string()),
        ("󰕧", "  Tidal Video Quality", app.settings.video_quality.display_name().to_string()),
        ("󰈔", "  Tidal Extract FLAC", if app.settings.extract_flac { "Yes" } else { "No" }.to_string()),
        ("", "", "".to_string()),
        ("", "METADATA", "".to_string()),
        ("󰋩", "  Embed Cover", if app.settings.embed_cover { "Yes" } else { "No" }.to_string()),
        ("󰉍", "  Save Cover File", if app.settings.save_cover_file { "Yes" } else { "No" }.to_string()),
        ("󰎈", "  Embed Lyrics", if app.settings.embed_lyrics { "Yes" } else { "No" }.to_string()),
    ];

    let items: Vec<ListItem> = settings
        .iter()
        .enumerate()
        .map(|(i, (icon, name, value))| {
            let is_selected = i == app.settings_selected;
            let is_category = !name.starts_with("  ") && !name.is_empty();
            let is_empty = name.is_empty();

            if is_category {
                let line = Line::from(vec![
                    Span::styled(
                        format!(" {}", icon),
                        Style::default().fg(ACCENT_COLOR).bold(),
                    ),
                    Span::styled(*name, Style::default().fg(ACCENT_COLOR).bold()),
                ]);
                return ListItem::new(line);
            }

            if is_empty {
                return ListItem::new(Line::from(""));
            }

            let style = if is_selected {
                Style::default().fg(Color::White).bg(PRIMARY_COLOR).bold()
            } else {
                Style::default().fg(Color::White)
            };

            let line = Line::from(vec![
                Span::styled(
                    format!(" {}", icon),
                    if is_selected {
                        Style::default().fg(Color::White).bg(PRIMARY_COLOR)
                    } else {
                        Style::default().fg(SECONDARY_COLOR)
                    },
                ),
                Span::styled(*name, style),
                Span::styled(
                    format!(": {}", value),
                    if is_selected {
                        Style::default().fg(Color::White).bg(PRIMARY_COLOR)
                    } else {
                        Style::default().fg(DIM_COLOR)
                    },
                ),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, inner[0]);
}

/// Renders the Album View screen with album details and track list.
fn render_album_view(frame: &mut Frame, app: &App, area: Rect) {
    let (album, tracks) = match &app.current_album {
        Some(data) => data,
        None => return,
    };

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(6), Constraint::Min(0)])
        .margin(1)
        .split(area);

    let header_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DIM_COLOR))
        .title(Span::styled(
            format!(" 󰀥 {} ", album.title),
            Style::default().fg(PRIMARY_COLOR),
        ));

    let artist_name = album.artist_name();
    let year = album.year().map(|y| y.to_string()).unwrap_or_else(|| "Unknown".to_string());

    let header_text = vec![
        Line::from(vec![
            Span::styled(" ", Style::default().fg(WARNING_COLOR)),
            Span::styled(" Artist: ", Style::default().fg(DIM_COLOR)),
            Span::styled(artist_name, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("󰀥 ", Style::default().fg(SECONDARY_COLOR)),
            Span::styled(" Tracks: ", Style::default().fg(DIM_COLOR)),
            Span::styled(
                format!("{}", album.number_of_tracks.unwrap_or(0)),
                Style::default().fg(Color::White),
            ),
            Span::styled("  Year: ", Style::default().fg(DIM_COLOR)),
            Span::styled(year, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  ", Style::default().fg(SUCCESS_COLOR)),
            Span::styled(" Press ", Style::default().fg(DIM_COLOR)),
            Span::styled("a", Style::default().fg(ACCENT_COLOR)),
            Span::styled(" to download all tracks", Style::default().fg(DIM_COLOR)),
        ]),
    ];

    let header = Paragraph::new(header_text).block(header_block);
    frame.render_widget(header, inner[0]);

    let tracks_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DIM_COLOR))
        .title(Span::styled(" Tracks ", Style::default().fg(SECONDARY_COLOR)));

    let items: Vec<ListItem> = tracks
        .iter()
        .enumerate()
        .map(|(i, track)| {
            let is_selected = i == app.selected_index;
            let duration = format!("{}:{:02}", track.duration / 60, track.duration % 60);

            let style = if is_selected {
                Style::default().fg(Color::White).bg(PRIMARY_COLOR).bold()
            } else {
                Style::default().fg(Color::White)
            };

            let line = Line::from(vec![
                Span::styled(
                    " ♪ ",
                    if is_selected {
                        Style::default().fg(Color::White).bg(PRIMARY_COLOR)
                    } else {
                        Style::default().fg(ACCENT_COLOR)
                    },
                ),
                Span::styled(
                    format!("{:02}. ", track.track_number),
                    if is_selected {
                        Style::default().fg(Color::White).bg(PRIMARY_COLOR)
                    } else {
                        Style::default().fg(DIM_COLOR)
                    },
                ),
                Span::styled(&track.title, style),
                Span::styled(
                    format!("  [{}]", duration),
                    if is_selected {
                        Style::default().fg(Color::White).bg(PRIMARY_COLOR)
                    } else {
                        Style::default().fg(DIM_COLOR)
                    },
                ),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(tracks_block);
    frame.render_widget(list, inner[1]);
}

/// Renders the Artist View screen with artist details and album list.
fn render_artist_view(frame: &mut Frame, app: &App, area: Rect) {
    let (artist, albums) = match &app.current_artist {
        Some(data) => data,
        None => return,
    };

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(0)])
        .margin(1)
        .split(area);

    let header_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DIM_COLOR))
        .title(Span::styled(
            format!("  {} ", artist.name),
            Style::default().fg(PRIMARY_COLOR),
        ));

    let header_text = vec![
        Line::from(vec![
            Span::styled("󰀥 ", Style::default().fg(SECONDARY_COLOR)),
            Span::styled(" Albums: ", Style::default().fg(DIM_COLOR)),
            Span::styled(format!("{}", albums.len()), Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  ", Style::default().fg(SUCCESS_COLOR)),
            Span::styled(" Press ", Style::default().fg(DIM_COLOR)),
            Span::styled("a", Style::default().fg(ACCENT_COLOR)),
            Span::styled(" to download all albums", Style::default().fg(DIM_COLOR)),
        ]),
    ];

    let header = Paragraph::new(header_text).block(header_block);
    frame.render_widget(header, inner[0]);

    let albums_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(DIM_COLOR))
        .title(Span::styled(" Albums ", Style::default().fg(SECONDARY_COLOR)));

    let items: Vec<ListItem> = albums
        .iter()
        .enumerate()
        .map(|(i, album)| {
            let is_selected = i == app.selected_index;
            let year = album.year().map(|y| format!(" ({})", y)).unwrap_or_default();

            let style = if is_selected {
                Style::default().fg(Color::White).bg(PRIMARY_COLOR).bold()
            } else {
                Style::default().fg(Color::White)
            };

            let line = Line::from(vec![
                Span::styled(
                    " 󰀥 ",
                    if is_selected {
                        Style::default().fg(Color::White).bg(PRIMARY_COLOR)
                    } else {
                        Style::default().fg(SECONDARY_COLOR)
                    },
                ),
                Span::styled(&album.title, style),
                Span::styled(
                    year,
                    if is_selected {
                        Style::default().fg(Color::White).bg(PRIMARY_COLOR)
                    } else {
                        Style::default().fg(DIM_COLOR)
                    },
                ),
                Span::styled(
                    format!("  {} tracks", album.number_of_tracks.unwrap_or(0)),
                    if is_selected {
                        Style::default().fg(Color::White).bg(PRIMARY_COLOR)
                    } else {
                        Style::default().fg(DIM_COLOR)
                    },
                ),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(albums_block);
    frame.render_widget(list, inner[1]);
}

/// Truncates a string to the specified maximum length, adding "..." if truncated.
fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}
