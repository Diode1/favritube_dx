// Create Sqlite database on application startup and provide access to connection pool.
#[cfg(feature = "server")]
use sqlx::{Executor, Pool, Sqlite};
#[cfg(feature = "server")]
use tokio::sync::OnceCell;

#[cfg(feature = "server")]
static DB : OnceCell<Pool<Sqlite>> = OnceCell::const_new();

#[allow(rust_analyzer::inactive_code)]
#[cfg(feature = "server")]
async fn init_db() -> sqlx::Pool<sqlx::Sqlite> {
    let options = sqlx::sqlite::SqliteConnectOptions::new()
	      .filename("db.sqlite")
        .create_if_missing(true); // creates the file if absent

    let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();

    // Create tables (or use sqlx::migrate!() instead)
    pool.execute("
    CREATE TABLE IF NOT EXISTS video (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      category_id INTEGER,
      categoryname TEXT,
      video_url TEXT unique,
      youtube_id TEXT,
      title TEXT,
      author_name TEXT,
      thumbnail_url TEXT,
      marked INTEGER,
      FOREIGN KEY (category_id)
         REFERENCES category (id))
  ").await.unwrap();

  pool.execute("
    CREATE TABLE IF NOT EXISTS category (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      categoryname TEXT UNIQUE,
      marked INTEGER)
    ").await.unwrap();

    pool
}

#[allow(rust_analyzer::inactive_code)]
#[cfg(feature = "server")]
pub async fn get_db() -> &'static sqlx::Pool<sqlx::Sqlite> {
    DB.get_or_init(init_db).await
}
