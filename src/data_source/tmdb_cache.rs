use super::MediaType;
use serde::{Serialize, de::DeserializeOwned};
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};
use std::{
    collections::HashMap,
    future::Future,
    str::FromStr,
    sync::{Arc, Mutex, Weak},
    time::Duration,
};
use tokio::sync::Mutex as AsyncMutex;

const MIN_CACHE_TTL_SECONDS: i64 = 24 * 60 * 60;
const MAX_CACHE_TTL_SECONDS: i64 = 7 * MIN_CACHE_TTL_SECONDS;
const CACHE_RETENTION_SECONDS: i64 = 31 * 24 * 60 * 60;
const CACHE_CLEANUP_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

type RequestLocks = Mutex<HashMap<(MediaType, i32), Weak<AsyncMutex<()>>>>;

#[derive(Clone)]
pub struct TmdbCache {
    pool: SqlitePool,
    request_locks: Arc<RequestLocks>,
}

impl TmdbCache {
    pub async fn connect(url: &str) -> Result<Self, sqlx::Error> {
        let options = SqliteConnectOptions::from_str(url)?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal);
        let pool = SqlitePoolOptions::new().connect_with(options).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS tmdb_details (
                media_type TEXT NOT NULL,
                media_id INTEGER NOT NULL,
                payload TEXT NOT NULL,
                expires_at INTEGER NOT NULL,
                PRIMARY KEY (media_type, media_id)
            )",
        )
        .execute(&pool)
        .await?;

        Ok(Self {
            pool,
            request_locks: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    pub async fn cleanup_daily(&self) {
        self.cleanup_periodically(CACHE_CLEANUP_INTERVAL).await;
    }

    async fn cleanup_periodically(&self, interval: Duration) {
        let mut ticker = tokio::time::interval(interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            ticker.tick().await;
            if let Err(e) = self.delete_old_entries().await {
                tracing::warn!("Failed to delete old TMDB cache entries: {}", e);
            }
        }
    }

    async fn delete_old_entries(&self) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM tmdb_details WHERE expires_at <= unixepoch() - ?")
            .bind(CACHE_RETENTION_SECONDS)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_or_fetch<T, F, Fut>(
        &self,
        media_type: MediaType,
        media_id: i32,
        fetch: F,
    ) -> anyhow::Result<T>
    where
        T: DeserializeOwned + Serialize + Send + Sync + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = anyhow::Result<T>> + Send + 'static,
    {
        if let Some((value, fresh)) = self.cached(media_type, media_id).await {
            if !fresh {
                self.refresh_in_background(media_type, media_id, fetch);
            }

            return Ok(value);
        }

        let guard = self.request_lock(media_type, media_id).lock_owned().await;
        if let Some((value, fresh)) = self.cached(media_type, media_id).await {
            drop(guard);
            if !fresh {
                self.refresh_in_background(media_type, media_id, fetch);
            }
            return Ok(value);
        }
        self.fetch_and_store(media_type, media_id, fetch).await
    }

    pub fn request_lock(&self, media_type: MediaType, id: i32) -> Arc<AsyncMutex<()>> {
        let mut locks = self.request_locks.lock().expect("Mutex should be lockable");
        if locks.len() >= 1024 {
            locks.retain(|_, lock| lock.strong_count() > 0);
        }

        let entry = locks.entry((media_type, id)).or_default();
        if let Some(lock) = entry.upgrade() {
            lock
        } else {
            let lock = Arc::new(AsyncMutex::new(()));
            *entry = Arc::downgrade(&lock);
            lock
        }
    }

    async fn cached<T: DeserializeOwned>(
        &self,
        media_type: MediaType,
        id: i32,
    ) -> Option<(T, bool)> {
        match self.get(media_type, id).await {
            Ok(value) => value,
            Err(e) => {
                tracing::warn!("Failed to read TMDB cache for {} {}: {}", media_type, id, e);
                None
            }
        }
    }

    fn refresh_in_background<T, F, Fut>(&self, media_type: MediaType, id: i32, fetch: F)
    where
        T: DeserializeOwned + Serialize + Send + Sync + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = anyhow::Result<T>> + Send + 'static,
    {
        let lock = self.request_lock(media_type, id);

        if let Ok(guard) = lock.try_lock_owned() {
            let cache = self.clone();

            tokio::spawn(async move {
                let _guard = guard;

                if matches!(cache.cached::<T>(media_type, id).await, Some((_, true))) {
                    return;
                }

                if let Err(e) = cache.fetch_and_store(media_type, id, fetch).await {
                    tracing::warn!(
                        "Failed to refresh TMDB cache for {} {}: {}",
                        media_type,
                        id,
                        e
                    );
                }
            });
        }
    }

    async fn fetch_and_store<T, F, Fut>(
        &self,
        media_type: MediaType,
        media_id: i32,
        fetch: F,
    ) -> anyhow::Result<T>
    where
        T: Serialize,
        F: FnOnce() -> Fut,
        Fut: Future<Output = anyhow::Result<T>>,
    {
        let value = fetch().await?;
        if let Err(e) = self.put(media_type, media_id, &value).await {
            tracing::warn!(
                "Failed to write TMDB cache for {} {}: {}",
                media_type,
                media_id,
                e
            );
        }

        Ok(value)
    }

    pub async fn get<T: DeserializeOwned>(
        &self,
        media_type: MediaType,
        media_id: i32,
    ) -> anyhow::Result<Option<(T, bool)>> {
        let row: Option<(String, bool)> = sqlx::query_as(
            "SELECT payload, expires_at > unixepoch()
             FROM tmdb_details WHERE media_type = ? AND media_id = ?",
        )
        .bind(media_type.tmdb_path())
        .bind(media_id)
        .fetch_optional(&self.pool)
        .await?;

        row.map(|(payload, fresh)| Ok((serde_json::from_str(&payload)?, fresh)))
            .transpose()
    }

    pub async fn put<T: Serialize>(
        &self,
        media_type: MediaType,
        media_id: i32,
        value: &T,
    ) -> anyhow::Result<()> {
        let payload = serde_json::to_string(value)?;
        sqlx::query(
            "INSERT INTO tmdb_details (media_type, media_id, payload, expires_at)
             VALUES (?, ?, ?, unixepoch() + ?)
             ON CONFLICT (media_type, media_id) DO UPDATE SET
                 payload = excluded.payload, expires_at = excluded.expires_at",
        )
        .bind(media_type.tmdb_path())
        .bind(media_id)
        .bind(payload)
        .bind(rand::random_range(
            MIN_CACHE_TTL_SECONDS..=MAX_CACHE_TTL_SECONDS,
        ))
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
