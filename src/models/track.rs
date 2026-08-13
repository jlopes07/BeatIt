#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct Track {
	pub id: i64,
	pub title: String,
	pub artist: String,
	pub album: Option<String>,
	pub genre: Option<String>,
	pub duration_seconds: Option<i64>,
	pub file_path: String,
	pub created_at: String,
}