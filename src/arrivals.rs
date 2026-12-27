//! Names an update takes away, and the packages that bring them back
//! (v2.1.7, F-41, #76).
//!
//! Seen on 2026-12-21: `dotnet-runtime` 10 -> 11 no longer provides the name
//! `dotnet-runtime-10.0`, which the installed `pinta` depends on. pacman
//! refused the whole update of 13 packages:
//!
//! ```text
//! installing dotnet-runtime (11.0.1.sdk101-1) breaks dependency
//! 'dotnet-runtime-10.0' required by pinta
//! ```
//!
//! Arch had moved .NET 10 into a new package of exactly that name, but nothing
//! told pacman to install it, and nog's rules only followed library versions
//! (sonames) and exact pins. Bringing it in afterwards or beforehand does not
//! work either: it has to be the same transaction.
//!
//! So for every Ready update that takes away a name something still needs:
//!
//! * the packages needing it are all held, and their own new versions stop
//!   needing it: wait with them;
//! * one repository package brings the name back and can go in: it **arrives**
//!   in the same pacman step, and nog says so before asking;
//! * it could, but only together with a held package: wait with that one;
//! * otherwise: wait, blocked by the package that needs the name.
//!
//! Library versions (`libfoo.so=3-64`) stay with the soname rules in `holds`.
//! Everything here is pure: `lost_name_demotions` joins the fixpoint chain, and
//! `arrivals` is read once the buckets have settled.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::cache::vercmp;
use crate::holds::{dep_name, is_soname, is_versioned, longest_held, series, soname_set, CouplingPkg, SonameData, LINCHPINS};

/// A new package that comes in so an installed one keeps working.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrival {
    /// The package that comes in (`dotnet-runtime-10.0`).
    pub package: String,
    pub version: String,
    /// The name it brings back, as the dependency is written.
    pub need: String,
    /// The installed packages that need that name, sorted.
    pub needed_by: Vec<String>,
    /// The update that takes the name away (`dotnet-runtime`).
    pub dropped_by: String,
}

/// What happens to a Ready update that takes a needed name away.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// This package comes in with it.
    Arrives(String),
    /// It moves together with this held package.
    WaitsWith(String),
    /// Nothing nog may choose brings the name back. The packages that could,
    /// when there is more than one: picking between them is the user's call.
    Blocked(Vec<String>),
}

/// One name one Ready update takes away from installed packages.
#[derive(Debug, Clone, PartialEq)]
pub struct Lost {
    pub package: String,
    pub need: String,
    pub needed_by: Vec<String>,
    pub answer: Answer,
}

impl Lost {
    /// The package the held row names.
    fn partner(&self) -> Option<&str> {
        match &self.answer {
            Answer::Arrives(_) => None,
            Answer::WaitsWith(h) => Some(h),
            Answer::Blocked(_) => self.needed_by.first().map(String::as_str),
        }
    }
}

/// Pure. Does `have` satisfy the version part of `need`? pacman's rules: a need
/// without a version takes anything, one with a version needs a version to
/// compare, and a missing pkgrel on either side matches every pkgrel.
fn version_satisfies(have: Option<&str>, need: &str) -> bool {
    let constraint = &need[dep_name(need).len()..];
    if constraint.is_empty() {
        return true;
    }
    let Some(have) = have else { return false };
    let wanted = constraint.trim_start_matches(['<', '>', '=']);
    let order = vercmp(have, wanted);
    match &constraint[..constraint.len() - wanted.len()] {
        "=" => order == Ordering::Equal,
        ">=" => order != Ordering::Less,
        "<=" => order != Ordering::Greater,
        ">" => order == Ordering::Greater,
        "<" => order == Ordering::Less,
        _ => false,
    }
}

/// Pure. Does a `%PROVIDES%` entry satisfy a dependency?
fn provide_satisfies(provide: &str, need: &str) -> bool {
    dep_name(provide) == dep_name(need)
        && version_satisfies(provide.split_once('=').map(|(_, v)| v), need)
}

/// Does a package satisfy a need, by its own name and version or by a provide?
/// An unknown version of its own is taken to fit: nog holds nothing on a guess.
pub(crate) fn package_satisfies(name: &str, version: Option<&str>, provides: Option<&Vec<String>>, need: &str) -> bool {
    (name == dep_name(need) && (version.is_none() || version_satisfies(version, need)))
        || provides.is_some_and(|l| l.iter().any(|p| provide_satisfies(p, need)))
}

