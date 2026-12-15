//! v2.1.5 (F-36, #66): nog's own settings files, left by pacman as `.pacnew` or `.pacsave`.
//!
//! A user-editable file in `backup=` (tier-pins.toml, nog.conf, sources.toml, locks.toml)
//! is never overwritten on upgrade: pacman keeps the user's copy and parks the package's
//! new default beside it as `<file>.pacnew`. On removal (or a file dropped from `backup=`)
//! it keeps the user's edited copy as `<file>.pacsave`. Both are correct packaging, and
//! both were silent: on 2026-10-23 a `tier-pins.toml.pacnew` sat beside KognogOS's own
//! list for eight days, found by hand, and "merge the .pacnew" would have dropped the
//! nvidia drivers out of Tier 1. nog is the one program that knows what these files are,
//! so it says so, after an update and in `nog status`.

use std::collections::BTreeSet;
use std::path::Path;

/// nog's own settings folder.
pub const DIR: &str = "/etc/nog";

#[derive(Debug, Clone, PartialEq)]
pub struct Parked {
    /// The settings file in use, e.g. `/etc/nog/tier-pins.toml`.
    pub file: String,
    /// The parked copy, e.g. `/etc/nog/tier-pins.toml.pacnew`.
    pub parked: String,
    /// true: `.pacnew` (the package's new default); false: `.pacsave` (your old copy).
    pub is_new_default: bool,
}

/// Every `.pacnew` / `.pacsave` in `dir`, sorted by name. A missing folder is none.
pub fn find_in(dir: &Path) -> Vec<Parked> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<Parked> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let (base, is_new) = if let Some(b) = name.strip_suffix(".pacnew") {
                (b.to_string(), true)
            } else if let Some(b) = name.strip_suffix(".pacsave") {
                (b.to_string(), false)
            } else {
                return None;
            };
            Some(Parked {
                file: dir.join(&base).to_string_lossy().to_string(),
                parked: dir.join(&name).to_string_lossy().to_string(),
                is_new_default: is_new,
            })
        })
        .collect();
    out.sort_by(|a, b| a.parked.cmp(&b.parked));
    out
}

