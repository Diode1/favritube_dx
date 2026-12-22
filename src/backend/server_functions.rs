// Server functions

//TODO: Avoid duplicated database pool instances.
use dioxus::prelude::*;
use serde::{Serialize, Deserialize};
use regex::Regex;
use std::sync::LazyLock;
use std::path::{Path, PathBuf};
use url::Url;
use std::{fs, io, time::SystemTime};
#[cfg(feature = "server")]
use jiff::{Timestamp, tz::TimeZone};
use walkdir::WalkDir;
#[cfg(feature = "server")]
use std::fs::create_dir;

#[allow(rust_analyzer::inactive_code)]
#[cfg(feature = "server")]
use sqlx_core::sql_str::{AssertSqlSafe};
#[allow(rust_analyzer::inactive_code)]
#[allow(rust_analyzer::inactive_code)]
use dioxus_fullstack::Form;

use crate::VideoModel;
use crate::ImportStatus;
use crate::CategoryForm;
use crate::CategoryModel;
use crate::BackupFile;

#[cfg(feature = "server")]
use crate::backend::{db::get_db, model::VideoSql, model::CategorySql};

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct YoutubeMetadata {
    pub title: String,
    pub author_name: String,
    pub thumbnail_url: String,
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn process_imports(text: String) -> Result<Vec::<ImportStatus>, ServerFnError> {

    let mut status_vec = vec![];
    
    //Split text into separate lines
    let lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
    tracing::info!("Requested lines count {}", lines.len().to_string());
    for aline in lines {
        let url = aline.clone();
        tracing::info!("Server Requested URL: {}", url);
        let youtube_id = yt_extract_youtube_id(&url).await;
        let url = aline.clone();
        if url.len() > 1 {
            let metadata = yt_fetch_json(aline).await;
            match metadata {
                Ok(metadata) => {
                //tracing::info!("Title = {:?}", metadata.title);
                //tracing::info!("Author = {:?}", metadata.author_name);
                //tracing::info!("Thumbnail = {:?}", metadata.thumbnail_url);
                    let title = &metadata.title.clone();    
                    let record_status = add_new_import(url, youtube_id.expect("whereis the youtube_id?"),
                     "".to_string(), "".to_string(), metadata.title, metadata.author_name,
                        metadata.thumbnail_url, 0i32).await;
                    let row = ImportStatus{status: {record_status?}, title: title.to_string()};    
                    status_vec.push(row);
                }
                Err(_e) => {} //Need to ignore an error from eq_ui buttons.css bug
            }
        }
    }
    Ok(status_vec)
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn process_import(url: String) -> Result<ImportStatus, ServerFnError> {
    let line: String = format!{"{}{}", url, "\n".to_string()};
    let youtube_id = yt_extract_youtube_id(&line).await.unwrap_or_else(|| "default".to_string());
    //Use empty category data for "category: Any"
    let category_id = "".to_string();
    let categoryname = "".to_string();
    tracing::info!("Queried youtube_id: {:?}", youtube_id); //Ok
    let metadata = yt_fetch_json(line).await;
    tracing::info!("Retrieved YT metadata: {:?}", metadata);
    match metadata {
        Ok(metadata) => {
            tracing::info!("Title = {:?}", metadata.title);
            tracing::info!("Author = {:?}", metadata.author_name);
            tracing::info!("Thumbnail = {:?}", metadata.thumbnail_url);
            let title = &metadata.title.clone();    
            let record_status = add_new_import(url, youtube_id, category_id, categoryname, metadata.title, metadata.author_name,
                metadata.thumbnail_url, 0i32).await;
            let row = ImportStatus{status: {record_status?}, title: title.to_string()};
            Ok(row)    
        }
        Err(ref e) => { Err (ServerFnError::ServerError {
            message: e.to_string(),
            code: 500,
            details: None,
        })}
    }
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn add_new_import(video_url: String, youtube_id: String, category_id: String,
    categoryname: String, title: String, 
    author_name: String, thumbnail_url: String, marked: i32) -> Result<String, ServerFnError> {

    let pool = get_db().await;

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM video WHERE video_url = ?")
        .bind(&video_url)
        .fetch_one(pool)
        .await
        .map_err(|err| ServerFnError::new(err.to_string()))?;

    if count > (0,) {
        Ok("EXISTS".to_string())
    } else {
        if category_id.len() > 0 {
        sqlx::query("INSERT INTO video (video_url, youtube_id, category_id, categoryname, title, author_name, thumbnail_url,
             marked) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)")
            .bind(&video_url)
            .bind(&youtube_id)
            .bind(&category_id)
            .bind(&categoryname)
            .bind(&title)
            .bind(&author_name)
            .bind(&thumbnail_url)
            .bind(&marked)

        .execute(pool).await
        .map_err(|err| ServerFnError::new(err.to_string()))?;
        } else { //Omit category fields to post as nulls
        sqlx::query("INSERT INTO video (video_url, youtube_id, title, author_name, thumbnail_url,
             marked) VALUES(?1, ?2, ?3, ?4, ?5, ?6)")
            .bind(&video_url)
            .bind(&youtube_id)
            .bind(&title)
            .bind(&author_name)
            .bind(&thumbnail_url)
            .bind(&marked)

        .execute(pool).await
        .map_err(|err| ServerFnError::new(err.to_string()))?;

        }
        Ok("IMPORTED".to_string())
    }
}

static YOUTUBE_ID_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[a-zA-Z0-9_-]{11}$").unwrap()
});

