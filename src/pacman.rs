use std::collections::HashMap;
use std::process::{Command, ExitStatus, Output};

/// Which package manager a pending update belongs to.
///
/// v1.4.3 (issue #20): carried on the update itself rather than inferred from
/// the name afterwards. A name is not unique across sources — the Arch
/// package `snapd` and the snap `snapd` are both real, both update, and a
/// name lookup tags both rows with whichever list it checks first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    Pacman,
    Aur,
    Flatpak,
    Snap,
}

impl Source {
    /// The word written to the run log's `source` column.
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Pacman => "pacman",
            Source::Aur => "aur",
            Source::Flatpak => "flatpak",
            Source::Snap => "snap",
        }
    }
}

/// One pending upgrade reported by `checkupdates` or a source's own query.
#[derive(Debug, Clone)]
pub struct PendingUpdate {
    pub name: String,
    pub old_version: String,
    pub new_version: String,
    pub source: Source,
}

/// Invoke pacman through sudo so `nog` itself never needs to run as root.
/// sudo prompts for the user's password the first time and caches the session
/// timestamp; subsequent calls within the cache window are pass-through. If
/// the caller is already root (e.g. legacy `sudo nog install`), sudo is a
/// no-op, so this is fully backwards-compatible.
pub fn run(args: &[&str]) -> ExitStatus {
    crate::machine::sudo()
        .arg("pacman")
        .args(args)
        .status()
        .unwrap_or_else(|e| panic!("nog: failed to launch sudo pacman: {}", e))
}

/// Run `checkupdates` (from pacman-contrib) and return the list of pending
/// upgrades. We prefer this over `pacman -Qu` because checkupdates syncs to a
/// temporary DB, so it doesn't touch the system's real /var/lib/pacman/sync
/// state — no surprise `-Sy` side effect before we've decided anything.
///
/// Errors distinguish two cases:
///   - `Err(Missing)` — the binary isn't installed. Actionable: the user needs
///     pacman-contrib. Caller should print a pointer.
///   - `Err(Other(msg))` — some other failure (network, DB corruption, etc.).
pub enum CheckUpdatesError {
    Missing,
    Other(String),
}

pub fn checkupdates_capture() -> Result<Vec<PendingUpdate>, CheckUpdatesError> {
    let output = match Command::new("checkupdates").output() {
        Ok(o) => o,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(CheckUpdatesError::Missing);
        }
        Err(e) => return Err(CheckUpdatesError::Other(format!("{}", e))),
    };

    // checkupdates conventions:
    //   exit 0 — updates available (stdout has lines)
    //   exit 2 — no updates available (stdout empty)
    //   exit 1 — some other failure; stderr has the reason
    if let Some(code) = output.status.code() {
        if code == 2 {
            return Ok(Vec::new());
        }
        if code != 0 {
            let msg = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(CheckUpdatesError::Other(if msg.is_empty() {
                format!("checkupdates exited with status {}", code)
            } else {
                msg
            }));
        }
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut updates = Vec::new();
    // Line format: "pkgname oldver -> newver"
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let name = match parts.next() {
            Some(s) => s.to_string(),
            None => continue,
        };
        let old_version = parts.next().unwrap_or("").to_string();
        let _arrow = parts.next(); // "->"
        let new_version = parts.next().unwrap_or("").to_string();
        updates.push(PendingUpdate { name, old_version, new_version, source: Source::Pacman });
    }

    Ok(updates)
}

pub fn install(packages: &[String], yes: bool) -> ExitStatus {
    let pkgs: Vec<&str> = packages.iter().map(|s| s.as_str()).collect();
    // v1.5.8 (F-6, #38): no --noconfirm. Since v0.6.0 pacman answered its
    // own "Proceed?"; an install is something the person agrees to.
    // v1.9.0 (#32): unless the person said so up front, `nog install --yes`.
    let mut args = vec!["-S"];
    if yes { args.push("--noconfirm"); }
    args.extend_from_slice(&pkgs);
    run(&args)
}

/// Install locally built package files (`pacman -U`, issue #17). Paths are
/// passed after `--` so a file whose name begins with a dash is never read
/// as an option.
pub fn install_files(paths: &[String], yes: bool) -> ExitStatus {
    let mut args = vec!["-U"];
    if yes { args.push("--noconfirm"); }
    args.push("--");
    args.extend(paths.iter().map(|s| s.as_str()));
    run(&args)
}

