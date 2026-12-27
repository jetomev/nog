//! Updates that cannot sit beside something that stays installed
//! (v2.1.7, F-42, #77).
//!
//! Seen on 2026-12-25: `xf86-input-libinput` 1.5.0-3, rebuilt for the X server
//! 26.1, was Ready while `xorg-server` 26.1 itself was still Held. pacman
//! refused the whole update of 86 packages:
//!
//! ```text
//! xf86-input-libinput-1.5.0-3 and xorg-server-21.1.26-1 are in conflict
//! (X-ABI-XINPUT_VERSION). Remove xorg-server? [y/N]
//! ```
//!
//! The driver says it only through `%CONFLICTS%`: `X-ABI-XINPUT_VERSION<26`,
//! where the installed server provides 24.4 and the held one 26.0. Every other
//! rule reads libraries, needs and pins, so none of them saw it. The installed
//! driver says the same thing upwards (`>=25`), so a Ready server with a Held
//! driver would be refused as well: both directions are read.
//!
//! Only a package that *stays* counts. Two packages moving in the same run are
//! checked by pacman at their new versions, as the repositories mean them.
//! Everything here is pure: `conflict_demotions` joins the fixpoint chain.

use std::collections::{HashMap, HashSet};

use crate::arrivals::package_satisfies;
use crate::holds::{dep_name, longest_held, CouplingPkg, SonameData};

/// One Ready update that pacman would refuse beside a package that stays.
#[derive(Debug, Clone, PartialEq)]
pub struct Clash {
    pub package: String,
    /// The package that stays, the one the held row names.
    pub with: String,
    /// `with` has an update of its own on hold, so the two can go in together.
    pub together: bool,
}

/// The names a package answers to: its own and everything it provides.
fn names<'a>(name: &'a str, provides: Option<&'a Vec<String>>) -> HashSet<&'a str> {
    provides.into_iter().flatten().map(|p| dep_name(p)).chain(std::iter::once(name)).collect()
}

/// Every Ready update that clashes with a package that stays installed.
pub fn clashes(ready: &[CouplingPkg], held: &[CouplingPkg], data: &SonameData) -> Vec<Clash> {
    if ready.is_empty() || data.installed_provides.is_empty() {
        return Vec::new();
    }
    // Moving in pacman's step: installed, and from a repository. An AUR package
    // is built after pacman has finished, so until then it stays as it is.
    let moving: HashMap<&str, &CouplingPkg> = ready
        .iter()
        .filter(|p| data.new_built.contains_key(&p.name) && data.installed_provides.contains_key(&p.name))
        .map(|p| (p.name.as_str(), p))
        .collect();
    let on_hold: HashSet<&str> = held.iter().map(|h| h.name.as_str()).collect();

    // A package the repositories replace leaves in this same step, unless it is
    // held: pacman does not replace what it is told to ignore.
    let mut replaced: HashMap<&str, Vec<&str>> = HashMap::new();
    for entry in data.new_replaces.values().flatten() {
        replaced.entry(dep_name(entry)).or_default().push(entry);
    }
    let version = |p: &str| data.installed_versions.get(p).map(String::as_str);
    let leaves = |p: &str| {
        !on_hold.contains(p)
            && replaced.get(p).is_some_and(|l| l.iter().any(|r| package_satisfies(p, version(p), None, r)))
    };
    let stays = |p: &str| !moving.contains_key(p) && !leaves(p);

    // Who answers to a name now, and what the packages here refuse to sit beside.
    let mut here: HashMap<&str, Vec<&str>> = HashMap::new();
    for (p, provides) in &data.installed_provides {
        for n in names(p, Some(provides)) {
            here.entry(n).or_default().push(p);
        }
    }
    let mut refused: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    for (p, list) in &data.installed_conflicts {
        for c in list {
            refused.entry(dep_name(c)).or_default().push((p, c));
        }
    }

    let mut out = Vec::new();
    for cand in ready.iter().filter(|c| moving.contains_key(c.name.as_str())) {
        let provides = data.new_provides.get(&cand.name);
        let mut with: Vec<&str> = Vec::new();
        for c in data.new_conflicts.get(&cand.name).into_iter().flatten() {
            with.extend(here.get(dep_name(c)).into_iter().flatten().filter(|p| {
                package_satisfies(p, version(p), data.installed_provides.get(**p), c)
            }));
        }
        for n in names(&cand.name, provides) {
            with.extend(refused.get(n).into_iter().flatten()
                .filter(|(_, c)| package_satisfies(&cand.name, Some(&cand.new_version), provides, c))
                .map(|(p, _)| *p));
        }
        with.retain(|p| *p != cand.name && stays(p));
        with.sort_unstable();
        with.dedup();
        let Some(first) = with.first() else { continue };
        // The other rules' partner choice: a held one lends its countdown,
        // otherwise the first by name (`blocked by`).
        let partners: Vec<&CouplingPkg> = held.iter().filter(|h| with.contains(&h.name.as_str())).collect();
        let partner = longest_held(&partners);
        out.push(Clash {
            package: cand.name.clone(),
            with: partner.map(|h| h.name.clone()).unwrap_or_else(|| first.to_string()),
            together: partner.is_some(),
        });
    }
    out
}

