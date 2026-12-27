// sync_db.rs — read pacman's sync databases and extract package metadata
//
// Pacman stores per-repo metadata at /var/lib/pacman/sync/<repo>.db as
// compressed tar archives. The compression format varies by repo:
//   - Official Arch repos (core, extra, multilib) use gzip
//   - Chaotic-AUR and some third-party repos use zstd
//   - Pacman itself auto-detects via magic bytes and supports both
//
// We do the same: read the first four bytes to identify the format, then
// wrap the right decoder around the file. Everything downstream (tar
// iteration, desc parsing) is compression-agnostic.
//
// Each package directory inside the archive contains a `desc` file with
// fields like:
//
//   %NAME%
//   firefox
//
//   %BASE%
//   firefox
//
//   %VERSION%
//   149.0.2-1
//
//   %BUILDDATE%
//   1775526658
//
// We walk every enabled repo and build a map of package name to its full
// metadata (build-date + pkgbase). v1.0.4 added the pkgbase field to power
// split-PKGBUILD sibling coupling (Layer A of the pkgbase-coupling fix —
// the bug surfaced 2026-05-25 by the pipewire family).

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use flate2::read::GzDecoder;
use tar::Archive;

const SYNC_DB_DIR: &str = "/var/lib/pacman/sync";
const PACMAN_CONF: &str = "/etc/pacman.conf";

/// Per-package metadata extracted from a sync DB `desc` file.
///
/// `pkgbase` is the value of the `%BASE%` field, identifying the PKGBUILD a
/// package was built from. Multiple split packages share the same pkgbase
/// (e.g., `pipewire`, `libpipewire`, `pipewire-pulse`, ... all have
/// `pkgbase = pipewire`). Arch enforces lockstep for these via `=` version
/// dependencies — that's what the v1.0.4 pkgbase coupling rule leverages.
///
/// `pkgbase` is `None` when `%BASE%` is missing from `desc` — defensive
/// fallback; in current Arch every desc has it.
#[derive(Debug, Clone)]
pub struct PackageDesc {
    pub builddate: u64,
    pub pkgbase: Option<String>,
    /// The `%VERSION%` field (`epoch:pkgver-pkgrel`). v1.0.5 added this to
    /// power the candidate-version guard in hold evaluation: a build date is
    /// only meaningful for the version it belongs to. `None` when `%VERSION%`
    /// is missing — defensive fallback; every real desc has it.
    pub version: Option<String>,
    /// The `%PROVIDES%` field, verbatim — sonames such as `libbluray.so=4-64`
    /// alongside plain virtual-package names. v1.3.1 added this for the soname
    /// coupling rule (issue #13), which compares what a package provides today
    /// against what the pending version will provide. Empty when the field is
    /// absent, which is the common case: most packages provide nothing.
    pub provides: Vec<String>,
    /// v2.1.1 (F-30, #67): the `%DEPENDS%` field, verbatim. The reverse soname
    /// rule reads it to see what a pending version will NEED (`curl` 8.23.0-2
    /// needs `libcrypto.so=4-64`), which only a held package may supply.
    pub depends: Vec<String>,
    /// v2.1.7 (F-41, #76): the `%CONFLICTS%` field, verbatim. A package nog
    /// brings in to keep another one working must not clash with what is here.
    pub conflicts: Vec<String>,
    /// v2.1.7 (F-42, #77): the `%REPLACES%` field, verbatim. A replaced package
    /// leaves in the same step, so nothing has to wait for it.
    pub replaces: Vec<String>,
    /// v1.5.4 (#28): the repository this entry was read from (`core`,
    /// `extra`, `chaotic-aur`, …). The first enabled repository that carries
    /// a name wins, the same order pacman resolves in. `None` for entries
    /// that did not come from a sync database (AUR, Flatpak, Snap dates).
    pub repo: Option<String>,
}

/// Load the full package map (name → PackageDesc) from every enabled sync
/// database. **Cached via `OnceLock`** — first call walks the DBs (~18k
/// packages on a typical Arch install, gzip + zstd decode); subsequent
/// callers within the same process reuse the cached map. This keeps
/// `nog update` from double-walking when both `load_build_dates()` (for
/// hold evaluation) and the new `PkgbaseIndex` (for sibling coupling) need
/// the same data.
pub fn load_packages() -> &'static HashMap<String, PackageDesc> {
    static CACHED: OnceLock<HashMap<String, PackageDesc>> = OnceLock::new();
    CACHED.get_or_init(walk_all_repos)
}

