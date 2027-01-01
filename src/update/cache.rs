// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

//! 24h cached update check: avoids hammering GitHub on every start.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::fetch::CurlFetcher;
use super::self_update::{check_self, fresh_work_dir, cleanup_work_dir, SelfCheck};

const CACHE_TTL_SECS: u64 = 24 * 60 * 60;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
struct CacheEntry {
    checked_at: u64,
    local_sha256: String,
    latest_sha256: String,
    up_to_date: bool,
}

pub fn cache_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
            Path::new(&home).join(".config")
        });
    base.join("tuxixi").join("update_cache.json")
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn cached_self_check(current_exe: &Path) -> Option<SelfCheck> {
    let path = cache_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(entry) = serde_json::from_str::<CacheEntry>(&content) {
            // The cached verdict is only valid for the exact binary that
            // produced it. If the executable changed (rebuild, different
            // profile, update in place) the hash no longer matches, so the
            // cached "update available" must not be reused.
            let current_hash = std::fs::read(current_exe)
                .ok()
                .map(|b| super::fetch::sha256_hex(&b));
            let hash_is_current = current_hash
                .as_deref()
                .is_some_and(|h| h == entry.local_sha256);
            if now_secs().saturating_sub(entry.checked_at) < CACHE_TTL_SECS && hash_is_current {
                return Some(if entry.up_to_date {
                    SelfCheck::UpToDate
                } else {
                    SelfCheck::UpdateAvailable {
                        local_sha256: entry.local_sha256,
                        latest_sha256: entry.latest_sha256,
                    }
                });
            }
        }
    }

    let work = fresh_work_dir().ok()?;
    let fetcher = CurlFetcher;
    let result = check_self(&fetcher, current_exe, &work);
    cleanup_work_dir(&work);
    let check = match result {
        Ok(c) => c,
        Err(_) => {
            // Failed check (network/404/timeout): do not cache a bogus
            // "update available". Drop the stale entry so the next launch
            // retries instead of showing a phantom update bar.
            let _ = std::fs::remove_file(&path);
            return None;
        }
    };

    let (local, latest, up_to_date) = match &check {
        SelfCheck::UpToDate => {
            let exe_hash = super::fetch::hash_file(current_exe).unwrap_or_default();
            (exe_hash.clone(), exe_hash, true)
        }
        SelfCheck::UpdateAvailable {
            local_sha256,
            latest_sha256,
        } => (local_sha256.clone(), latest_sha256.clone(), false),
    };
    let entry = CacheEntry {
        checked_at: now_secs(),
        local_sha256: local,
        latest_sha256: latest,
        up_to_date,
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&path, serde_json::to_string_pretty(&entry).unwrap_or_default());
    Some(check)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_path_ends_with_update_cache_json() {
        let p = cache_path();
        assert!(p.ends_with("update_cache.json"));
    }
}