/// The system as pacman's step would leave it: Ready repository packages at
/// their new versions, everything else as it is. An AUR package counts as
/// staying, because it is built after pacman has finished.
struct After<'a> {
    moving: HashMap<&'a str, &'a CouplingPkg>,
    held: &'a [CouplingPkg],
    data: &'a SonameData,
}

impl<'a> After<'a> {
    fn new(ready: &'a [CouplingPkg], held: &'a [CouplingPkg], data: &'a SonameData) -> Self {
        let moving = ready
            .iter()
            .filter(|p| data.new_built.contains_key(&p.name) && data.installed_provides.contains_key(&p.name))
            .map(|p| (p.name.as_str(), p))
            .collect();
        After { moving, held, data }
    }

    fn package_provides(&self, name: &str, need: &str) -> bool {
        match self.moving.get(name) {
            Some(p) => package_satisfies(name, Some(&p.new_version), self.data.new_provides.get(name), need),
            None => package_satisfies(
                name,
                self.data.installed_versions.get(name).map(String::as_str),
                self.data.installed_provides.get(name),
                need,
            ),
        }
    }

    fn provides(&self, need: &str) -> bool {
        self.data.installed_provides.keys().any(|p| self.package_provides(p, need))
    }

    fn depends(&self, name: &str) -> &'a [String] {
        let map = if self.moving.contains_key(name) { &self.data.new_depends } else { &self.data.installed_depends };
        map.get(name).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Repository packages, not installed, that would satisfy this need. The one
    /// of that very name wins, as it does for pacman.
    fn newcomers(&self, need: &str) -> Vec<&'a str> {
        let data = self.data;
        let mut found: Vec<&str> = data
            .new_built
            .keys()
            .map(String::as_str)
            .filter(|n| !data.installed_provides.contains_key(*n))
            .filter(|n| package_satisfies(n, data.new_versions.get(*n).map(String::as_str), data.new_provides.get(*n), need))
            .collect();
        found.sort_unstable();
        match found.iter().find(|n| **n == dep_name(need)) {
            Some(n) => vec![n],
            None => found,
        }
    }

    /// Would this new package clash with something that stays or moves?
    fn clashes(&self, name: &str) -> bool {
        let data = self.data;
        let conflicts = |p: &str| data.new_conflicts.get(p).map(Vec::as_slice).unwrap_or(&[]);
        conflicts(name).iter().any(|c| self.provides(c))
            || data.installed_provides.keys().any(|p| {
                conflicts(p).iter().any(|c| {
                    package_satisfies(name, data.new_versions.get(name).map(String::as_str), data.new_provides.get(name), c)
                })
            })
    }

    /// The held packages this new one cannot go in without: one whose library
    /// it takes over (F-31), or one it was probably built against (F-30, #5).
    fn held_ties(&self, name: &str) -> Vec<&'a CouplingPkg> {
        let data = self.data;
        let provides = soname_set(data.new_provides.get(name));
        let depends = data.new_depends.get(name).map(Vec::as_slice).unwrap_or(&[]);
        self.held
            .iter()
            .filter(|h| {
                let before = soname_set(data.installed_provides.get(&h.name));
                let after = soname_set(data.new_provides.get(&h.name));
                let gone: HashSet<&str> = if data.new_built.contains_key(&h.name) {
                    before.difference(&after).copied().collect()
                } else {
                    HashSet::new()
                };
                if !provides.is_disjoint(&gone) {
                    return true;
                }
                let since = data.first_new_built.get(&h.name).or_else(|| data.new_built.get(&h.name));
                let built_after = matches!((data.new_built.get(name), since), (Some(b), Some(s)) if b >= s);
                let new_series = LINCHPINS
                    .iter()
                    .any(|(l, depth)| *l == h.name && series(&h.old_version, *depth) != series(&h.new_version, *depth));
                let uses_new_library = !gone.is_empty()
                    && depends.iter().any(|d| dep_name(d) == h.name)
                    && !depends.iter().any(|d| gone.contains(d.as_str()));
                built_after && (new_series || uses_new_library)
            })
            .collect()
    }

    /// Can this new package go in with the run, everything it needs included?
    /// `Ok` when it can, `Err(Some(held))` when it has to wait for that one,
    /// `Err(None)` when it cannot.
    fn can_arrive(&self, name: &'a str) -> Result<(), Option<&'a str>> {
        let data = self.data;
        let mut seen: Vec<&str> = Vec::new();
        let mut queue: Vec<&str> = vec![name];
        let mut ties: Vec<&CouplingPkg> = Vec::new();
        while let Some(n) = queue.pop() {
            if seen.contains(&n) {
                continue;
            }
            if seen.len() >= 64 || self.clashes(n) {
                return Err(None);
            }
            seen.push(n);
            ties.extend(self.held_ties(n));
            for need in data.new_depends.get(n).into_iter().flatten() {
                let coming = |p: &&str| {
                    package_satisfies(p, data.new_versions.get(*p).map(String::as_str), data.new_provides.get(*p), need)
                };
                if self.provides(need) || seen.iter().chain(queue.iter()).any(coming) {
                    continue;
                }
                if let Some(first) = self.newcomers(need).first() {
                    queue.push(first);
                    continue;
                }
                let suppliers: Vec<&CouplingPkg> = self
                    .held
                    .iter()
                    .filter(|h| data.new_built.contains_key(&h.name))
                    .filter(|h| package_satisfies(&h.name, Some(&h.new_version), data.new_provides.get(&h.name), need))
                    .collect();
                match longest_held(&suppliers) {
                    Some(h) => ties.push(h),
                    None => return Err(None),
                }
            }
        }
        match longest_held(&ties) {
            Some(h) => Err(Some(h.name.as_str())),
            None => Ok(()),
        }
    }

    fn answer(&self, need: &str, needed_by: &[String]) -> Answer {
        // Everything that needs the name is on hold, and moves on from it.
        let leaving: Vec<&CouplingPkg> = self
            .held
            .iter()
            .filter(|h| needed_by.contains(&h.name) && self.data.new_built.contains_key(&h.name))
            .filter(|h| self.data.new_depends.get(&h.name).is_some_and(|l| !l.iter().any(|d| d == need)))
            .collect();
        if leaving.len() == needed_by.len() {
            if let Some(h) = longest_held(&leaving) {
                return Answer::WaitsWith(h.name.clone());
            }
        }
        let mut fit: Vec<&str> = Vec::new();
        let mut waits: Vec<&str> = Vec::new();
        for n in self.newcomers(need) {
            match self.can_arrive(n) {
                Ok(()) => fit.push(n),
                Err(Some(h)) => waits.push(h),
                Err(None) => {}
            }
        }
        match (fit.as_slice(), waits.as_slice()) {
            ([one], _) => Answer::Arrives(one.to_string()),
            ([], [h, ..]) => Answer::WaitsWith(h.to_string()),
            _ => Answer::Blocked(fit.iter().map(|s| s.to_string()).collect()),
        }
    }
}