/// The packages a tier list protects: every name in a `packages` list of any tier,
/// and how many of them are in Tier 1. None if the text is not a tier list.
pub fn tier_counts(text: &str) -> Option<(BTreeSet<String>, usize)> {
    let v: toml::Value = toml::from_str(text).ok()?;
    let t = v.as_table()?;
    let mut all = BTreeSet::new();
    let mut tier1 = 0;
    let mut any = false;
    for (key, section) in t {
        let Some(list) = section.get("packages").and_then(|p| p.as_array()) else { continue };
        any = true;
        for name in list.iter().filter_map(|n| n.as_str()) {
            if all.insert(name.to_string()) && key == "tier1" {
                tier1 += 1;
            }
        }
    }
    any.then_some((all, tier1))
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// The plain lines for one parked file. `read` returns a file's text (tests pass their own).
pub fn lines_for(p: &Parked, read: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let short = Path::new(&p.file).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut out = Vec::new();
    if p.is_new_default {
        out.push(format!(
            "nog left its new default {} next to yours, as {}. Yours is kept and still in use.",
            short, p.parked
        ));
        if short == "tier-pins.toml" {
            if let (Some(yours), Some(new)) = (read(&p.file).and_then(|t| tier_counts(&t)), read(&p.parked).and_then(|t| tier_counts(&t))) {
                out.push(format!(
                    "Yours protects {} package{} ({} in Tier 1); the new default protects {} ({} in Tier 1).",
                    yours.0.len(), plural(yours.0.len()), yours.1, new.0.len(), new.1
                ));
                let only_yours = yours.0.difference(&new.0).count();
                if only_yours > 0 {
                    out.push(format!(
                        "Copying the new default over yours would stop protecting {} package{} only your list names.",
                        only_yours, plural(only_yours)
                    ));
                }
            }
        }
        out.push("If yours is on purpose, there is nothing to do. To see the difference:".to_string());
        out.push(format!("  diff {} {}", p.file, p.parked));
    } else {
        out.push(format!(
            "A saved copy of your earlier {} is kept as {}. The {} in use now is the package's.",
            short, p.parked, short
        ));
        out.push("If you had changed it on purpose, your changes are in the saved copy. To see the difference:".to_string());
        out.push(format!("  diff {} {}", p.parked, p.file));
    }
    out
}

/// One (title, lines) notice per parked file in nog's own folder; none when there is none.
pub fn notices() -> Vec<(&'static str, Vec<String>)> {
    find_in(Path::new(DIR))
        .into_iter()
        .map(|p| {
            let title = if p.is_new_default { "nog's new default settings are waiting beside yours" } else { "A saved copy of your old nog settings" };
            (title, lines_for(&p, |f| std::fs::read_to_string(f).ok()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const OURS: &str = "[tier1]\npackages = [\"linux\", \"nvidia-open-dkms\", \"nvidia-utils\"]\n[tier2]\npackages = [\"plasma-desktop\", \"kwin\"]\n";
    const NEW: &str = "[tier1]\nmanual_signoff = false\npackages = [\"linux\", \"glibc\"]\n[tier2]\npackages = [\"pipewire\"]\n";

    fn dir_with(files: &[(&str, &str)]) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("nog-f36-{}-{}", std::process::id(), files.len() * 7 + files.first().map(|f| f.0.len()).unwrap_or(0)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for (n, t) in files {
            std::fs::write(d.join(n), t).unwrap();
        }
        d
    }

    #[test]
    fn the_parked_tier_list_is_named_counted_and_kept() {
        let d = dir_with(&[("tier-pins.toml", OURS), ("tier-pins.toml.pacnew", NEW), ("nog.conf", "x")]);
        let found = find_in(&d);
        assert_eq!(found.len(), 1, "only the parked copy, not the files in use");
        assert!(found[0].is_new_default);
        let lines = lines_for(&found[0], |f| std::fs::read_to_string(f).ok()).join("\n");
        assert!(lines.contains("new default tier-pins.toml next to yours"), "{lines}");
        assert!(lines.contains("Yours is kept and still in use"), "{lines}");
        assert!(lines.contains("Yours protects 5 packages (3 in Tier 1); the new default protects 3 (2 in Tier 1)"), "{lines}");
        assert!(lines.contains("stop protecting 4 packages only your list names"), "{lines}");
        assert!(lines.contains("nothing to do"), "{lines}");
        assert!(lines.contains("diff "), "{lines}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_saved_copy_and_other_files_read_plainly_and_nothing_means_nothing() {
        let d = dir_with(&[("sources.toml", "aur = true"), ("sources.toml.pacsave", "aur = false"), ("nog.conf.pacnew", "x"), ("tier-pins.toml.bak-20261022", "x")]);
        let found = find_in(&d);
        assert_eq!(found.iter().map(|p| p.parked.rsplit('/').next().unwrap().to_string()).collect::<Vec<_>>(), vec!["nog.conf.pacnew", "sources.toml.pacsave"]);
        let saved = lines_for(&found[1], |_| None).join("\n");
        assert!(saved.contains("A saved copy of your earlier sources.toml"), "{saved}");
        assert!(saved.contains("in use now is the package's"), "{saved}");
        let conf = lines_for(&found[0], |_| None).join("\n");
        assert!(conf.contains("new default nog.conf next to yours"), "{conf}");
        assert!(!conf.contains("protects"), "only the tier list gets counts: {conf}");
        let _ = std::fs::remove_dir_all(&d);
        assert!(find_in(&std::env::temp_dir().join("nog-f36-no-such-folder")).is_empty());
    }

    #[test]
    fn tier_counts_reads_only_tier_lists() {
        assert_eq!(tier_counts(OURS).map(|(a, t)| (a.len(), t)), Some((5, 3)));
        assert_eq!(tier_counts("aur = true\n"), None);
        assert_eq!(tier_counts("not toml ["), None);
    }
}