#[allow(dead_code)]
pub async fn yt_extract_youtube_id(input: &str) -> Option<String> {
        let url = Url::parse(input).ok()?;
        tracing::info!("YouTube URL: {:?}", url);

        let host = url.host_str()?.to_ascii_lowercase();

        let id = match host.as_str() {
            "youtu.be" => {
                url.path_segments()?.next()?.to_string()
            }

            "youtube.com" | "www.youtube.com" |
            "m.youtube.com" | "music.youtube.com" => {
                let segments: Vec<&str> = url.path_segments()?.collect();

                match segments.first().copied()? {
                    "watch" => {
                        url.query_pairs()
                            .find(|(key, _)| key == "v")?
                            .1
                            .into_owned()
                    }

                    "embed" | "v" | "shorts" | "live" => {
                        segments.get(1)?.to_string()
                    }

                    _ => return None,
                }
            }

            _ => return None,
        };

        YOUTUBE_ID_REGEX.is_match(&id).then_some(id)
    }


#[allow(dead_code)]
async fn yt_fetch_json(video_url: String) -> Result<YoutubeMetadata, ServerFnError> {
    let client = reqwest::Client::new();

    let response = client
        .get("https://www.youtube.com/oembed")
        .query(&[
            ("url", video_url.as_str()),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    if !response.status().is_success() {
        return Err(ServerFnError::new(format!(
            "YouTube returned status: {}",
            response.status()
        )));
    }

    let metadata = response
        .json::<YoutubeMetadata>()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(metadata)
}

/***************************************** GALLERY ************************************/
#[derive(Props, Debug,Clone,PartialEq, Serialize, Deserialize)]
pub struct GalleryProps {
    pub search_string: String,
    pub selected_category: String,
    pub page: i64,
    pub count: i64,
    pub cat: String,
    pub sort: String,
}

#[server]
pub async fn get_gallery_videos(search_query: String, selected_category: String,
    page: i64,
    page_size: i64,
) -> Result<Vec<VideoModel>, ServerFnError> {
    tracing::info!("Selected category: {}", selected_category);
    let pool = get_db().await;

    let offset = (page - 1) * page_size;

    let mut v = vec![];

    let rows: Vec<VideoSql> = sqlx::query_as(
        r#"SELECT * FROM video
                LEFT OUTER JOIN category ON category.id = video.id
                WHERE ($3 = '' OR video.title LIKE $3)
                AND ($4 = '' OR video.categoryname = $4)
                ORDER BY id ASC LIMIT $1 OFFSET $2"#
            )
            .bind(page_size)
            .bind(offset)
            // In a like statement this returns a case-insensitive wildcard dataset... 
            .bind(format!("%{}%", search_query))
            .bind(selected_category)
            .fetch_all(pool)
            .await.unwrap();

        for row in rows {
            let video = VideoModel {
                id: row.id,
                category_id: row.category_id,
                categoryname: row.categoryname,
                video_url: row.video_url,
                youtube_id: row.youtube_id,
                title: row.title,
                author_name: row.author_name,
                thumbnail_url: row.thumbnail_url,
                marked: row.marked
            };
            v.push(video);
        }
    Ok(v)  
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn get_video_count(search_query: String, selected_category: String) -> Result<i64, ServerFnError> {
    let pool = get_db().await;

    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM video
         WHERE ($1 = '' OR title LIKE $1)
         AND ($2 = '' OR categoryname = $2)")
        // In a like statement this returns a case-insensitive wildcard count... 
        .bind(format!("%{}%", search_query))
        .bind(selected_category)
        .fetch_one(pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
        
    Ok(count)
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn create_backup_dir() -> Result<(), ServerFnError> {
    std::fs::create_dir_all("public/backups")
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn new_backup(filename: String) -> Result<String, ServerFnError> {
    let path = std::path::Path::new("backups").join(filename);

    tracing::info!("backup file path: {:?}", path);

      
    // Write the file
    std::fs::write(&path, "fred2".to_string()).map_err(|e| ServerFnError::new(format!("IO Error: {}", e)))?;
    
    Ok("backup created".to_string())
}

#[server]
pub async fn executable_path() -> Result<String> {
    let path = std::env::current_exe()?;
    Ok(path.display().to_string())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn server_exe_path() -> Result<String, ServerFnError> {
    let path = std::env::current_exe()
        .map_err(|err| ServerFnError::new(err.to_string()));

    Ok(path?.display().to_string())
}

fn public_dir() -> PathBuf {
    std::env::current_exe()
        .expect("failed to get current exe path")
        .parent()
        .expect("exe has no parent directory")
        .join("public")
}

#[allow(rust_analyzer::inactive_code)]
#[get("/api/public-dir")]
pub async fn public_dir_path() -> Result<String, ServerFnError> {
    let path = public_dir();

    Ok(path.display().to_string())
}

#[allow(rust_analyzer::inactive_code)]
#[get("/api/backups_dir_path")]
pub async fn backups_dir_path() -> Result<String, ServerFnError> {
    let public_path = public_dir();
    // Get actual path from PathBuf as string and append /backups.
    let backups_path = format!("{}{}", public_path.to_string_lossy().to_string(), "/backups");

    Ok(backups_path)
}

#[allow(rust_analyzer::inactive_code)]
#[get("/api/urls_save_file_path")]
pub async fn urls_save_file_path() -> Result<String, ServerFnError> {
    let public_path = public_dir();
    // Get actual path from PathBuf as string and append /saved_urls.txt.
    let backups_path = format!("{}{}", public_path.to_string_lossy().to_string(), "/saved_urls.txt");

    Ok(backups_path)
}

#[cfg(feature = "server")]
fn get_unique_filename() -> String {
    let ts = Timestamp::now();
    let zdt = ts.to_zoned_datetime(TimeZone::system()).to_string();
    let dt: Vec<&str> = zdt.split(".").collect(); // Remove fractional seconds, etc
    let trunc_dt = dt[0].to_string();
    let u = uuid::Uuid::new_v4().to_string();
    format!("{}{}", trunc_dt, u)
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn create_backup(path_string: String) -> Result<String, ServerFnError> {
    let _ = create_dir(&path_string);  // Ensure that path exists
    let path = Path::new(&path_string);
    let filename = get_unique_filename();
    let filepath = format!("{}/{}", path_string, filename);
    let pool = get_db().await;
    let query = format!(r#"VACUUM INTO '{}'"#, filepath);
    let _ = sqlx::query(AssertSqlSafe(query))
        .execute(pool)
        .await;

    //Keep only the latest 5 backups
    match count_files(path) {
        Ok(count) => {
            if count > 5 { let _ = count_and_delete_oldest(path); }
        }
        Err(_e) => {()}
    }

    let msg = format!("New: {}", filename);

    Ok(msg)
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn restore_database(filepath: String) -> Result<String, ServerFnError> {
    //let mut result = String::new();
    let pool = get_db().await;
    let query = format!(r#"VACUUM FROM '{}'"#, filepath);
        let _ = sqlx::query(AssertSqlSafe(query))
            .execute(pool)
            .await;

        let result = "Restore Completed".to_string();

    Ok(result)    
}

#[allow(rust_analyzer::inactive_code)]
fn count_files(root: &Path) -> Result<usize, walkdir::Error> {
    let mut count = 0;

    for entry in WalkDir::new(root) {
        let entry = entry?;
        if entry.file_type().is_file() {
            count += 1;
        }
    }

    Ok(count)
}

#[allow(rust_analyzer::inactive_code)]
fn count_and_delete_oldest(dir: &Path) -> io::Result<usize> {
    let mut files: Vec<(SystemTime, PathBuf)> = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            let modified = entry.metadata()?.modified()?;
            files.push((modified, path));
        }
    }

    let count = files.len();
    println!("Files found: {count}");

    if let Some((_, oldest_path)) = files.iter().min_by_key(|(modified, _)| *modified) {
        fs::remove_file(oldest_path)?;
        println!("Deleted: {}", oldest_path.display());
    }

    Ok(count)
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn backups_list(path_string: String) -> Result<Vec<BackupFile>, ServerFnError> {
    let root = Path::new(&path_string)
        .canonicalize()
        .map_err(|e| ServerFnError::ServerError {
            message: e.to_string(),
            code: 500,
            details: None,
        })?;

    let requested = root.join(path_string)
        .canonicalize()
        .map_err(|e| ServerFnError::ServerError {
            message: e.to_string(),
            code: 400,
            details: None,
        })?;

    if !requested.starts_with(&root) || !requested.is_dir() {
        return Err(ServerFnError::ServerError {
            message: "Invalid backup directory".into(),
            code: 400,
            details: None,
        });
    }

    let mut backups = Vec::new();
    let mut id = 0_i32;
    let mut entries = tokio::fs::read_dir(requested)
        .await
        .map_err(|e| ServerFnError::ServerError {
            message: e.to_string(),
            code: 500,
            details: None,
        })?;

    while let Some(entry) = entries.next_entry()
        .await
        .map_err(|e| ServerFnError::ServerError {
            message: e.to_string(),
            code: 500,
            details: None,
        })?
     {
        id +=1 ;
        let mut b = BackupFile::default();
        b.id = id.to_string();
        b.filename = entry.file_name().to_string_lossy().into_owned();  
        backups.push(b);
    }
    tracing::info!("backups: {:?}", backups);
    Ok(backups)
}

#[server]
pub async fn get_all_videos() -> Result<Vec<VideoModel>, ServerFnError> {
     let pool = get_db().await;
     let mut v = vec![];
     let rows: Vec<VideoSql> = sqlx::query_as( r#"SELECT * FROM video"# )
        .fetch_all(pool)
        .await.unwrap();

        for row in rows {
            let video = VideoModel {
                id: row.id,
                category_id: row.category_id,
                categoryname: row.categoryname,
                video_url: row.video_url,
                youtube_id: row.youtube_id,
                title: row.title,
                author_name: row.author_name,
                thumbnail_url: row.thumbnail_url,
                marked: row.marked
            };
            v.push(video);    
        }
    Ok(v)
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn get_video_by_id(video_id: String) -> Result<VideoModel, ServerFnError> {
    let pool = get_db().await;
    let vid: VideoSql = sqlx::query_as(
        r#"SELECT video.id, video.category_id, video.categoryname, video.video_url, 
        video.youtube_id, video.title, video.author_name, video.thumbnail_url,
        video.marked
        FROM video 
        LEFT OUTER JOIN category ON category.id = video.category_id
        WHERE youtube_id = $1 LIMIT 1"#
    )
    .bind(video_id)
    .fetch_one(pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut video = VideoModel::default();
    video.id = vid.id;
    video.category_id = vid.category_id;
    video.categoryname = vid.categoryname;
    video.video_url = vid.video_url;
    video.youtube_id = vid.youtube_id;
    video.title = vid.title;
    video.author_name = vid.author_name;
    video.thumbnail_url = vid.thumbnail_url;
    video.marked = vid.marked;

    Ok(video)
}


#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn urls_to_file(filepath: String) -> Result<String, ServerFnError> {
    let pool = get_db().await;
    let mut v: Vec<String> = vec![];

    let rows: Vec<VideoSql> = sqlx::query_as(
            r#"SELECT * FROM video
            LEFT OUTER JOIN category ON category.id = video.id"#
        )
        .fetch_all(pool)
        .await
        .map_err(|err| ServerFnError::new(err.to_string()))?;

    for row in rows {
        v.push(row.video_url)
    }
    let list = v.join("\n");    
    let _ = tokio::fs::write(filepath.clone(), list)
    .await
    .map_err(|err| ServerFnError::new(err.to_string()));

    Ok("URLs file successfully updated".to_string())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn mark_video_for_deletion(video_id: String, state: bool) -> Result<String, ServerFnError> {
    let pool = get_db().await;
    let _ = sqlx::query("UPDATE video SET marked = $2 WHERE youtube_id = $1")
    .bind(&video_id)
    .bind(&state)
    .execute(pool)
    .await;

    Ok(video_id.clone())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn delete_marked_videos() -> Result<String, ServerFnError> {
    let pool = get_db().await;
    let _ = sqlx::query(r#"DELETE FROM video WHERE marked = TRUE"#)
    .execute(pool)
    .await;

    Ok("Delete Completed".to_string())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn create_category(form: Form<CategoryForm>) -> Result<String, ServerFnError> {
    let name = &form.categoryname;
    let pool = get_db().await;
    let _ = sqlx::query(r#"INSERT INTO category (CATEGORYNAME) VALUES ($1)"#)
    .bind(&name)
    .execute(pool)
    .await
    .map_err(|err| ServerFnError::new(err.to_string()));

    Ok(name.to_string())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn category_list() -> Result<Vec<CategoryModel>, ServerFnError> {
    let pool = get_db().await;
    let mut categories = vec![];

    let rows: Vec<CategorySql> = sqlx::query_as(
        r#"SELECT * FROM category ORDER BY categoryname ASC"#
    )
    .fetch_all(pool)
    .await.unwrap();

    for row in rows {
        let category = CategoryModel {
            id: row.id,
            categoryname: row.categoryname,
            marked: row.marked
        };
        categories.push(category);    
    }

    Ok(categories)
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn update_category_id(video_id: String, category_id: String) -> Result<(), ServerFnError> {
   tracing::info!("video_id: {:?}", video_id);
   tracing::info!("category_id: {:?}", category_id);
   let pool = get_db().await;
   let cat: Vec<CategorySql> = sqlx::query_as(r#"SELECT * FROM category WHERE id = $1"#)
   .bind(category_id.clone())
   .fetch_all(pool)
   .await.unwrap();

   let name = cat[0].categoryname.clone();
   tracing::info!("name: {}", name);

   let pool = get_db().await;
   let _ = sqlx::query("UPDATE video SET category_id = $2, categoryname = $3 WHERE youtube_id = $1")
    .bind(&video_id)
    .bind(&category_id)
    .bind(&name)
    .execute(pool)
    .await
    .map_err(|err| ServerFnError::new(err.to_string()));

   Ok(())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn check_category_in_use(category_id: String) -> Result<i64, ServerFnError> {
    let pool = get_db().await;

    //Check if this category is being used in any video record...
    let count: i64 = sqlx::query_scalar(r#"SELECT COUNT (*) FROM video WHERE category_id = $1"#)
    .bind(&category_id)
    .fetch_one(pool)
    .await
    .map_err(|err| ServerFnError::new(err.to_string()))?;

    Ok(count)
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn delete_category(category_id: String) -> Result<String, ServerFnError> {
    tracing::info!("categoryid in delete: {:?}", category_id);
    
    let pool = get_db().await;
    sqlx::query(r#"DELETE FROM category WHERE id = $1"#)
        .bind(&category_id)
        .execute(pool)
        .await
        .map_err(|err| ServerFnError::new(err.to_string()))?;
    
    Ok("Category deleted".to_string())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn import_with_category(urls: String, categoryname: String) -> Result<String, ServerFnError> {
    let mut status_vec = vec![];
    let pool = get_db().await;

    // Ensure category exists first

    let count: i64 = sqlx::query_scalar(r#"SELECT COUNT(*) from category where categoryname = ?"#)
        .bind(&categoryname)
        .fetch_one(pool)
        .await
        .map_err(|err| ServerFnError::new(err.to_string()))?;

    if count < 1 {

        sqlx::query("INSERT INTO category (categoryname) VALUES ($1)")
            .bind(&categoryname)
            .execute(pool)
            .await
            .unwrap();

    }

    let row: (i64,) = sqlx::query_as(r#"SELECT id from category WHERE categoryname = $1"#)
        .bind(&categoryname)
        .fetch_one(pool)
        .await
        .map_err(|err| ServerFnError::new(err.to_string()))?;

  
    let category_id = row.0;

          tracing::info!("Fetched catagory row: {:?}", row);

          tracing::info!("Populator category_id = {:?}", category_id);

    // Populate videos
        //Split text into separate lines
    let lines: Vec<String> = urls.split('\n').map(|s| s.to_string()).collect();
    for aline in lines {
        let url = aline.clone();
        let youtube_id = yt_extract_youtube_id(&url).await;
        let url = aline.clone();
        if url.len() > 1 {
            let metadata = yt_fetch_json(aline).await;
            match metadata {
                Ok(metadata) => {
                    let title = &metadata.title.clone();    
                    let record_status = add_new_import(url, youtube_id.expect("whereis the youtube_id?"), category_id.to_string(), categoryname.clone(), metadata.title, metadata.author_name,
                        metadata.thumbnail_url, 0i32).await;
                    let row = ImportStatus{status: {record_status?}, title: title.to_string()};    
                    status_vec.push(row);
                }
                Err(_e) => {} //Need to ignore an error from eq_ui buttons.css bug
            }
        }
    }
    Ok("Population completed".to_string())

}


#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn delete_videos_by_urls(urls: String) -> Result<String, ServerFnError> {
    if urls.len() > 0 {
        let pool = get_db().await;

        //Split text into separate lines
        let lines: Vec<String> = urls.split('\n').map(|s| s.to_string()).collect();
        tracing::info!("To be deleted lines count {}", lines.len().to_string());
        for aline in lines {
            let url = aline.clone();
            tracing::info!("Server Requested URL: {}", url);
            let youtube_id = yt_extract_youtube_id(&url).await;

            sqlx::query(r#"DELETE FROM video WHERE youtube_id = $1"#)
               .bind(&youtube_id)
               .execute(pool)
               .await
               .map_err(|err| ServerFnError::new(err.to_string()))?;
        }
    }

    Ok("Video Deleted".to_string())
}

#[allow(rust_analyzer::inactive_code)]
#[server]
pub async fn mark_and_delete_video_batch(youtube_ids: Vec<String>) -> Result<String, ServerFnError> {
    if youtube_ids.len() > 0 {
        let pool = get_db().await;

        for youtube_id in youtube_ids.iter() {
            sqlx::query("UPDATE video SET marked = true WHERE youtube_id = $1")
                .bind(&youtube_id)
                .execute(pool)
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?;
        }

        sqlx::query(r#"DELETE FROM video WHERE marked = TRUE"#)
            .execute(pool)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

    }
    Ok("Selected videos deleted.".to_string())
}
