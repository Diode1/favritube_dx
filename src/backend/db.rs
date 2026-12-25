// Create Sqlite database on application startup and provide access to connection pool.
#[cfg(feature = "server")]
use sqlx::{Executor, Pool, Sqlite};
#[cfg(feature = "server")]
use sqlx_core::pool::maybe::MaybePoolConnection::PoolConnection;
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

    sqlx::migrate!()
        .run(&pool)
        .await.expect("Failed to run migrations");
      
    pool
}

#[allow(rust_analyzer::inactive_code)]
#[cfg(feature = "server")]
pub async fn get_db() -> &'static sqlx::Pool<sqlx::Sqlite> {
    DB.get_or_init(init_db).await
}
