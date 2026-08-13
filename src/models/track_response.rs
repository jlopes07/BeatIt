use serde::Serialize;

use super::track::Track;

#[derive(Debug, Serialize)]
pub struct TrackResponse {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub duration_seconds: Option<i64>,
    pub file_path: String,
    pub created_at: String,
}

impl From<Track> for TrackResponse {
    fn from(track: Track) -> Self {
        Self {
            id: track.id,
            title: track.title,
            artist: track.artist,
            album: track.album,
            genre: track.genre,
            duration_seconds: track.duration_seconds,
            file_path: track.file_path,
            created_at: track.created_at,
        }
    }
}