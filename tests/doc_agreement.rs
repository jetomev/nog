// Why this file exists: a release carries its version in six places and the
// man page must list every command. testing/RELEASE-CHECKLIST.md asked a person
// to check both by hand; these tests make a release that forgets one fail
// `cargo test` (locally, in CI, and in the AUR package's check()).
// The README's sample run is a real capture and is deliberately NOT checked:
// it shows the version it was captured under.

use std::fs;
use std::path::PathBuf;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn read(rel: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), rel].iter().collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

#[test]
fn cargo_lock_carries_the_version() {
    let lock = read("Cargo.lock");
    let want = format!("name = \"nog\"\nversion = \"{VERSION}\"");
    assert!(lock.contains(&want), "Cargo.lock: nog is not at {VERSION} (run `cargo check`)");
}

#[test]
fn default_config_carries_the_version() {
    let conf = read("config/nog.conf");
    let want = format!("version = \"{VERSION}\"");
    assert!(conf.lines().any(|l| l.trim() == want), "config/nog.conf: no `{want}` line");
}

#[test]
fn man_page_header_carries_the_version() {
    let man = read("nog.1");
    let th = man.lines().find(|l| l.starts_with(".TH ")).expect("nog.1 has no .TH line");
    assert!(th.contains(&format!("\"nog v{VERSION}\"")), "nog.1 header is not v{VERSION}: {th}");
}

#[test]
fn readme_badge_and_config_example_carry_the_version() {
    let readme = read("README.md");
    assert!(
        readme.contains(&format!("badge/Version-{VERSION}-")),
        "README.md: the Version badge is not {VERSION}"
    );
    let want = format!("version = \"{VERSION}\"");
    assert!(
        readme.lines().any(|l| l.trim() == want),
        "README.md: the nog.conf example has no `{want}` line"
    );
}

/// Every visible subcommand in src/main.rs's `Commands` enum has a
/// `.B nog <command>` entry in the man page. Hidden `_debug-*` ones are skipped.
#[test]
fn man_page_lists_every_command() {
    let main = read("src/main.rs");
    let man = read("nog.1");
    let start = main.find("enum Commands").expect("src/main.rs has no enum Commands");
    let body = &main[start..];
    let end = body.find("\n}").expect("enum Commands is not closed");
    let mut hidden_next = false;
    let mut missing = Vec::new();
    let mut seen = 0;
    for line in body[..end].lines() {
        let t = line.trim_start();
        if t.starts_with("#[command(") && t.contains("hide = true") {
            hidden_next = true;
            continue;
        }
        // A variant sits at exactly four spaces of indent and starts upper case.
        if line.starts_with("    ") && !line.starts_with("     ") {
            let name: String = t.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            if name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                if hidden_next {
                    hidden_next = false;
                    continue;
                }
                seen += 1;
                let cmd = name.to_lowercase();
                if !man.contains(&format!(".B nog {cmd}")) {
                    missing.push(cmd);
                }
            }
        }
    }
    assert!(seen >= 10, "found only {seen} commands in src/main.rs; the parser here is out of date");
    assert!(missing.is_empty(), "nog.1 COMMANDS has no entry for: {}", missing.join(", "));
}