/// Every name the Ready updates take away from a package that still needs it.
pub fn lost_names(ready: &[CouplingPkg], held: &[CouplingPkg], data: &SonameData) -> Vec<Lost> {
    if ready.is_empty() || data.installed_provides.is_empty() {
        return Vec::new();
    }
    let after = After::new(ready, held, data);

    // name -> (who needs it, the dependency as written)
    let mut wanted: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    for p in data.installed_provides.keys() {
        for d in after.depends(p).iter().filter(|d| !is_soname(d)) {
            wanted.entry(dep_name(d)).or_default().push((p, d));
        }
    }

    let mut out = Vec::new();
    for cand in ready.iter().filter(|c| after.moving.contains_key(c.name.as_str())) {
        let before = data.installed_provides.get(&cand.name);
        let names: HashSet<&str> = before
            .into_iter()
            .flatten()
            .map(|p| dep_name(p))
            .chain(std::iter::once(cand.name.as_str()))
            .collect();
        let mut lost: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (who, need) in names.iter().filter_map(|n| wanted.get(n)).flatten() {
            // An exact pin on the package itself is `holds::exact_pin_demotions`'.
            let pin = is_versioned(need) && dep_name(need) == cand.name;
            if *who == cand.name || pin {
                continue;
            }
            if package_satisfies(&cand.name, Some(&cand.old_version), before, need)
                && !after.package_provides(&cand.name, need)
                && !after.provides(need)
            {
                lost.entry(need).or_default().push(who.to_string());
            }
        }
        for (need, mut needed_by) in lost {
            needed_by.sort_unstable();
            needed_by.dedup();
            let answer = after.answer(need, &needed_by);
            out.push(Lost { package: cand.name.clone(), need: need.to_string(), needed_by, answer });
        }
    }
    out
}

