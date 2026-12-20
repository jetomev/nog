F-40: Godot and its export templates can update on different days, and a game's export breaks

**What was seen (20 Dec 2026, KognogOS):** Godot moved from 4.7.2 to 4.8. Exporting a game for Linux stopped working: Godot found no 4.8 export templates (the pieces Godot packages a finished game with). The templates come in a separate package, `godot-export-templates-linux`, and its 4.8 version was installed too, but into a system folder (`/usr/share/godot/export_templates/4.8.stable/`). Godot only looks in each user's own folder (`~/.local/share/godot/export_templates/`). Linking the two folders by hand fixed it, for 4.8 only.

**Two problems, and only one is nog's:**

1. **Where the templates go** is how the template package is built; nog installs what pacman installs and never writes into a user's home folder. Linking the folder for every user belongs to the system (KognogOS), not to nog.
2. **The two packages are not tied together.** `godot` comes from Arch's `extra`; `godot-export-templates-linux` comes from a different repository, with its own recipe, built a day later, and it declares no dependency on a Godot version. Godot only accepts templates of its own exact version. nog's coupling rules (same recipe, `lib32-`, libraries, exact pins) see nothing linking them, so each one's hold is counted on its own. If they are first seen on different days, Godot can land while its templates still wait (or the other way round), and exporting breaks for days even with the folder linked.

**Shape of a fix:** a coupling rule for version-locked pairs that declare nothing: when a Ready package has a partner that must match its version (first case: `godot` with `godot-export-templates*`), both wait until both can move, in the same fixpoint as every other coupling rule. The pairs could be listed in `tier-pins.toml` (`[groups]` already ties packages together for tiers), so a distribution can add its own without a new nog release.

Runs on Arch Linux and Arch-based systems (KognogOS included); terminal only, no desktop needed.
