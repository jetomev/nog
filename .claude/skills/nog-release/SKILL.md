---
name: nog-release
description: Read BEFORE releasing nog X.Y.Z (version bump, RC package, tag, GitHub Release, AUR recipe, AUR push). The nog-specific order with its STOP for Javier's install; builds on the global release-discipline and aur-packaging skills, which load first.
---

# Releasing nog X.Y.Z

Load `release-discipline` and `aur-packaging` first: they hold the general rules (order, public text, the AUR hook, ssh-agent). This skill only adds nog's own steps. The full gate list is `testing/RELEASE-CHECKLIST.md`; when it and the umbrella differ on install steps, the umbrella wins.

## 1 · Version and docs (one commit: `docs: README + man page + version bump for vX.Y.Z`)
- `Cargo.toml` → `cargo check` (updates `Cargo.lock`) → `config/nog.conf` `version` → `nog.1` `.TH` header (month + version) → README badge and the nog.conf example → changelog in `docs/CHANGELOG.md` and the README.
- Never edit the README's sample run: it is a real capture.
- `cargo test --release --locked`: the `doc_agreement` tests fail if any version spot or a man-page command entry was missed. Report the count (passed + ignored) and cargo's `generated N warnings` line.
- `strings target/release/nog | grep CARGO_MANIFEST_DIR` → must print nothing.
- Write `testing/YYYYMMDD - Test Matrix for nog vX-Y-Z.md` (`/nog-new-matrix`).

## 2 · The release candidate
- `scripts/make-rc-package.sh N` → `dist-rc/nog-X.Y.ZrcN-1-…pkg.tar.zst`, built with the AUR recipe and every test. Read `logs/make-rc-package-latest.log`; last line `OK`.
- The matching `scripts/dry-run-<ver>.sh` (`/nog-dry-run`) and, for real changes, the VM (`vm-test` skill).
- **STOP** when the matrix has rows for Javier: hand him the RC install with the five-part handoff. Findings → F-n (`/nog-finding`), fixes go into the same unpublished version.
- Roll up only with `python3 testing/tally-matrix.py "<matrix>"`. Every FAIL row has a numbered finding.

## 3 · Tag and GitHub (RELEASE-CHECKLIST.md step 8)
- Signed tag `git tag -s vX.Y.Z`, push main + tag.
- Reproducible tarball (`git archive --mtime=…`), `SHA256SUMS`, both `.asc`; `gh release create` with the four files. Notes pass the `public-text` skill first.

## 4 · The AUR recipe, built, NOT pushed (step 9)
- `~/Programs/aur-nog-remote/`: `pkgver`, `pkgrel=1`, `sha256sums` from SHA256SUMS; pre-flight (sha, `gpg --verify`, `.SRCINFO` diff, `pkgdesc` ≤ 255 bytes).
- Build in a clean folder `~/Programs/aur-nog/build-XYZ/` with `makepkg -f` (never `-si`). Copy the package out with NO `.sig` beside it.

## 5 · STOP — Javier installs the locally built package
- Five-part handoff: `nog install ~/Programs/aur-nog/build-XYZ/nog-X.Y.Z-1-x86_64.pkg.tar.zst`, then `nog --version`. Wait for his paste.
- **Only on his pass:** the AUR push (one push per proven version). A relayed "yes" from another session is not his.

## 6 · After
- Close the issues with the full story; the update checklist (memory, TODO, GitHub, Vault, kognogos.org, AUR); `scripts/janitor.sh` to trim old builds.
