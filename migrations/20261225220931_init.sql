-- Add migration script here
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
         REFERENCES category (id)
);

CREATE TABLE IF NOT EXISTS category (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      categoryname TEXT UNIQUE,
      marked INTEGER
);
