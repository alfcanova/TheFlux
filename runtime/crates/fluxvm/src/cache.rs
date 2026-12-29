use std::fs;
use std::path::Path;
use std::sync::{OnceLock, RwLock};
use std::time::UNIX_EPOCH;

use crate::bytecode::SharedFvmModule;
use crate::loader::{fnv1a_64, load_module_from_bytes, load_module_from_file};

struct CacheEntry {
    path: Option<String>,
    mtime_sec: i64,
    file_size: u64,
    content_hash64: u64,
    last_tick: u64,
    mod_ref: SharedFvmModule,
}

struct CacheState {
    cap: usize,
    tick: u64,
    hits: u64,
    misses: u64,
    entries: Vec<CacheEntry>,
}

impl CacheState {
    fn new(cap: usize) -> Self {
        Self {
            cap: if cap > 0 { cap } else { 64 },
            tick: 1,
            hits: 0,
            misses: 0,
            entries: Vec::new(),
        }
    }

    fn insert(
        &mut self,
        path: Option<String>,
        mtime_sec: i64,
        file_size: u64,
        content_hash64: u64,
        mod_ref: SharedFvmModule,
    ) {
        for e in &mut self.entries {
            let same_path = path.is_some() && e.path == path;
            let same_buf = path.is_none()
                && e.path.is_none()
                && e.content_hash64 == content_hash64
                && e.file_size == file_size;
            if same_path || same_buf {
                e.mtime_sec = mtime_sec;
                e.file_size = file_size;
                e.content_hash64 = content_hash64;
                self.tick += 1;
                e.last_tick = self.tick;
                e.mod_ref = mod_ref;
                return;
            }
        }

        if self.entries.len() < self.cap {
            self.tick += 1;
            self.entries.push(CacheEntry {
                path,
                mtime_sec,
                file_size,
                content_hash64,
                last_tick: self.tick,
                mod_ref,
            });
            return;
        }

        // Evict LRU entry
        let mut victim = 0;
        let mut min_tick = self.entries[0].last_tick;
        for (i, e) in self.entries.iter().enumerate().skip(1) {
            if e.last_tick < min_tick {
                min_tick = e.last_tick;
                victim = i;
            }
        }
        self.tick += 1;
        self.entries[victim] = CacheEntry {
            path,
            mtime_sec,
            file_size,
            content_hash64,
            last_tick: self.tick,
            mod_ref,
        };
    }
}

static CACHE: OnceLock<RwLock<CacheState>> = OnceLock::new();

fn cache() -> &'static RwLock<CacheState> {
    CACHE.get_or_init(|| RwLock::new(CacheState::new(64)))
}

pub fn fvm_cache_init(max_entries: usize) {
    let _ = CACHE.get_or_init(|| RwLock::new(CacheState::new(max_entries)));
}

pub fn fvm_cache_clear() {
    if let Ok(mut g) = cache().write() {
        g.entries.clear();
    }
}

pub fn fvm_cache_stats() -> (u64, u64, usize) {
    if let Ok(g) = cache().read() {
        (g.hits, g.misses, g.entries.len())
    } else {
        (0, 0, 0)
    }
}

fn file_stat(path: &Path) -> Option<(i64, u64)> {
    let meta = fs::metadata(path).ok()?;
    let size = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    Some((mtime, size))
}

pub fn fvm_cache_get_or_load_file(path: &str) -> Result<(SharedFvmModule, bool), String> {
    let p = Path::new(path);
    let (mtime, fsize) = file_stat(p).unwrap_or((-1, 0));

    // Fast path: read-lock lookup
    if mtime >= 0 {
        if let Ok(g) = cache().read() {
            for e in &g.entries {
                if e.path.as_deref() == Some(path) && e.mtime_sec == mtime && e.file_size == fsize {
                    let mod_ref = e.mod_ref.clone();
                    drop(g);
                    if let Ok(mut gw) = cache().write() {
                        gw.hits += 1;
                        gw.tick += 1;
                        let t = gw.tick;
                        for ew in &mut gw.entries {
                            if ew.path.as_deref() == Some(path) {
                                ew.last_tick = t;
                                break;
                            }
                        }
                    }
                    return Ok((mod_ref, true));
                }
            }
        }
    }

    let mod_ref = load_module_from_file(p)?;
    if let Ok(mut gw) = cache().write() {
        gw.misses += 1;
        if mtime >= 0 {
            gw.insert(
                Some(path.to_string()),
                mtime,
                fsize,
                mod_ref.content_hash64,
                mod_ref.clone(),
            );
        }
    }
    Ok((mod_ref, false))
}

pub fn fvm_cache_get_or_load_bytes(data: &[u8]) -> Result<(SharedFvmModule, bool), String> {
    let h = fnv1a_64(data);
    let fsize = data.len() as u64;

    if let Ok(g) = cache().read() {
        for e in &g.entries {
            if e.path.is_none() && e.content_hash64 == h && e.file_size == fsize {
                let mod_ref = e.mod_ref.clone();
                drop(g);
                if let Ok(mut gw) = cache().write() {
                    gw.hits += 1;
                    gw.tick += 1;
                    let t = gw.tick;
                    for ew in &mut gw.entries {
                        if ew.path.is_none() && ew.content_hash64 == h && ew.file_size == fsize {
                            ew.last_tick = t;
                            break;
                        }
                    }
                }
                return Ok((mod_ref, true));
            }
        }
    }

    let mod_ref = load_module_from_bytes(data)?;
    if let Ok(mut gw) = cache().write() {
        gw.misses += 1;
        gw.insert(None, 0, fsize, mod_ref.content_hash64, mod_ref.clone());
    }
    Ok((mod_ref, false))
}
