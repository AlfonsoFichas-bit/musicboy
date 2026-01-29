use rusqlite::{Connection, Result};
use crate::app::state::Song;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new() -> Result<Self> {
        // Creates a persistent database file named 'playlists.db'
        let conn = Connection::open("playlists.db")?;

        // Initialize tables if they don't exist
        conn.execute(
            "CREATE TABLE IF NOT EXISTS playlists (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS playlist_entries (
                id INTEGER PRIMARY KEY,
                playlist_id INTEGER NOT NULL,
                title TEXT NOT NULL,
                artist TEXT NOT NULL,
                album TEXT NOT NULL,
                url TEXT NOT NULL,
                duration_str TEXT NOT NULL,
                FOREIGN KEY(playlist_id) REFERENCES playlists(id) ON DELETE CASCADE
            )",
            [],
        )?;

        Ok(Database { conn })
    }

    pub fn create_playlist(&self, name: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO playlists (name) VALUES (?)",
            [name],
        )?;
        Ok(())
    }

    pub fn get_playlists(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT name FROM playlists ORDER BY name")?;
        let rows = stmt.query_map([], |row| row.get(0))?;

        let mut playlists = Vec::new();
        for name in rows {
            playlists.push(name?);
        }
        Ok(playlists)
    }

    pub fn add_song_to_playlist(&self, playlist_name: &str, song: &Song) -> Result<()> {
        let playlist_id: i32 = self.conn.query_row(
            "SELECT id FROM playlists WHERE name = ?",
            [playlist_name],
            |row| row.get(0),
        )?;

        self.conn.execute(
            "INSERT INTO playlist_entries (playlist_id, title, artist, album, url, duration_str)
             VALUES (?, ?, ?, ?, ?, ?)",
            (
                playlist_id,
                &song.title,
                &song.artist,
                &song.album,
                &song.url,
                &song.duration_str
            ),
        )?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn get_playlist_songs(&self, playlist_name: &str) -> Result<Vec<Song>> {
        let mut stmt = self.conn.prepare(
            "SELECT title, artist, album, url, duration_str
             FROM playlist_entries
             JOIN playlists ON playlists.id = playlist_entries.playlist_id
             WHERE playlists.name = ?",
        )?;

        let rows = stmt.query_map([playlist_name], |row| {
            Ok(Song {
                title: row.get(0)?,
                artist: row.get(1)?,
                album: row.get(2)?,
                url: row.get(3)?,
                duration_str: row.get(4)?,
            })
        })?;

        let mut songs = Vec::new();
        for song in rows {
            songs.push(song?);
        }
        Ok(songs)
    }
}