/// The rule in the fixpoint chain: a Ready update that clashes with a package
/// that stays installed waits with it.
pub fn conflict_demotions(ready: &[CouplingPkg], held: &[CouplingPkg], data: &SonameData) -> Vec<(String, String)> {
    clashes(ready, held, data).into_iter().map(|c| (c.package, c.with)).collect()
}

/// Why a held update waits, when a clash is the reason its row names `partner`:
/// the question asked again with that one update added to Ready.
pub fn why_held(cand: &CouplingPkg, partner: &str, ready: &[CouplingPkg], held: &[CouplingPkg], data: &SonameData) -> Option<Clash> {
    let mut with: Vec<CouplingPkg> = ready.to_vec();
    with.push(cand.clone());
    let rest: Vec<CouplingPkg> = held.iter().filter(|h| h.name != cand.name).cloned().collect();
    clashes(&with, &rest, data).into_iter().find(|c| c.package == cand.name && c.with == partner)
}

/// The words for updates that wait because of a clash.
pub fn clash_lines(clashes: &[Clash]) -> Vec<String> {
    let mut lines = Vec::new();
    for c in clashes {
        lines.push(format!("{} waits: its new version cannot be installed beside the {} you have.", c.package, c.with));
        lines.push(if c.together {
            format!("  It waits for {}, which is still on hold.", c.with)
        } else {
            format!("  {} has no update of its own yet.", c.with)
        });
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up(name: &str, old: &str, new: &str, remaining: u64) -> CouplingPkg {
        CouplingPkg { name: name.into(), old_version: old.into(), new_version: new.into(), pkgbase: None, remaining }
    }

    fn list(l: &[&str]) -> Vec<String> {
        l.iter().map(|s| s.to_string()).collect()
    }

    fn installed(d: &mut SonameData, name: &str, version: &str, provides: &[&str], conflicts: &[&str]) {
        d.installed_versions.insert(name.into(), version.into());
        d.installed_provides.insert(name.into(), list(provides));
        d.installed_conflicts.insert(name.into(), list(conflicts));
    }

    fn repo(d: &mut SonameData, name: &str, version: &str, provides: &[&str], conflicts: &[&str]) {
        d.new_versions.insert(name.into(), version.into());
        d.new_built.insert(name.into(), 100);
        d.new_provides.insert(name.into(), list(provides));
        d.new_conflicts.insert(name.into(), list(conflicts));
    }

    /// The desktop of 2026-12-25, field by field.
    fn xorg() -> (CouplingPkg, CouplingPkg, SonameData) {
        let mut d = SonameData::default();
        installed(&mut d, "xf86-input-libinput", "1.5.0-1", &[],
            &["xorg-server<1.19.0", "X-ABI-XINPUT_VERSION<24", "X-ABI-XINPUT_VERSION>=25"]);
        installed(&mut d, "xorg-server", "21.1.26-1",
            &["X-ABI-VIDEODRV_VERSION=25.2", "X-ABI-XINPUT_VERSION=24.4", "X-ABI-EXTENSION_VERSION=10.0", "x-server"], &[]);
        installed(&mut d, "sddm", "0.21.0-7", &[], &[]);
        repo(&mut d, "xf86-input-libinput", "1.5.0-3", &[],
            &["xorg-server<1.19.0", "X-ABI-XINPUT_VERSION<26", "X-ABI-XINPUT_VERSION>=27"]);
        repo(&mut d, "xorg-server", "26.1.0-4",
            &["X-ABI-VIDEODRV_VERSION=28.0", "X-ABI-XINPUT_VERSION=26.0", "X-ABI-EXTENSION_VERSION=11.0", "x-server"], &[]);
        (up("xf86-input-libinput", "1.5.0-1", "1.5.0-3", 0), up("xorg-server", "21.1.26-1", "26.1.0-4", 9), d)
    }

    fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn a_ready_driver_waits_with_the_held_server() {
        let (driver, server, d) = xorg();
        assert_eq!(conflict_demotions(&[driver], &[server], &d), pairs(&[("xf86-input-libinput", "xorg-server")]));
    }

    #[test]
    fn a_ready_server_waits_with_the_held_driver() {
        // Said only by the driver that is installed today.
        let (driver, server, d) = xorg();
        assert_eq!(conflict_demotions(&[server], &[driver], &d), pairs(&[("xorg-server", "xf86-input-libinput")]));
    }

    #[test]
    fn together_nothing_waits() {
        let (driver, server, d) = xorg();
        assert_eq!(conflict_demotions(&[driver, server], &[], &d), vec![]);
    }

    #[test]
    fn a_driver_for_the_installed_server_moves_alone() {
        let (driver, server, mut d) = xorg();
        d.new_conflicts.insert("xf86-input-libinput".into(), list(&["X-ABI-XINPUT_VERSION<24", "X-ABI-XINPUT_VERSION>=25"]));
        assert_eq!(conflict_demotions(&[driver], &[server], &d), vec![]);
    }

    #[test]
    fn the_whole_chain_settles_it() {
        let (driver, server, d) = xorg();
        let out = crate::holds::coupling_demotions(&[driver], &[server], &d);
        assert_eq!(out, pairs(&[("xf86-input-libinput", "xorg-server")]));
    }

    #[test]
    fn a_blocker_without_an_update_is_named() {
        let (driver, _, d) = xorg();
        let c = clashes(&[driver], &[], &d);
        assert_eq!(c, vec![Clash { package: "xf86-input-libinput".into(), with: "xorg-server".into(), together: false }]);
        assert!(clash_lines(&c)[1].contains("no update of its own"));
    }

    #[test]
    fn a_package_never_clashes_with_itself() {
        // `foo` provides and conflicts with the same name: the usual shape of
        // `foo-git`, and of a package replacing its older self.
        let mut d = SonameData::default();
        installed(&mut d, "foo-git", "1-1", &["foo"], &["foo"]);
        repo(&mut d, "foo-git", "2-1", &["foo"], &["foo"]);
        assert_eq!(conflict_demotions(&[up("foo-git", "1-1", "2-1", 0)], &[], &d), vec![]);
    }

    #[test]
    fn a_replaced_package_blocks_nothing_unless_it_is_held() {
        let mut d = SonameData::default();
        installed(&mut d, "new-tool", "1-1", &[], &[]);
        installed(&mut d, "old-tool", "1-1", &[], &[]);
        repo(&mut d, "new-tool", "2-1", &[], &["old-tool"]);
        let cand = up("new-tool", "1-1", "2-1", 0);
        assert_eq!(conflict_demotions(&[cand.clone()], &[], &d), pairs(&[("new-tool", "old-tool")]));
        d.new_replaces.insert("new-tool".into(), list(&["old-tool"]));
        assert_eq!(conflict_demotions(&[cand.clone()], &[], &d), vec![]);
        assert_eq!(conflict_demotions(&[cand], &[up("old-tool", "1-1", "1-2", 3)], &d), pairs(&[("new-tool", "old-tool")]));
    }

    #[test]
    fn an_aur_update_is_not_judged_here() {
        let (driver, server, mut d) = xorg();
        d.new_built.remove("xf86-input-libinput");
        assert_eq!(conflict_demotions(&[driver], &[server], &d), vec![]);
    }

    #[test]
    fn an_unreadable_local_database_holds_nothing() {
        let (driver, server, mut d) = xorg();
        d.installed_provides.clear();
        assert_eq!(conflict_demotions(&[driver], &[server], &d), vec![]);
    }

    #[test]
    fn why_held_answers_only_for_the_named_partner() {
        let (driver, server, d) = xorg();
        let held = [driver.clone(), server];
        let c = why_held(&driver, "xorg-server", &[], &held, &d).expect("the clash");
        assert!(c.together);
        assert_eq!(why_held(&driver, "sddm", &[], &held, &d), None);
    }

    /// Nothing on a healthy system may clash with what is beside it: every
    /// installed package, against every other, with today's own conflicts.
    /// Read only.
    #[test]
    #[ignore = "live: reads this machine's package database"]
    fn the_installed_system_has_no_clash() {
        let mut d = SonameData::default();
        let mut ready = Vec::new();
        for (n, i) in crate::local_db::load_installed() {
            ready.push(up(&n, &i.version, &i.version, 0));
            repo(&mut d, &n, &i.version, &[], &[]);
            d.new_provides.insert(n.clone(), i.provides.clone());
            d.new_conflicts.insert(n.clone(), i.conflicts.clone());
            d.installed_versions.insert(n.clone(), i.version);
            d.installed_provides.insert(n.clone(), i.provides);
            d.installed_conflicts.insert(n, i.conflicts);
        }
        assert!(ready.len() > 100);
        let found: Vec<Clash> = ready.iter().flat_map(|p| clashes(std::slice::from_ref(p), &[], &d)).collect();
        println!("{} packages, clashes: {found:?}", ready.len());
        assert!(found.is_empty());
    }
}