/// Back-compat wrapper: derives the name → build-date map from `load_packages`.
/// Existing callers (`commands::update`, `main::debug_*`) get the same data
/// they had pre-v1.0.4 with no behavior change. New code should call
/// `load_packages` directly to also access pkgbase.
pub fn load_build_dates() -> HashMap<String, u64> {
    load_packages()
        .iter()
        .map(|(name, desc)| (name.clone(), desc.builddate))
        .collect()
}

/// Resolve the `sync/` subdir of checkupdates' private dbpath, mirroring the
/// resolution in the checkupdates script itself: `$CHECKUPDATES_DB` if set,
/// else `${TMPDIR:-/tmp}/checkup-db-<uid>`.
fn checkupdates_sync_dir() -> Option<PathBuf> {
    let base = match std::env::var_os("CHECKUPDATES_DB") {
        Some(p) => PathBuf::from(p),
        None => {
            let tmp = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".to_string());
            PathBuf::from(tmp).join(format!("checkup-db-{}", current_uid()?))
        }
    };
    Some(base.join("sync"))
}

/// Numeric uid via `id -u` — matches the shell `$UID` checkupdates uses,
/// without adding a libc dependency for one syscall.
fn current_uid() -> Option<String> {
    let out = std::process::Command::new("id").arg("-u").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let uid = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if uid.is_empty() { None } else { Some(uid) }
}

fn walk_all_repos() -> HashMap<String, PackageDesc> {
    walk_repos_in(Path::new(SYNC_DB_DIR))
}

fn walk_repos_in(sync_dir: &Path) -> HashMap<String, PackageDesc> {
    walk_repos_counted(sync_dir).0
}

/// v2.1.5 (F-29, #65): a repository whose fresh list came back missing, empty
/// or unreadable. On 2026-10-29 a mirror answered `200 OK` with a 0-byte
/// `extra.db`; checkupdates kept no list for [extra] and nog planned two days
/// from core, multilib and chaotic-aur alone. Every [extra] package was
/// invisible, so none could be held, and the real transaction (pacman's own
/// lists) broke on nvidia-utils.
#[derive(Debug, Clone, PartialEq)]
pub struct ListGap {
    pub repo: String,
    /// "missing", "empty" or "unreadable".
    pub what: &'static str,
    /// The host of the first server pacman.conf names for this repository.
    pub mirror: Option<String>,
}

/// Load package metadata from the sync DBs `checkupdates` just refreshed.
///
/// `checkupdates` (pacman-contrib) syncs the enabled repos into a private
/// dbpath — `$CHECKUPDATES_DB`, defaulting to `${TMPDIR:-/tmp}/checkup-db-<uid>/`
/// — as an unprivileged user, then diffs against the local DB. That private
/// copy is the database snapshot that PRODUCED the pending-update list, while
/// `/var/lib/pacman/sync` only refreshes when root syncs — for `nog update`,
/// during the handoff AFTER hold evaluation. Hold windows must be dated from
/// the same snapshot as the candidates (the 2026-07-06 stale-DB finding), so
/// `nog update` prefers this loader and falls back to `load_packages` only
/// when the directory is missing.
///
/// Returns `None` when the checkupdates dbpath (or its `sync/` subdir)
/// doesn't exist. Not cached — called at most once per `nog update`, right
/// after `checkupdates` has refreshed the directory.
///
/// v2.1.5 (F-29, #65): also returns every enabled repository whose fresh
/// list is missing, empty or unreadable. `nog update` stops on any gap: a plan
/// from part of the shelf looks exactly like a calm one.
pub fn load_fresh_packages_checked() -> Option<(HashMap<String, PackageDesc>, Vec<ListGap>)> {
    let dir = checkupdates_sync_dir()?;
    if !dir.is_dir() {
        return None;
    }
    let (pkgs, gaps) = walk_repos_counted(&dir);
    let conf = fs::read_to_string(PACMAN_CONF).unwrap_or_default();
    let gaps = gaps.into_iter()
        .map(|(repo, what)| {
            let mirror = first_mirror(&conf, &repo, |f| fs::read_to_string(f).ok());
            ListGap { repo, what, mirror }
        })
        .collect();
    Some((pkgs, gaps))
}