/// Read a package file's own name and version (`pacman -Qip`), without
/// touching any database and without root. `None` if pacman cannot read it
/// as a package.
///
/// `LC_ALL=C` because the field labels are translated: on a Spanish system
/// `Name` is `Nombre`, and parsing the translated label would fail silently.
pub fn file_identity(path: &str) -> Option<(String, String)> {
    let out = Command::new("pacman")
        .args(["-Qip", "--", path])
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_identity(&String::from_utf8_lossy(&out.stdout))
}

fn parse_identity(text: &str) -> Option<(String, String)> {
    let field = |key: &str| {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            (k.trim() == key).then(|| v.trim().to_string())
        })
    };
    Some((field("Name")?, field("Version")?))
}

pub fn remove(packages: &[String], yes: bool) -> ExitStatus {
    let pkgs: Vec<&str> = packages.iter().map(|s| s.as_str()).collect();
    // v1.5.8 (F-6, #38): pacman asks, as it does for an install.
    // v1.9.0 (#32): `--yes` answers it up front.
    let mut args = vec!["-Rs"];
    if yes { args.push("--noconfirm"); }
    args.extend_from_slice(&pkgs);
    run(&args)
}

pub fn update() -> ExitStatus {
    run(&["-Syu"])
}

/// `-Syu --ignore <held>`. pacman's stderr stays on the terminal (v1.5.8
/// F-8) so its question cannot overtake its table.
/// v2.1.0 (F-20, #56): can sudo run pacman with nobody at the keyboard? `sudo -n` never asks;
/// `pacman --version` changes nothing. Asked exactly for pacman, because a timer's or an
/// installer's sudo rule usually allows only that. With `NOG_ASKPASS=1` a window asks instead,
/// so the answer is yes.
pub fn sudo_ready_unattended() -> bool {
    if crate::machine::askpass() {
        return true;
    }
    std::process::Command::new("sudo")
        .args(["-n", "pacman", "--version"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// `yes` (v2.1.0, F-20 #56): `nog update --yes` answers pacman's question too.
/// `arriving` (v2.1.7, F-41 #76): new packages that must go in with the update,
/// named in the same command so it is one transaction.
pub fn update_excluding(excluded: &[String], arriving: &[String], yes: bool) -> crate::handoff::Handoff {
    let mut cmd = crate::machine::sudo();
    cmd.args(update_args(excluded, arriving, yes));
    crate::handoff::run_on_screen(&mut cmd, "sudo pacman")
}

/// Pure. The one pacman command an update is.
fn update_args(excluded: &[String], arriving: &[String], yes: bool) -> Vec<String> {
    let mut args = vec!["pacman".to_string(), "-Syu".to_string()];
    if yes {
        args.push("--noconfirm".into());
    }
    if !excluded.is_empty() {
        args.extend(["--ignore".to_string(), excluded.join(",")]);
    }
    if !arriving.is_empty() {
        args.push("--".into());
        args.extend(arriving.iter().cloned());
    }
    args
}

#[cfg(test)]
mod update_args_tests {
    use super::update_args;

    #[test]
    fn what_comes_in_is_named_in_the_same_command() {
        let s = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(update_args(&[], &[], false), s(&["pacman", "-Syu"]));
        assert_eq!(
            update_args(&s(&["mesa", "zlib"]), &s(&["dotnet-runtime-10.0"]), true),
            s(&["pacman", "-Syu", "--noconfirm", "--ignore", "mesa,zlib", "--", "dotnet-runtime-10.0"])
        );
    }
}

/// v2.1.7 (F-41, #76): packages nog brought in for another package count as
/// dependencies, so they are cleaned up once nothing needs them. A step of its
/// own because `--asdeps` on the update would mark every package in it.
pub fn mark_as_dependency(names: &[String]) -> bool {
    crate::machine::sudo()
        .args(["pacman", "-D", "-q", "--asdeps", "--"])
        .args(names)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// v1.5.6 (#31): install the keyring packages on their own, before anything
/// else — Arch's own advice when keys fall behind (`pacman -Sy
/// archlinux-keyring`, then the upgrade).
pub fn install_keyrings(names: &[String]) -> crate::handoff::Handoff {
    let mut cmd = crate::machine::sudo();
    cmd.args(["pacman", "-Sy", "--needed", "--noconfirm"]).args(names);
    crate::handoff::run(&mut cmd, "sudo pacman")
}

const KEYSTORE: &str = "/etc/pacman.d/gnupg";

/// v1.5.6 (#31): has pacman's key store been set up? A fresh system, or a
/// copy of a live disc whose store was a temporary in-memory one, has none,
/// and every signature check then fails.
pub fn keystore_ready() -> bool {
    let dir = std::path::Path::new(KEYSTORE);
    dir.join("pubring.gpg").exists() || dir.join("pubring.kbx").exists()
}

/// v1.5.6 (#31): set the key store up — `pacman-key --init`, then
/// `--populate` with every keyring package installed.
pub fn init_keystore() -> bool {
    let ok = |args: &[&str]| crate::machine::sudo().arg("pacman-key").args(args).status()
        .map(|s| s.success()).unwrap_or(false);
    ok(&["--init"]) && ok(&["--populate"])
}

/// List installed foreign packages (`pacman -Qmq`) — everything that did not
/// come from a sync repo, i.e. AUR builds and local installs. Feeds the
/// v1.0.9 foreign fence: the update handoff may only touch foreign packages
/// nog explicitly cleared this run, so a failed AUR query can never silently
/// release a hold.
///
/// A failure here would weaken that fence, so it is loud: the caller receives
/// an empty list only after a warning has been printed. (`pacman -Qmq` is a
/// purely local query; failure is practically limited to pacman itself being
/// broken.)
pub fn foreign_package_names() -> Vec<String> {
    let output = match Command::new("pacman").arg("-Qmq").output() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("nog: warning — could not list foreign packages (pacman -Qmq): {}", e);
            eprintln!("     the foreign fence is DOWN for this run.");
            return Vec::new();
        }
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

pub fn search(query: &str) -> ExitStatus {
    run(&["-Ss", query])
}

pub fn search_capture(query: &str) -> Output {
    Command::new("pacman")
        .args(["-Ss", query])
        .output()
        .unwrap_or_else(|e| panic!("nog: failed to launch pacman: {}", e))
}

/// Resolve the installed versions of multiple packages in a single `pacman -Q`
/// call. Packages that aren't installed are absent from the returned map (not
/// represented as None) — callers use `.get()` to distinguish "installed at
/// version X" from "not installed."
///
/// pacman -Q exits non-zero if any requested package is missing, but still
/// prints the ones it found on stdout. We deliberately don't gate on the exit
/// status; parsing what was returned is the right behavior here.
pub fn installed_versions(packages: &[String]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if packages.is_empty() {
        return out;
    }
    let mut args = vec!["-Q".to_string()];
    args.extend(packages.iter().cloned());
    let str_args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = match Command::new("pacman").args(&str_args).output() {
        Ok(o) => o,
        Err(_) => return out,
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let mut parts = line.split_whitespace();
        if let (Some(name), Some(version)) = (parts.next(), parts.next()) {
            out.insert(name.to_string(), version.to_string());
        }
    }
    out
}
/// v1.5.5 (#15): every installed package and its version (`pacman -Q`).
/// `None` if pacman could not be asked — `nog clean` must then stop, since an
/// empty answer would read as "nothing installed" and clear the whole cache.
pub fn all_installed_versions() -> Option<HashMap<String, String>> {
    let output = Command::new("pacman").arg("-Q").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let mut out = HashMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut parts = line.split_whitespace();
        if let (Some(name), Some(version)) = (parts.next(), parts.next()) {
            out.insert(name.to_string(), version.to_string());
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_read_from_pacman_qip() {
        // A colon inside a value must not end the field early.
        let text = "Name            : grubforge\nVersion         : 1.1.1-1\nDescription     : A terminal UI: for GRUB\n";
        assert_eq!(
            parse_identity(text),
            Some(("grubforge".to_string(), "1.1.1-1".to_string()))
        );
        assert_eq!(parse_identity("Description : no name here\n"), None);
    }
}
