# Zori

A media downloader with a beautiful Terminal User Interface (TUI) application.

Download music from multiple sources including Tidal and SoundCloud, all from one unified interface.

## Features

### Tidal Support
- Search for tracks, albums, and artists from Tidal
- Browse artist discographies and album tracklists
- Download tracks with high-quality audio (up to Hi-Res Lossless)
- Automatic metadata embedding (title, artist, album, track number, etc.)
- Cover art embedding and optional cover.jpg file export
- Lyrics embedding support
- Multiple quality options: Low (96k), High (320k), Lossless, Hi-Res Lossless
- Video download support with quality selection
- Smart file organization with customizable path formatting
- Skip existing files option
- FLAC extraction from MQA support

### SoundCloud Support
- Download tracks directly from SoundCloud URLs
- Automatic MP3 extraction at highest quality
- Metadata and thumbnail embedding
- Organized file structure (`SoundCloud/{Artist}/{Title}.mp3`)

### User Interface
- Beautiful terminal-based interface built with Ratatui
- Real-time download progress tracking
- Intuitive navigation with keyboard shortcuts
- Multiple screens: Home, Search, Search Results, Downloads, Settings, Album View, Artist View

## Requirements

### System Dependencies
- **yt-dlp**: Required for SoundCloud downloads
  ```bash
  # macOS
  brew install yt-dlp

  # Linux (Debian/Ubuntu)
  sudo apt install yt-dlp

  # Or via pip
  pip install yt-dlp
  ```

### Build Requirements
- Rust 1.70 or later
- Cargo

## Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/saravenpi/zori.git
   cd zori
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

3. Run the application:
   ```bash
   cargo run --release
   ```

## Usage

### Tidal Downloads

1. Launch the application
2. Navigate to the Search screen (press `s` or select via menu)
3. Enter your search query
4. Browse results and select what you want to download
5. Press `d` or `Enter` to download

### SoundCloud Downloads

1. Navigate to the Search screen
2. Paste a SoundCloud track URL (e.g., `https://soundcloud.com/artist/track`)
3. Press `Enter`
4. The download will start automatically and appear in the Downloads screen

### Keyboard Shortcuts

#### Global
- `Tab` / `Shift+Tab`: Navigate menu items
- `q` / `Esc`: Go back / Quit (from home screen)

#### Navigation
- `h` / `Left` / `k` / `Up`: Move up/left
- `l` / `Right` / `j` / `Down`: Move down/right
- `s`: Go to Search screen
- `d`: Go to Downloads screen

#### Search Screen
- Type to enter search query
- `Enter`: Execute search or start download (for URLs)
- `Esc`: Go back

#### Search Results
- `j` / `Down`: Select next item
- `k` / `Up`: Select previous item
- `d` / `Enter`: Download selected item
- `v`: View album/artist details
- `Esc`: Go back to search

#### Album/Artist View
- `j` / `Down`: Select next track/album
- `k` / `Up`: Select previous track/album
- `d` / `Enter`: Download selected track/album
- `a`: Download all tracks/albums
- `v`: View album details (artist view only)
- `Esc`: Go back

#### Downloads Screen
- `j` / `Down`: Select next download
- `k` / `Up`: Select previous download
- `c`: Clear completed downloads
- `Esc`: Go back

#### Settings Screen
- `j` / `Down`: Select next setting
- `k` / `Up`: Select previous setting
- `Enter`: Toggle/change setting
- `Esc`: Go back

## Configuration

Zori stores its configuration in:
- **macOS**: `~/Library/Application Support/zori/config.toml`
- **Linux**: `~/.config/zori/config.toml`
- **Windows**: `%APPDATA%\zori\config.toml`

### Configuration Options

```toml
# Download path
download_path = "/Users/username/Music"

# Audio quality: "Low96k", "High320k", "Lossless", "HiResLossless"
audio_quality = "Lossless"

# Video quality: "Low360p", "Medium480p", "High720p", "Full1080p"
video_quality = "High720p"

# Cover art size: 80, 160, 320, 640, 1280
cover_size = 1280

# Embed cover art in audio files
embed_cover = true

# Save cover.jpg file alongside tracks
save_cover_file = true

# Embed lyrics in audio files
embed_lyrics = true

# Skip files that already exist
skip_existing = true

# Extract FLAC from MQA files
extract_flac = true

# Path formatting templates
format_track = "{artist}/{title}"
format_album = "{album_artist}/{album}/{track_number:02} - {title}"
format_playlist = "{playlist}/{position:03} - {artist} - {title}"
```

### Path Formatting Variables

Available variables for path templates:
- `{artist}`: Track artist name
- `{title}`: Track title
- `{album}`: Album title
- `{album_artist}`: Album artist name
- `{track_number}`: Track number (use `:02` for zero-padding)
- `{volume_number}`: Disc/volume number
- `{year}`: Release year
- `{quality}`: Audio quality
- `{explicit}`: "Explicit" marker
- `{playlist}`: Playlist name
- `{position}`: Track position in playlist

## Download Organization

### Tidal Downloads
Files are organized according to your path formatting templates. By default:
```
Music/
├── Artist Name/
│   └── Album Name/
│       ├── 01 - Track Name.flac
│       ├── 02 - Track Name.flac
│       └── cover.jpg
```

### SoundCloud Downloads
Files are organized in a dedicated SoundCloud folder:
```
Music/
└── SoundCloud/
    └── Artist Name/
        └── Track Name.mp3
```

## Features in Detail

### Metadata Embedding
- Track title, artist, album artist
- Album title and year
- Track and disc numbers
- ISRC, UPC, copyright information
- Cover art (embedded and/or as separate file)
- Lyrics (if available and enabled)

### Download Progress
- Real-time progress tracking
- Status indicators: Pending, Downloading, Processing, Completed, Failed, Skipped
- Detailed error messages for failed downloads
- Batch download support

### Quality Options

#### Audio Quality
- **Low 96k**: 96 kbps AAC
- **High 320k**: 320 kbps AAC
- **Lossless**: CD-quality FLAC (16-bit/44.1kHz)
- **Hi-Res Lossless**: High-resolution FLAC (up to 24-bit/192kHz, MQA)

#### Video Quality
- **Low 360p**: 360p resolution
- **Medium 480p**: 480p resolution
- **High 720p**: 720p HD
- **Full 1080p**: 1080p Full HD

## Architecture

### API Modules
- **HiFi Client**: Interfaces with multiple Tidal API servers with automatic failover
- **SoundCloud Client**: Handles SoundCloud URL detection and track info retrieval

### Download Managers
- **HiFi Download Manager**: Manages Tidal downloads with retry logic and metadata writing
- **SoundCloud Download Manager**: Manages SoundCloud downloads via yt-dlp

### TUI Components
- **App**: Main application state and logic
- **UI**: Rendering components for each screen
- **Events**: Keyboard input handling

## License

AGPL-3.0

## Author

saravenpi

## Contributing

Contributions are welcome! Please feel free to submit issues and pull requests.
