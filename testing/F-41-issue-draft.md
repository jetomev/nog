F-41: an update that takes away something an installed program needs goes in alone, and pacman refuses the whole run

**What was seen (21 Dec 2026, KognogOS):** a `nog update` with one app promoted and every Ready package named stopped at pacman, and nothing was installed:

```
error: failed to prepare transaction (could not satisfy dependencies)
:: installing dotnet-runtime (11.0.1.sdk101-1) breaks dependency 'dotnet-runtime-10.0' required by pinta
```

Arch moved .NET (the runtime some apps are built on) from version 10 to 11. The installed `dotnet-runtime` 10 also answered to the name `dotnet-runtime-10.0`; the new version 11 doesn't. Version 10 now ships as its own new package, `dotnet-runtime-10.0`. Pinta (installed, no update pending) depends on `dotnet-runtime-10.0`. nog marked `dotnet-runtime` 11 Ready, and pacman refused the whole run, because updating it leaves Pinta with nothing that provides what it needs.

**Why nog missed it:** nog's coupling rules follow shared libraries (sonames, #13, #67, #68) and exact version pins (#64). A plain named need like `dotnet-runtime-10.0`, with no library behind it, is not checked. Holding the update wouldn't help either: Pinta has no update coming, so it would wait forever.

**How it was fixed by hand:** all three in one step:

```
nog install dotnet-runtime-10.0 dotnet-runtime dotnet-host
```

It has to be one step. Installing `dotnet-runtime-10.0` alone fails ("dotnet-runtime-10.0 and dotnet-runtime are in conflict"), because the installed `dotnet-runtime` 10 answers to that same name. After the swap, `pacman -Dk` found no program missing a dependency.

**Shape of a fix:** before the handoff, check every Ready package's new version against the needs of installed packages (named dependencies, not only libraries). When an update takes away a name an installed package needs, and nothing installed or in this run still provides it:
- if a package in the repositories provides it, add that package to the same pacman step and say so (`dotnet-runtime-10.0 comes in so pinta keeps working`);
- if nothing provides it, hold the update with that reason, naming the package that needs it.

Runs on Arch Linux and Arch-based systems (KognogOS included); terminal only, no desktop needed.