/// The rule in the fixpoint chain: a Ready update that takes a needed name away
/// waits, unless a package comes in to bring the name back.
pub fn lost_name_demotions(ready: &[CouplingPkg], held: &[CouplingPkg], data: &SonameData) -> Vec<(String, String)> {
    lost_names(ready, held, data)
        .iter()
        .filter_map(|l| l.partner().map(|p| (l.package.clone(), p.to_string())))
        .collect()
}

/// What comes in with the settled Ready bucket, one entry per package.
pub fn arrivals(ready: &[CouplingPkg], held: &[CouplingPkg], data: &SonameData) -> Vec<Arrival> {
    let mut out: Vec<Arrival> = Vec::new();
    for l in lost_names(ready, held, data) {
        let Answer::Arrives(package) = l.answer else { continue };
        if out.iter().any(|a| a.package == package) {
            continue;
        }
        out.push(Arrival {
            version: data.new_versions.get(&package).cloned().unwrap_or_default(),
            package,
            need: l.need,
            needed_by: l.needed_by,
            dropped_by: l.package,
        });
    }
    out
}

/// Why a held update waits, when a lost name is the reason its row names
/// `partner`: the question asked again with that one update added to Ready.
pub fn why_held(cand: &CouplingPkg, partner: &str, ready: &[CouplingPkg], held: &[CouplingPkg], data: &SonameData) -> Option<Lost> {
    let mut with: Vec<CouplingPkg> = ready.to_vec();
    with.push(cand.clone());
    let rest: Vec<CouplingPkg> = held.iter().filter(|h| h.name != cand.name).cloned().collect();
    lost_names(&with, &rest, data)
        .into_iter()
        .find(|l| l.package == cand.name && l.partner() == Some(partner))
}

/// The words for what comes in. Empty when nothing does.
pub fn arrival_lines(arrivals: &[Arrival]) -> Vec<String> {
    let mut lines = Vec::new();
    for a in arrivals {
        let keeps = if a.needed_by.len() == 1 { "keeps" } else { "keep" };
        lines.push(format!("{} {} comes in, so {} {} working.", a.package, a.version, a.needed_by.join(", "), keeps));
        lines.push(format!("  The new {} no longer provides {}.", a.dropped_by, a.need));
    }
    lines
}