/// Pure. The host of the first server pacman.conf gives `repo`: a `Server =`
/// line in its section, or the first `Server =` of a file it `Include`s.
/// `read` reads an included file (a closure, so tests need no disk).
pub fn first_mirror(conf: &str, repo: &str, read: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut inside = false;
    for line in conf.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            if inside {
                break;
            }
            inside = &t[1..t.len() - 1] == repo;
            continue;
        }
        if !inside || t.starts_with('#') {
            continue;
        }
        let Some((key, value)) = t.split_once('=') else { continue };
        let value = value.trim();
        match key.trim() {
            "Server" => return host_of(value),
            "Include" => {
                let text = read(value)?;
                let server = text.lines()
                    .map(str::trim)
                    .filter(|l| !l.starts_with('#'))
                    .filter_map(|l| l.split_once('='))
                    .find(|(k, _)| k.trim() == "Server")
                    .map(|(_, v)| v.trim().to_string());
                if let Some(v) = server {
                    return host_of(&v);
                }
            }
            _ => {}
        }
    }
    None
}

/// Pure. `https://us.mirrors.cicku.me/archlinux/$repo/os/$arch` → `us.mirrors.cicku.me`.
fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let host = rest.split('/').next()?.trim();
    if host.is_empty() { None } else { Some(host.to_string()) }
}

/// Walk every enabled repository's list in `sync_dir`, and name each one that
/// is missing, empty (no file, 0 bytes, or no package inside) or unreadable.
fn walk_repos_counted(sync_dir: &Path) -> (HashMap<String, PackageDesc>, Vec<(String, &'static str)>) {
    let repos = enabled_repos().unwrap_or_else(|e| {
        eprintln!("nog warning: could not read {}: {}", PACMAN_CONF, e);
        eprintln!(
            "nog warning: falling back to scanning every *.db file in {}",
            sync_dir.display()
        );
        fallback_repos_from_disk(sync_dir)
    });
    walk_listed(sync_dir, &repos)
}

/// The walk itself, over a given list of repositories (tests pass their own).
fn walk_listed(sync_dir: &Path, repos: &[String]) -> (HashMap<String, PackageDesc>, Vec<(String, &'static str)>) {
    let mut pkgs: HashMap<String, PackageDesc> = HashMap::new();
    let mut gaps: Vec<(String, &'static str)> = Vec::new();

    for repo in repos {
        let db_path = sync_dir.join(format!("{}.db", repo));
        if !db_path.exists() {
            // Repo is enabled in pacman.conf but we haven't `pacman -Sy`'d yet,
            // or the file is genuinely missing. Not fatal here — the caller
            // decides (F-29: `nog update` stops on it).
            gaps.push((repo.clone(), "missing"));
            continue;
        }
        if fs::metadata(&db_path).map(|m| m.len() == 0).unwrap_or(false) {
            gaps.push((repo.clone(), "empty"));
            continue;
        }

        match read_repo(&db_path) {
            Ok(repo_pkgs) => {
                if repo_pkgs.is_empty() {
                    gaps.push((repo.clone(), "empty"));
                }
                for (name, mut desc) in repo_pkgs {
                    desc.repo = Some(repo.clone());
                    pkgs.entry(name).or_insert(desc);
                }
            }
            Err(e) => {
                eprintln!(
                    "nog warning: could not read sync DB for '{}': {}",
                    repo, e
                );
                gaps.push((repo.clone(), "unreadable"));
            }
        }
    }

    (pkgs, gaps)
}

/// v1.5.6 (#30): how long ago the package lists were last refreshed on THIS
/// machine, in seconds — read from each file's change time (ctime). Since
/// v1.5.7 (F-3, #35) the NEWEST of the enabled repositories' lists: pacman
/// leaves a list it found unchanged untouched, so the newest one is the time
/// of the last refresh. Not its modification time: pacman
/// stamps a downloaded list with the server's time, which can be hours older
/// than the refresh. `None` when a list is missing (a fresh copy of a disc, or
/// a repository never synced), which always means "refresh".
pub fn lists_age_secs() -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    let repos = enabled_repos().ok()?;
    if repos.is_empty() {
        return None;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    let mut newest = u64::MAX;
    for r in repos {
        let meta = fs::metadata(Path::new(SYNC_DB_DIR).join(format!("{}.db", r))).ok()?;
        newest = newest.min(now.saturating_sub(meta.ctime()).max(0) as u64);
    }
    Some(newest)
}

/// v1.5.7 (F-3, #35): where nog records that it last refreshed the package
/// lists AND completed the repository step with them. List age alone cannot
/// tell a finished update from one declined at pacman's own prompt: pacman
/// refreshes the lists before it asks.
fn update_stamp_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(Path::new(&home).join(".local/share/nog/last-update"))
}

/// v2.1.0 (pkg-140): the record for the whole computer (Javier, 2026-10-23: "whole
/// computer, yes"). An update by any user, or by nogForge, vouches for the lists
/// every user sees. The per-user file stays as the fallback where sudo may run
/// pacman only (a timer's rule).
const SYSTEM_STAMP: &str = "/var/lib/nog/last-update";

/// Pure. Of two record ages, the newer (smaller); either may be missing.
pub fn newest_age(a: Option<u64>, b: Option<u64>) -> Option<u64> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    }
}

