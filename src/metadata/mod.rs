use anyhow::{anyhow, Result};
use lofty::config::WriteOptions;
use lofty::prelude::*;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{Accessor, ItemKey, Tag, TagExt, TagType};
use std::path::Path;

pub struct MetadataWriter;

impl MetadataWriter {
    pub fn write(
        path: &Path,
        title: &str,
        artist: &str,
        artists: &str,
        album: &str,
        album_artist: &str,
        track_number: u32,
        disc_number: u32,
        total_tracks: u32,
        total_discs: u32,
        year: Option<i32>,
        isrc: Option<&str>,
        _upc: Option<&str>,
        copyright: Option<&str>,
        cover_data: Option<&[u8]>,
        lyrics: Option<&str>,
    ) -> Result<()> {
        let mut tagged_file = lofty::read_from_path(path)?;

        let tag_type = match path.extension().and_then(|e| e.to_str()) {
            Some("flac") => TagType::VorbisComments,
            Some("mp3") => TagType::Id3v2,
            Some("m4a") | Some("mp4") => TagType::Mp4Ilst,
            _ => return Err(anyhow!("Unsupported file format")),
        };

        if tagged_file.tag(tag_type).is_none() {
            tagged_file.insert_tag(Tag::new(tag_type));
        }
        let tag = tagged_file.tag_mut(tag_type).unwrap();

        tag.set_title(title.to_string());
        tag.set_artist(artist.to_string());
        tag.set_album(album.to_string());
        tag.set_track(track_number);
        tag.set_disk(disc_number);

        if let Some(y) = year {
            tag.set_year(y as u32);
        }

        tag.insert(lofty::tag::TagItem::new(
            ItemKey::AlbumArtist,
            lofty::tag::ItemValue::Text(album_artist.to_string()),
        ));

        if total_tracks > 0 {
            tag.set_track_total(total_tracks);
        }

        if total_discs > 0 {
            tag.set_disk_total(total_discs);
        }

        if let Some(isrc_val) = isrc {
            tag.insert(lofty::tag::TagItem::new(
                ItemKey::Isrc,
                lofty::tag::ItemValue::Text(isrc_val.to_string()),
            ));
        }

        if let Some(copyright_val) = copyright {
            tag.insert(lofty::tag::TagItem::new(
                ItemKey::CopyrightMessage,
                lofty::tag::ItemValue::Text(copyright_val.to_string()),
            ));
        }

        if artists != artist {
            tag.insert(lofty::tag::TagItem::new(
                ItemKey::TrackArtist,
                lofty::tag::ItemValue::Text(artists.to_string()),
            ));
        }

        if let Some(lyrics_text) = lyrics {
            tag.insert(lofty::tag::TagItem::new(
                ItemKey::Lyrics,
                lofty::tag::ItemValue::Text(lyrics_text.to_string()),
            ));
        }

        if let Some(cover) = cover_data {
            let mime_type = if cover.starts_with(&[0xFF, 0xD8]) {
                MimeType::Jpeg
            } else if cover.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
                MimeType::Png
            } else {
                MimeType::Jpeg
            };

            let picture = Picture::new_unchecked(
                PictureType::CoverFront,
                Some(mime_type),
                None,
                cover.to_vec(),
            );

            tag.push_picture(picture);
        }

        tag.save_to_path(path, WriteOptions::default())?;

        Ok(())
    }
}
