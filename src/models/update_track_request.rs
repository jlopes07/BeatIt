use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct UpdateTrackRequest {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub duration_seconds: Option<i64>,
    pub file_path: String,
}