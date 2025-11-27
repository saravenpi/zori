use std::path::PathBuf;
use sanitize_filename::sanitize;

pub struct PathFormatter;

impl PathFormatter {
    pub fn format_album_path(
        template: &str,
        album_artist: &str,
        album_title: &str,
        track_title: &str,
        artist_name: &str,
        track_num: u32,
        disc_num: u32,
        album_year: Option<i32>,
        isrc: Option<&str>,
        quality: &str,
        explicit: bool,
    ) -> PathBuf {
        let explicit_str = if explicit { " (Explicit)" } else { "" };
        let disc_prefix = if disc_num > 1 {
            format!("{}-", disc_num)
        } else {
            String::new()
        };

        let formatted = template
            .replace("{album_artist}", &sanitize(album_artist))
            .replace("{album_title}", &sanitize(album_title))
            .replace("{track_title}", &sanitize(track_title))
            .replace("{artist_name}", &sanitize(artist_name))
            .replace("{track_num}", &format!("{:02}", track_num))
            .replace("{disc_num}", &disc_prefix)
            .replace("{album_year}", &album_year.map(|y| y.to_string()).unwrap_or_default())
            .replace("{isrc}", &isrc.unwrap_or("").to_string())
            .replace("{quality}", quality)
            .replace("{explicit}", explicit_str);

        PathBuf::from(formatted)
    }

    pub fn format_playlist_path(
        template: &str,
        playlist_name: &str,
        track_title: &str,
        artist_name: &str,
        position: u32,
    ) -> PathBuf {
        let formatted = template
            .replace("{playlist_name}", &sanitize(playlist_name))
            .replace("{track_title}", &sanitize(track_title))
            .replace("{artist_name}", &sanitize(artist_name))
            .replace("{position}", &format!("{:03}", position));

        PathBuf::from(formatted)
    }

    pub fn format_track_path(
        template: &str,
        track_title: &str,
        artist_name: &str,
        quality: &str,
        explicit: bool,
    ) -> PathBuf {
        let explicit_str = if explicit { " (Explicit)" } else { "" };

        let formatted = template
            .replace("{track_title}", &sanitize(track_title))
            .replace("{artist_name}", &sanitize(artist_name))
            .replace("{quality}", quality)
            .replace("{explicit}", explicit_str);

        PathBuf::from(formatted)
    }

    pub fn get_extension(codec: &str) -> &'static str {
        match codec.to_lowercase().as_str() {
            "flac" => "flac",
            "alac" => "m4a",
            "aac" | "mp4a" | "mp4a.40.2" | "mp4a.40.5" => "m4a",
            "mqa" => "flac",
            "eac3" | "ac3" | "ec3" => "m4a",
            "mp3" => "mp3",
            _ => "m4a",
        }
    }
}
