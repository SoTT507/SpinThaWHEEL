# Spin The Wheel: MHW Weapon Roulette

A desktop weapon wheel for Monster Hunter World and Iceborne, written fully in Rust.
Add your hunting party, choose how many spins each player gets, and spin.
Every player gets **their own spin**. A spin is never shared across the party, so one
result never decides someone else's weapon.

## Download

For Windows 10/11 (64-bit). These links always download the newest version:

| | |
|---|---|
| **[⬇ Download the installer](https://github.com/SoTT507/SpinThaWHEEL/releases/latest/download/SpinTheWheel-setup.exe)** | `SpinTheWheel-setup.exe`: installs the program with a Start menu entry, no admin rights needed |
| **[⬇ Download the program](https://github.com/SoTT507/SpinThaWHEEL/releases/latest/download/SpinTheWheel.exe)** | `SpinTheWheel.exe`: nothing to install, just run it |
| [⬇ Portable zip](https://github.com/SoTT507/SpinThaWHEEL/releases/latest/download/SpinTheWheel-windows-portable.zip) | the program with this README and the license |

Older versions are on the [Releases](https://github.com/SoTT507/SpinThaWHEEL/releases) page.

The files are not code-signed, so Windows SmartScreen may show "Windows protected your PC".
Click **More info**, then **Run anyway**.

## Features

- All 14 weapon types (Iceborne added no new types):
  Great Sword, Long Sword, Sword & Shield, Dual Blades, Hammer, Hunting Horn, Lance,
  Gunlance, Switch Axe, Charge Blade, Insect Glaive, Light Bowgun, Heavy Bowgun, Bow
- Any number of players, each with a name you can edit
- Spins per player (1 to 30), done round by round: everyone's spin 1, then everyone's spin 2, ...
- **No repeats per player** (on by default): a player gets every enabled weapon once
  before any weapon comes up for them again
- **Different weapon for each player in a round** (optional): in the same spin number,
  no two players get the same weapon, when there are enough weapons
- Weapon pool: turn single weapons on or off, or pick melee only or ranged only
- Animated wheel with adjustable spin time, or instant results
- Results table, with a button to copy the results as text
- Players and settings are remembered between runs (saved in `%APPDATA%\Spin The Wheel`).
  Spin results are not kept: each session starts with an empty results table

## Build from source

You need [Rust](https://rustup.rs) (stable). On Windows you also need the MSVC C++ build tools.

```powershell
cargo run --release
```

```powershell
cargo test
```

## Making a release

1. Set the new `version` in `Cargo.toml` and commit.
2. Tag and push:

   ```powershell
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. The **Release** workflow (`.github/workflows/release.yml`) runs the tests, builds the app,
   makes the installer with [Inno Setup](https://jrsoftware.org/isinfo.php) and attaches the
   installer, the program and the portable zip to a new GitHub Release. The download links
   above then point at it.

To build the installer on your own PC, install Inno Setup 6, then:

```powershell
cargo build --release
```

```powershell
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" installer\spin_the_wheel.iss
```

The installer is written to `dist\`.

## License

[MIT](LICENSE)

---

Fan-made tool, not affiliated with or endorsed by Capcom. Monster Hunter is a trademark of Capcom.
