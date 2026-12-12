//! Small in-memory cache for computed statistics and PDF reports.
//!
//! Entries are keyed by a string (the normalised filter) and tagged with the data version
//! at computation time; any write to the stories bumps the version, so stale entries are
//! never returned. Entries also expire after a TTL, and the size is capped.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

pub struct TtlCache<V> {
    entries: Mutex<HashMap<String, Entry<V>>>,
    ttl: Duration,
    max_entries: usize,
}

struct Entry<V> {
    at: Instant,
    version: u64,
    value: V,
}

impl<V: Clone> TtlCache<V> {
    pub fn new(ttl: Duration, max_entries: usize) -> Self {
        Self { entries: Mutex::new(HashMap::new()), ttl, max_entries }
    }

    pub fn get(&self, key: &str, version: u64) -> Option<V> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries
            .get(key)
            .filter(|e| e.version == version && e.at.elapsed() < self.ttl)
            .map(|e| e.value.clone())
    }

    pub fn put(&self, key: String, version: u64, value: V) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if entries.len() >= self.max_entries && !entries.contains_key(&key) {
            let ttl = self.ttl;
            entries.retain(|_, e| e.version == version && e.at.elapsed() < ttl);
            if entries.len() >= self.max_entries
                && let Some(oldest) = entries.iter().min_by_key(|(_, e)| e.at).map(|(k, _)| k.clone())
            {
                entries.remove(&oldest);
            }
        }
        entries.insert(key, Entry { at: Instant::now(), version, value });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_capacity() {
        let cache = TtlCache::new(Duration::from_secs(60), 2);
        cache.put("a".into(), 1, 10);
        assert_eq!(cache.get("a", 1), Some(10));
        assert_eq!(cache.get("a", 2), None, "new data version");
        cache.put("b".into(), 1, 20);
        cache.put("c".into(), 1, 30);
        assert_eq!(cache.entries.lock().unwrap().len(), 2);
        assert_eq!(cache.get("c", 1), Some(30));
    }
}
