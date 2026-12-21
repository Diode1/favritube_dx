//Server side database table structs

#[cfg(feature = "server")]
#[derive(sqlx::FromRow, Debug)]
pub struct VideoSql {
  pub id: i64,
  pub category_id: i64,
  pub categoryname: String,
  pub video_url: String,
  pub youtube_id: String,
  pub title: String,
  pub author_name: String,
  pub thumbnail_url: String,
  pub marked: bool
}

#[cfg(feature = "server")]
#[derive(sqlx::FromRow, Debug)]
pub struct CategorySql {
  pub id : i64,
  pub categoryname: String,
  pub marked: bool
}