/// Write the stamp. Best effort: a missing stamp only costs one extra safe
/// update before the next install.
pub fn mark_update_done() {
    // Right after pacman's step sudo still remembers the password, so `-n` never
    // asks; `install -D` creates /var/lib/nog the first time. Where sudo allows
    // pacman only, this fails quietly and the per-user record below is written.
    let system = std::process::Command::new("sudo")
        .args(["-n", "install", "-D", "-m", "644", "/dev/null", SYSTEM_STAMP])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if system {
        return;
    }
    if let Some(p) = update_stamp_path() {
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(&p, "written by nog after a completed repository update\n");
    }
}

/// Seconds since the stamp was written (change time, like the lists), or
/// `None` when nog has no record of a completed update.
pub fn update_stamp_age_secs() -> Option<u64> {
    newest_age(age_of(Path::new(SYSTEM_STAMP)), update_stamp_path().and_then(|p| age_of(&p)))
}

fn age_of(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::metadata(path).ok()?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    Some(now.saturating_sub(meta.ctime()).max(0) as u64)
}

/// v1.5.4 (#28): the enabled repositories, in pacman.conf order, for the
/// summary table. Empty if pacman.conf cannot be read.
pub fn repo_order() -> Vec<String> {
    enabled_repos().unwrap_or_default()
}

/// Read the list of enabled repositories from pacman.conf, preserving order.
/// A repository is declared by a section header like `[extra]` — we ignore
/// the `[options]` section since it's not a repo.
fn enabled_repos() -> Result<Vec<String>, String> {
    let contents = fs::read_to_string(PACMAN_CONF)
        .map_err(|e| format!("{}", e))?;

    let mut repos = Vec::new();
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let name = &trimmed[1..trimmed.len() - 1];
            if !name.is_empty() && name != "options" {
                repos.push(name.to_string());
            }
        }
    }
    Ok(repos)
}

/// Fallback: scan the sync directory directly when pacman.conf is unreadable.
/// Less accurate because we lose repo-priority ordering, but better than
/// failing entirely.
fn fallback_repos_from_disk(sync_dir: &Path) -> Vec<String> {
    let mut repos = Vec::new();
    if let Ok(entries) = fs::read_dir(sync_dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if let Some(repo) = name.strip_suffix(".db") {
                    repos.push(repo.to_string());
                }
            }
        }
    }
    repos
}

/// The compression format used for a particular .db file.
enum Compression {
    Gzip,
    Zstd,
}