/// The words for updates that wait because of a lost name.
pub fn lost_lines(lost: &[Lost]) -> Vec<String> {
    let mut lines = Vec::new();
    for l in lost {
        let needs = if l.needed_by.len() == 1 { "needs" } else { "need" };
        lines.push(format!("{} waits: the new one no longer provides {}, which {} {}.",
            l.package, l.need, l.needed_by.join(", "), needs));
        lines.push(match &l.answer {
            Answer::WaitsWith(h) => format!("  It goes in together with {}.", h),
            Answer::Blocked(o) if !o.is_empty() => format!("  More than one package could bring it back: {}.", o.join(", ")),
            _ => "  No package that can go in now brings it back.".to_string(),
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

    fn installed(d: &mut SonameData, name: &str, version: &str, provides: &[&str], depends: &[&str]) {
        d.installed_versions.insert(name.into(), version.into());
        d.installed_provides.insert(name.into(), list(provides));
        d.installed_depends.insert(name.into(), list(depends));
    }

    fn repo(d: &mut SonameData, name: &str, version: &str, built: u64, provides: &[&str], depends: &[&str]) {
        d.new_versions.insert(name.into(), version.into());
        d.new_built.insert(name.into(), built);
        d.new_provides.insert(name.into(), list(provides));
        d.new_depends.insert(name.into(), list(depends));
    }

    /// The desktop of 2026-12-21, as far as the refusal goes.
    fn dotnet() -> (Vec<CouplingPkg>, SonameData) {
        let mut d = SonameData::default();
        installed(&mut d, "dotnet-runtime", "10.0.14.sdk114-2", &["dotnet-runtime=10.0", "dotnet-runtime-10.0"], &["dotnet-host"]);
        installed(&mut d, "dotnet-host", "10.0.14.sdk114-2", &[], &[]);
        installed(&mut d, "pinta", "3.1.2-2", &[], &["dotnet-runtime-10.0"]);
        installed(&mut d, "openssl-3", "3.6.5-1", &["libssl.so=3-64"], &[]);
        repo(&mut d, "dotnet-runtime", "11.0.1.sdk101-1", 200, &["dotnet-runtime=11.0", "dotnet-runtime-11.0"], &["dotnet-host"]);
        repo(&mut d, "dotnet-host", "11.0.1.sdk101-1", 200, &[], &[]);
        repo(&mut d, "pinta", "3.1.2-2", 50, &[], &["dotnet-runtime-10.0"]);
        repo(&mut d, "dotnet-runtime-10.0", "10.0.16.sdk116-1", 190, &["dotnet-runtime=10.0"], &["dotnet-host", "openssl-3"]);
        let ready = vec![
            up("dotnet-runtime", "10.0.14.sdk114-2", "11.0.1.sdk101-1", 0),
            up("dotnet-host", "10.0.14.sdk114-2", "11.0.1.sdk101-1", 0),
        ];
        (ready, d)
    }

    fn blocked_by(ready: &[CouplingPkg], held: &[CouplingPkg], d: &SonameData) -> Vec<(String, String)> {
        lost_name_demotions(ready, held, d)
    }

    fn pair(a: &str, b: &str) -> Vec<(String, String)> {
        vec![(a.into(), b.into())]
    }

    #[test]
    fn dotnet_10_comes_in_so_pinta_keeps_working() {
        let (ready, d) = dotnet();
        assert!(blocked_by(&ready, &[], &d).is_empty(), "nothing waits");
        let a = arrivals(&ready, &[], &d);
        assert_eq!(a, vec![Arrival {
            package: "dotnet-runtime-10.0".into(),
            version: "10.0.16.sdk116-1".into(),
            need: "dotnet-runtime-10.0".into(),
            needed_by: list(&["pinta"]),
            dropped_by: "dotnet-runtime".into(),
        }]);
        assert_eq!(arrival_lines(&a), [
            "dotnet-runtime-10.0 10.0.16.sdk116-1 comes in, so pinta keeps working.",
            "  The new dotnet-runtime no longer provides dotnet-runtime-10.0.",
        ]);
    }

    #[test]
    fn with_no_package_to_bring_it_back_the_update_waits() {
        let (ready, mut d) = dotnet();
        d.new_built.remove("dotnet-runtime-10.0");
        assert_eq!(blocked_by(&ready, &[], &d), pair("dotnet-runtime", "pinta"));
        assert!(arrivals(&ready, &[], &d).is_empty());
        let why = why_held(&ready[0], "pinta", &ready[1..], &ready[..1], &d).expect("the reason is found again");
        assert_eq!(lost_lines(&[why]), [
            "dotnet-runtime waits: the new one no longer provides dotnet-runtime-10.0, which pinta needs.",
            "  No package that can go in now brings it back.",
        ]);
        assert!(why_held(&ready[0], "mesa", &ready[1..], &ready[..1], &d).is_none(), "held for another reason");
    }

    #[test]
    fn the_rule_is_in_the_chain_with_the_others() {
        // Without this, dropping the line from `holds::coupling_demotions` failed no test.
        let (ready, mut d) = dotnet();
        d.new_built.remove("dotnet-runtime-10.0");
        d.new_provides.remove("dotnet-runtime-10.0");
        assert_eq!(crate::holds::coupling_demotions(&ready, &[], &d), pair("dotnet-runtime", "pinta"));
    }

    #[test]
    fn choosing_between_two_packages_is_the_users() {
        let (ready, mut d) = dotnet();
        d.new_built.remove("dotnet-runtime-10.0");
        repo(&mut d, "dotnet-a", "1-1", 10, &["dotnet-runtime-10.0"], &[]);
        repo(&mut d, "dotnet-b", "1-1", 10, &["dotnet-runtime-10.0"], &[]);
        let l = lost_names(&ready, &[], &d);
        assert_eq!(l[0].answer, Answer::Blocked(list(&["dotnet-a", "dotnet-b"])));
        // One of them clashes with something installed: one choice left.
        d.new_conflicts.insert("dotnet-b".into(), list(&["dotnet-host"]));
        assert_eq!(arrivals(&ready, &[], &d)[0].package, "dotnet-a");
    }

    #[test]
    fn a_newcomer_tied_to_a_held_package_waits_with_it() {
        // F-31's shape: the newcomer needs openssl-3, which takes over the
        // library a held openssl provides today.
        let (ready, mut d) = dotnet();
        d.installed_provides.remove("openssl-3");
        d.installed_versions.remove("openssl-3");
        installed(&mut d, "openssl", "3.6.5-1", &["libssl.so=3-64"], &[]);
        repo(&mut d, "openssl", "4.0.1-1", 100, &["libssl.so=4-64"], &[]);
        repo(&mut d, "openssl-3", "3.6.5-1", 100, &["libssl.so=3-64"], &[]);
        let held = [up("openssl", "3.6.5-1", "4.0.1-1", 12)];
        assert_eq!(blocked_by(&ready, &held, &d), pair("dotnet-runtime", "openssl"));
        // openssl goes in too: openssl-3 can come, and pulls nothing apart.
        let mut all = ready.clone();
        all.push(held[0].clone());
        assert_eq!(arrivals(&all, &[], &d).len(), 1);
    }

    #[test]
    fn a_held_package_that_moves_on_is_waited_for() {
        let (ready, mut d) = dotnet();
        repo(&mut d, "pinta", "3.2-1", 210, &[], &["dotnet-runtime-11.0"]);
        let held = [up("pinta", "3.1.2-2", "3.2-1", 5)];
        assert_eq!(blocked_by(&ready, &held, &d), pair("dotnet-runtime", "pinta"));
        assert!(arrivals(&ready, &held, &d).is_empty(), "no second .NET for a five-day wait");
        // In the same run it needs nothing.
        let mut all = ready.clone();
        all.push(held[0].clone());
        assert!(lost_names(&all, &[], &d).is_empty());
    }

    #[test]
    fn a_held_package_that_still_needs_it_gets_the_newcomer() {
        let (ready, mut d) = dotnet();
        repo(&mut d, "pinta", "3.1.2-3", 210, &[], &["dotnet-runtime-10.0"]);
        let held = [up("pinta", "3.1.2-2", "3.1.2-3", 5)];
        assert_eq!(arrivals(&ready, &held, &d).len(), 1);
    }

    #[test]
    fn a_name_someone_else_still_provides_is_not_lost() {
        let (ready, mut d) = dotnet();
        installed(&mut d, "dotnet-runtime-10.0-bin", "10.0.9-1", &["dotnet-runtime-10.0"], &[]);
        assert!(lost_names(&ready, &[], &d).is_empty());
    }

    #[test]
    fn an_aur_package_that_is_ready_still_counts_as_needing_it() {
        // It is built after pacman has finished, so pacman sees the old one.
        let (mut ready, mut d) = dotnet();
        d.new_built.remove("pinta");
        d.new_depends.insert("pinta".into(), list(&["dotnet-runtime-11.0"]));
        ready.push(up("pinta", "3.1.2-2", "3.2-1", 0));
        assert_eq!(arrivals(&ready, &[], &d).len(), 1);
    }

    #[test]
    fn a_ceiling_is_a_lost_name_and_an_exact_pin_is_not() {
        let mut d = SonameData::default();
        installed(&mut d, "foo", "1.9-1", &[], &[]);
        installed(&mut d, "bar", "1-1", &[], &["foo<2"]);
        repo(&mut d, "foo", "2.0-1", 9, &[], &[]);
        let ready = [up("foo", "1.9-1", "2.0-1", 0)];
        assert_eq!(blocked_by(&ready, &[], &d), pair("foo", "bar"));
        d.installed_depends.insert("bar".into(), list(&["foo=1.9"]));
        assert!(blocked_by(&ready, &[], &d).is_empty(), "exact_pin_demotions has it");
        d.installed_depends.insert("bar".into(), list(&["foo>=1.5"]));
        assert!(blocked_by(&ready, &[], &d).is_empty());
    }

    #[test]
    fn a_dependency_that_is_already_broken_holds_nothing() {
        let (ready, mut d) = dotnet();
        d.installed_depends.insert("pinta".into(), list(&["dotnet-runtime-9.0", "libdotnet.so=1-64"]));
        assert!(lost_names(&ready, &[], &d).is_empty());
    }

    #[test]
    fn an_unreadable_local_database_turns_the_rule_off() {
        let (ready, mut d) = dotnet();
        d.installed_provides.clear();
        d.installed_depends.clear();
        assert!(lost_names(&ready, &[], &d).is_empty());
    }

    #[test]
    fn versions_compare_as_pacman_does() {
        assert!(version_satisfies(None, "foo"));
        assert!(!version_satisfies(None, "foo>=1"));
        assert!(version_satisfies(Some("1.12-3"), "foo=1.12"), "a missing pkgrel matches any");
        assert!(version_satisfies(Some("1.12-3"), "foo<=1.12"));
        assert!(!version_satisfies(Some("1:1.0-1"), "foo<2"), "the epoch counts");
        assert!(!provide_satisfies("foo", "foo=1"), "a bare provide has no version");
    }

    /// The rule over this desktop's own past updates, read only: for every
    /// `nog update` log, the system as pacman's log says it was that minute, and
    /// that run's own Ready and Held tables. Old packages are read from pacman's
    /// cache, the repositories are today's. A run pacman accepted must report
    /// nothing; the one of 2026-12-21 must bring in dotnet-runtime-10.0, and in the
    /// one of 2026-12-25 the input driver must wait with the X server (F-42).
    ///
    /// `cargo test --release replay_past_updates -- --ignored --nocapture`
    #[test]
    #[ignore = "live: reads this machine's update logs and package cache"]
    fn replay_past_updates() {
        use crate::{local_db, sync_db};
        const CACHE: &str = "/var/cache/pacman/pkg";
        let cached: Vec<String> = std::fs::read_dir(CACHE).unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.contains(".pkg.tar") && !n.ends_with(".sig"))
            .collect();
        // (provides, depends, conflicts, built) from a cached package.
        type Info = (Vec<String>, Vec<String>, Vec<String>, u64);
        let mut memo: HashMap<String, Option<Info>> = HashMap::new();
        let mut info = |name: &str, version: &str| -> Option<Info> {
            memo.entry(format!("{name}-{version}-")).or_insert_with_key(|k| {
                let file = cached.iter().find(|f| f.starts_with(k.as_str()))?;
                let out = std::process::Command::new("bsdtar").args(["-xOf", &format!("{CACHE}/{file}"), ".PKGINFO"]).output().ok()?;
                let text = String::from_utf8_lossy(&out.stdout).into_owned();
                let all = |key: &str| text.lines().filter_map(|l| l.split_once(" = ")).filter(|(k, _)| *k == key).map(|(_, v)| v.to_string()).collect::<Vec<_>>();
                Some((all("provides"), all("depend"), all("conflict"), all("builddate").first()?.parse().ok()?))
            }).clone()
        };
        let packages = sync_db::load_fresh_packages_checked().expect("fresh lists: run nog update --json first").0;
        let history = std::fs::read_to_string("/var/log/pacman.log").unwrap();
        let logs = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/nog/logs");
        let mut files: Vec<_> = std::fs::read_dir(logs).unwrap().filter_map(|e| Some(e.ok()?.path())).collect();
        files.sort();
        let (mut runs, mut dotnet_seen, mut driver_seen) = (0, false, false);
        for path in files {
            let stamp = path.file_name().unwrap().to_string_lossy().into_owned();
            if !stamp.ends_with(".log") || stamp.len() < 15 || !stamp[..8].bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let raw = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).replace('\r', "");
            let text: String = raw.split('\u{1b}').enumerate()
                .map(|(i, part)| if i == 0 { part } else { part.split_once(|c: char| c.is_ascii_alphabetic()).map_or("", |x| x.1) })
                .collect();
            let table = |titles: &[&str]| -> Vec<CouplingPkg> {
                let mut lines = text.lines().skip_while(|l| !titles.iter().any(|t| l.starts_with(t)));
                lines.by_ref().find(|l| l.starts_with("----"));
                lines.take_while(|l| !l.trim().is_empty())
                    .map(|l| l.split_whitespace().collect::<Vec<_>>())
                    .filter(|w| w.len() >= 4 && !matches!(w[1], "Snap" | "Flatpak" | "AUR"))
                    .map(|w| up(w[0], w[2], w[3], 1))
                    .collect()
            };
            let ready = table(&["READY TO INSTALL", "UPDATING ONLY WHAT YOU NAMED"]);
            if ready.is_empty() {
                continue;
            }
            let held = table(&["ON HOLD FROM INSTALL"]);
            let when = format!("{}-{}-{}T{}:{}:{}", &stamp[..4], &stamp[4..6], &stamp[6..8], &stamp[9..11], &stamp[11..13], &stamp[13..15]);

            let mut d = SonameData::default();
            for (n, i) in local_db::load_installed() {
                d.installed_versions.insert(n.clone(), i.version);
                d.installed_provides.insert(n.clone(), i.provides);
                d.installed_conflicts.insert(n.clone(), i.conflicts);
                d.installed_depends.insert(n, i.depends);
            }
            for (n, p) in &packages {
                if p.repo.is_some() {
                    repo(&mut d, n, p.version.as_deref().unwrap_or(""), p.builddate, &[], &[]);
                    d.new_provides.insert(n.clone(), p.provides.clone());
                    d.new_depends.insert(n.clone(), p.depends.clone());
                    d.new_conflicts.insert(n.clone(), p.conflicts.clone());
                    d.new_replaces.insert(n.clone(), p.replaces.clone());
                }
            }
            // Walk pacman's log back to the minute of the run.
            let mut back: HashMap<&str, Option<&str>> = HashMap::new();
            for l in history.lines().rev() {
                let Some(at) = l.get(1..20) else { continue };
                if !at.starts_with("20") { continue; }
                if at < when.as_str() { break; }
                let w: Vec<&str> = l.split_whitespace().collect();
                match w.get(1..4) {
                    Some(["[ALPM]", "installed", n]) => { back.insert(*n, None); }
                    Some(["[ALPM]", "upgraded" | "downgraded" | "removed", n]) => {
                        back.insert(*n, w.get(4).map(|v| v.trim_matches(['(', ')'])));
                    }
                    _ => {}
                }
            }
            let mut unread = 0;
            for (n, v) in back {
                match v {
                    None => {
                        d.installed_versions.remove(n);
                        d.installed_provides.remove(n);
                        d.installed_depends.remove(n);
                        d.installed_conflicts.remove(n);
                    }
                    Some(v) => match info(n, v) {
                        Some((prov, dep, con, _)) => {
                            d.installed_versions.insert(n.into(), v.into());
                            d.installed_provides.insert(n.into(), prov);
                            d.installed_depends.insert(n.into(), dep);
                            d.installed_conflicts.insert(n.into(), con);
                        }
                        // Cleaned from the cache on 2026-12-26; what it provided is
                        // the reason the run of 2026-12-21 is in this test.
                        None if n == "dotnet-runtime" && v == "10.0.14.sdk114-2" => {
                            d.installed_versions.insert(n.into(), v.into());
                            d.installed_provides.insert(n.into(), list(&["dotnet-runtime=10.0", "dotnet-runtime-10.0"]));
                        }
                        None => {
                            unread += 1;
                            d.installed_versions.insert(n.into(), v.into());
                            d.installed_provides.entry(n.into()).or_default();
                        }
                    },
                }
            }
            for r in &ready {
                if let Some((prov, dep, con, built)) = info(&r.name, &r.new_version) {
                    d.new_provides.insert(r.name.clone(), prov);
                    d.new_depends.insert(r.name.clone(), dep);
                    d.new_conflicts.insert(r.name.clone(), con);
                    d.new_built.insert(r.name.clone(), built);
                }
            }
            let lost = lost_names(&ready, &held, &d);
            runs += 1;
            println!("{when}  ready {:3}  held {:3}  not in the cache {unread:3}  lost names {}", ready.len(), held.len(), lost.len());
            for l in &lost {
                println!("      {} drops {} ({}): {:?}", l.package, l.need, l.needed_by.join(", "), l.answer);
            }
            for c in crate::conflicts::clashes(&ready, &held, &d) {
                println!("      {} clashes with {}{}", c.package, c.with, if c.together { ", held" } else { "" });
                driver_seen |= stamp.starts_with("20261225-232853")
                    && c.package == "xf86-input-libinput" && c.with == "xorg-server";
            }
            if stamp.starts_with("20261221-175146") {
                dotnet_seen = arrivals(&ready, &held, &d).iter().any(|a| a.package == "dotnet-runtime-10.0");
            }
        }
        println!("{runs} runs");
        assert!(dotnet_seen, "the run of 2026-12-21 brings in dotnet-runtime-10.0");
        assert!(driver_seen, "the run of 2026-12-25 keeps the input driver with the X server");
    }
}