/// Sniff the compression format by peeking at the first four magic bytes.
/// Gzip is `1f 8b`, Zstd is `28 b5 2f fd`.
fn detect_compression(file: &mut File) -> Result<Compression, String> {
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)
        .map_err(|e| format!("could not read magic bytes: {}", e))?;
    file.seek(SeekFrom::Start(0))
        .map_err(|e| format!("could not rewind after sniff: {}", e))?;

    if magic[0] == 0x1f && magic[1] == 0x8b {
        Ok(Compression::Gzip)
    } else if magic == [0x28, 0xb5, 0x2f, 0xfd] {
        Ok(Compression::Zstd)
    } else {
        Err(format!(
            "unrecognized compression (magic bytes: {:02x} {:02x} {:02x} {:02x})",
            magic[0], magic[1], magic[2], magic[3]
        ))
    }
}

/// Read one repo's sync database and return a map of package-name -> PackageDesc.
/// Auto-detects gzip or zstd based on the file's magic bytes.
fn read_repo(db_path: &Path) -> Result<HashMap<String, PackageDesc>, String> {
    let mut file = File::open(db_path)
        .map_err(|e| format!("open failed: {}", e))?;

    let compression = detect_compression(&mut file)?;

    // Wrap the file in the appropriate decoder, box it as a trait object so
    // the rest of the function doesn't care which format we're using.
    let decoder: Box<dyn Read> = match compression {
        Compression::Gzip => Box::new(GzDecoder::new(file)),
        Compression::Zstd => Box::new(
            zstd::stream::Decoder::new(file)
                .map_err(|e| format!("zstd decoder init failed: {}", e))?,
        ),
    };

    let mut archive = Archive::new(decoder);

    let mut pkgs: HashMap<String, PackageDesc> = HashMap::new();

    let entries = archive.entries()
        .map_err(|e| format!("archive read failed: {}", e))?;

    for entry in entries {
        let mut entry = entry.map_err(|e| format!("entry read failed: {}", e))?;

        // We only care about `desc` files.
        let path_in_tar = entry.path()
            .map_err(|e| format!("entry path unreadable: {}", e))?
            .to_path_buf();

        let file_name = match path_in_tar.file_name().and_then(|n| n.to_str()) {
            Some(s) => s,
            None => continue,
        };
        if file_name != "desc" {
            continue;
        }

        // The parent directory of `desc` is `<n>-<pkgver>-<pkgrel>`.
        // We read the desc contents to get %NAME%, %BUILDDATE%, %BASE% directly,
        // which is safer than trying to parse name out of the folder string.
        let mut contents = String::new();
        if entry.read_to_string(&mut contents).is_err() {
            // Desc files are always UTF-8 text; if one isn't, something is
            // genuinely wrong with this DB entry — skip it and move on.
            continue;
        }

        if let Some((name, desc)) = parse_desc(&contents) {
            pkgs.insert(name, desc);
        }
    }

    Ok(pkgs)
}

/// Parse the key fields we care about out of a desc file.
///
/// Format is a series of `%KEY%` lines followed by one or more value lines,
/// separated by blank lines. We read `%NAME%`, `%BUILDDATE%`, `%BASE%`,
/// `%VERSION%`, `%PROVIDES%` and `%DEPENDS%`.
///
/// `%PROVIDES%` and `%DEPENDS%` are the **multi-value** fields: a package can
/// provide or need any number of sonames, so their branches consume lines
/// until a blank one rather than taking a single value.
///
/// Returns `None` if `%NAME%` or `%BUILDDATE%` is missing (we need both for
/// any useful classification). `%BASE%` and `%VERSION%` are optional —
/// defensive fallback for non-standard desc files; in practice every Arch
/// package has both.
fn parse_desc(contents: &str) -> Option<(String, PackageDesc)> {
    let mut name: Option<String> = None;
    let mut date: Option<u64> = None;
    let mut pkgbase: Option<String> = None;
    let mut version: Option<String> = None;
    let mut provides: Vec<String> = Vec::new();
    let mut depends: Vec<String> = Vec::new();
    let mut conflicts: Vec<String> = Vec::new();
    let mut replaces: Vec<String> = Vec::new();

    let mut lines = contents.lines();
    while let Some(line) = lines.next() {
        match line.trim() {
            "%NAME%" => {
                if let Some(v) = lines.next() {
                    name = Some(v.trim().to_string());
                }
            }
            "%VERSION%" => {
                if let Some(v) = lines.next() {
                    let trimmed = v.trim();
                    if !trimmed.is_empty() {
                        version = Some(trimmed.to_string());
                    }
                }
            }
            "%BUILDDATE%" => {
                if let Some(v) = lines.next() {
                    if let Ok(n) = v.trim().parse::<u64>() {
                        date = Some(n);
                    }
                }
            }
            "%PROVIDES%" => {
                for v in lines.by_ref() {
                    let trimmed = v.trim();
                    if trimmed.is_empty() {
                        break;
                    }
                    provides.push(trimmed.to_string());
                }
            }
            "%DEPENDS%" => {
                for v in lines.by_ref() {
                    let trimmed = v.trim();
                    if trimmed.is_empty() {
                        break;
                    }
                    depends.push(trimmed.to_string());
                }
            }
            "%CONFLICTS%" => {
                for v in lines.by_ref() {
                    let trimmed = v.trim();
                    if trimmed.is_empty() {
                        break;
                    }
                    conflicts.push(trimmed.to_string());
                }
            }
            "%REPLACES%" => {
                for v in lines.by_ref() {
                    let trimmed = v.trim();
                    if trimmed.is_empty() {
                        break;
                    }
                    replaces.push(trimmed.to_string());
                }
            }
            "%BASE%" => {
                if let Some(v) = lines.next() {
                    let trimmed = v.trim();
                    if !trimmed.is_empty() {
                        pkgbase = Some(trimmed.to_string());
                    }
                }
            }
            _ => {}
        }
    }

    match (name, date) {
        (Some(n), Some(d)) => {
            Some((n, PackageDesc { builddate: d, pkgbase, version, provides, depends, conflicts, replaces, repo: None }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gzip list holding one package per name (the shape Arch serves).
    fn write_db(path: &Path, names: &[&str]) {
        let gz = flate2::write::GzEncoder::new(File::create(path).unwrap(), flate2::Compression::fast());
        let mut tar = tar::Builder::new(gz);
        for n in names {
            let desc = format!("%NAME%\n{n}\n\n%VERSION%\n1.0-1\n\n%BASE%\n{n}\n\n%BUILDDATE%\n1783600000\n");
            let mut h = tar::Header::new_gnu();
            h.set_size(desc.len() as u64);
            h.set_mode(0o644);
            h.set_cksum();
            tar.append_data(&mut h, format!("{n}-1.0-1/desc"), desc.as_bytes()).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
    }

    fn repos(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn an_empty_extra_list_is_named_not_planned_around() {
        // The 2026-10-29 shape: core and multilib fine, extra served as 0 bytes.
        let dir = std::env::temp_dir().join(format!("nog-f29-empty-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        write_db(&dir.join("core.db"), &["linux-api-headers"]);
        fs::write(dir.join("extra.db"), b"").unwrap();
        write_db(&dir.join("multilib.db"), &["lib32-nvidia-utils"]);
        let (pkgs, gaps) = walk_listed(&dir, &repos(&["core", "extra", "multilib"]));
        assert_eq!(gaps, vec![("extra".to_string(), "empty")]);
        assert!(pkgs.contains_key("lib32-nvidia-utils"), "the others still read");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_or_packageless_list_is_a_gap_too() {
        // What checkupdates actually left: no extra.db at all. And a list that
        // opens fine but carries no package is no better.
        let dir = std::env::temp_dir().join(format!("nog-f29-missing-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        write_db(&dir.join("core.db"), &["glibc"]);
        write_db(&dir.join("multilib.db"), &[]);
        fs::write(dir.join("junk.db"), b"<html>not a list</html>").unwrap();
        let (_, gaps) = walk_listed(&dir, &repos(&["core", "extra", "multilib", "junk"]));
        assert_eq!(gaps, vec![
            ("extra".to_string(), "missing"),
            ("multilib".to_string(), "empty"),
            ("junk".to_string(), "unreadable"),
        ]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn full_lists_leave_no_gap() {
        let dir = std::env::temp_dir().join(format!("nog-f29-full-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        write_db(&dir.join("core.db"), &["glibc"]);
        write_db(&dir.join("extra.db"), &["nvidia-utils", "linux-zen"]);
        let (pkgs, gaps) = walk_listed(&dir, &repos(&["core", "extra"]));
        assert!(gaps.is_empty());
        assert_eq!(pkgs.len(), 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_mirror_is_read_from_the_repos_own_server_or_include() {
        let conf = "[options]\nHoldPkg = pacman\n\n[core]\nInclude = /etc/pacman.d/mirrorlist\n\n\
[extra]\n# Server = https://old.example/$repo\nInclude = /etc/pacman.d/mirrorlist\n\n\
[chaotic-aur]\nServer = https://cdn-mirror.chaotic.cx/$repo/$arch\n";
        let list = "## sorted by reflector\n#Server = https://commented.example/$repo/os/$arch\n\
Server = https://us.mirrors.cicku.me/archlinux/$repo/os/$arch\nServer = https://mirrors.logal.dev/archlinux/$repo/os/$arch\n";
        let read = |f: &str| if f == "/etc/pacman.d/mirrorlist" { Some(list.to_string()) } else { None };
        assert_eq!(first_mirror(conf, "extra", read).as_deref(), Some("us.mirrors.cicku.me"));
        assert_eq!(first_mirror(conf, "chaotic-aur", read).as_deref(), Some("cdn-mirror.chaotic.cx"));
        assert_eq!(first_mirror(conf, "multilib", read), None, "a repo not in the file names no mirror");
        assert_eq!(first_mirror(conf, "core", |_| None), None, "an unreadable include names none, never a guess");
    }

    #[test]
    fn the_newest_record_wins_whoever_wrote_it() {
        assert_eq!(newest_age(Some(7200), Some(60)), Some(60), "a user's newer record wins over an older system one");
        assert_eq!(newest_age(Some(60), Some(7200)), Some(60));
        assert_eq!(newest_age(None, Some(300)), Some(300), "no system record yet: the user's");
        assert_eq!(newest_age(Some(300), None), Some(300));
        assert_eq!(newest_age(None, None), None);
    }

    const DESC: &str = "\
%NAME%
lib32-brotli

%VERSION%
1.2.0-2

%BASE%
lib32-brotli

%BUILDDATE%
1783600000
";

    #[test]
    fn parse_desc_reads_all_fields() {
        let (name, desc) = parse_desc(DESC).expect("desc should parse");
        assert_eq!(name, "lib32-brotli");
        assert_eq!(desc.builddate, 1783600000);
        assert_eq!(desc.pkgbase.as_deref(), Some("lib32-brotli"));
        assert_eq!(desc.version.as_deref(), Some("1.2.0-2"));
    }

    #[test]
    fn parse_desc_tolerates_missing_version_and_base() {
        let contents = "%NAME%\nghost\n\n%BUILDDATE%\n1000\n";
        let (name, desc) = parse_desc(contents).expect("desc should parse");
        assert_eq!(name, "ghost");
        assert_eq!(desc.builddate, 1000);
        assert_eq!(desc.pkgbase, None);
        assert_eq!(desc.version, None);
    }

    #[test]
    fn parse_desc_requires_name_and_builddate() {
        assert!(parse_desc("%NAME%\nonly-name\n").is_none());
        assert!(parse_desc("%BUILDDATE%\n1000\n").is_none());
    }

    #[test]
    fn parse_desc_reads_depends_without_swallowing_the_next_field() {
        // curl 8.23.0-2 as the core database carries it (F-30, #67).
        let contents = "%NAME%\ncurl\n\n%VERSION%\n8.23.0-2\n\n%DEPENDS%\nopenssl\nlibcrypto.so=4-64\nlibssl.so=4-64\n\n%CONFLICTS%\ncurl-old\n\n%REPLACES%\ncurl-older\n\n%PROVIDES%\nlibcurl.so=4-64\n\n%BUILDDATE%\n1792846868\n";
        let (_, desc) = parse_desc(contents).expect("desc should parse");
        assert_eq!(desc.depends, vec!["openssl", "libcrypto.so=4-64", "libssl.so=4-64"]);
        assert_eq!(desc.provides, vec!["libcurl.so=4-64"]);
        assert_eq!(desc.conflicts, vec!["curl-old"]);
        assert_eq!(desc.replaces, vec!["curl-older"]);
        assert_eq!(desc.builddate, 1792846868);
    }
}
