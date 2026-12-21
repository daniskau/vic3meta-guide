# Victoria 3 META Companion (`vic3meta-guide`)

A fast, lightweight, offline-first **native Rust GUI** companion app for **Victoria 3 (Patch 1.15.3 "Ivan-Chai" / *State & Revolution*)** targeting **Windows 11 (x86_64)** — designed with a clean, calm **modern dark mode**, comfortable larger text, adjustable **UI Zoom (`100%`–`145%` + `A-`/`A+`)**, an interactive **Tech Rush Advisor**, and an **Always-On-Top** pin mode for Borderless Fullscreen play.

---

## Quick Download (Windows 11 — No Setup Needed)

Just want to run the app without installing Rust or developer tools?

- **Direct Download (Latest `.exe`):** [`vic3meta-guide.exe`](https://github.com/daniskau/vic3meta-guide/releases/latest/download/vic3meta-guide.exe)
- **All Releases:** [GitHub Releases Page](https://github.com/daniskau/vic3meta-guide/releases/latest)

### How to Run
1. Download **`vic3meta-guide.exe`** from the link above (~3.8 MB standalone executable — no installer or extra files needed).
2. Double-click **`vic3meta-guide.exe`** to launch.
3. **If Windows SmartScreen appears** (*"Windows protected your PC"*): this is normal for unsigned open-source `.exe` files. Click **More info** → **Run anyway**.

*(Tips: Use the **`100%`–`145%` / `A-` / `A+`** text zoom buttons in the top bar for comfortable reading on a second monitor, and click **Pin on Top** while playing Victoria 3 in Borderless Fullscreen.)*

---

## How to Build From Source (Windows 11 x64)

### 1. Install Prerequisites
Open **PowerShell** and install **Git** and **Rust**:

```powershell
# Install Git
winget install --id Git.Git -e

# Install Rust (via rustup)
winget install --id Rustlang.Rustup -e
```
*(Or download `rustup-init.exe` directly from https://rustup.rs.)*

Next, install **one** linker toolchain:

- **Option A — MSVC (default Rust on Windows):**
  Install **Visual Studio Build Tools** with the **"Desktop development with C++"** workload:
  ```powershell
  winget install --id Microsoft.VisualStudio.2022.BuildTools -e
  ```
- **Option B — Lightweight GNU Toolchain (no Visual Studio needed):**
  ```powershell
  rustup default stable-x86_64-pc-windows-gnu
  winget install --id BrechtSanders.WinLibs.POSIX.UCRT -e
  ```

> **Important:** Close and **reopen PowerShell** after installing prerequisites so your `PATH` updates.

### 2. Clone the Repository
```powershell
git clone https://github.com/daniskau/vic3meta-guide.git
cd vic3meta-guide
```

### 3. Run Unit Tests (Optional)
```powershell
cargo test
```

### 4. Build the Release Executable
```powershell
cargo build --release
```
This compiles an optimized, stripped standalone binary with no console window at:
`target\release\vic3meta-guide.exe`

### 5. Run the App
```powershell
.\target\release\vic3meta-guide.exe
```

### Quick Troubleshooting
- **`'cargo' is not recognized`**: Close and reopen PowerShell after installing Rust so `%USERPROFILE%\.cargo\bin` is loaded on `PATH`.
- **`link.exe` not found (MSVC)**: Open *Visual Studio Installer* → **Modify** → enable **"Desktop development with C++"** (ensure the Windows 10/11 SDK is checked).
- **`dlltool.exe` not found (GNU)**: Install WinLibs (`winget install --id BrechtSanders.WinLibs.POSIX.UCRT -e`) and restart PowerShell.

---

## Automated GitHub Releases

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs `cargo test` and `cargo build --release --locked` on `windows-latest` for every push and PR to `main` (uploading `vic3meta-guide.exe` as a workflow artifact). Pushing a version tag like `v0.2.0` automatically creates a GitHub Release with `vic3meta-guide.exe` attached.

---

## Features

### 1. Country & Playstyle Launcher
- **24 curated starting countries** with aliases (`uk`, `usa`, `china`, `ottomans`, etc.) plus **4 custom country archetypes** so any country you type gets a tailored plan.
- **8 strategic playstyles** with `Best Fit` badges highlighting recommended pairings, recent campaigns quick-resume, and local auto-persistence.

### 2. Tailored Campaign Roadmap
- Interactive phase-by-phase checklist (**Day 0**, **Early 1836–1854**, **Mid 1855–1884**, **Late 1885–1936**) covering country openers, MAPI resource states (including **1.15 Copper**), bottlenecks, signature mechanics, Power Bloc & Company picks, and playstyle milestones.

### 3. Interactive Tech Rush Advisor (NEW in v0.2.0)
- **28 high-impact Patch 1.15.3 META technologies** across `Production`, `Society`, and `Military` with prerequisite tracking.
- Highlights your single **"Next Best Tech to Research"** tailored to your playstyle, nation rank (recognized vs unrecognized), and current era, plus **Up Next** runner-ups and one-click **"Mark as Researched"**.

### 4. Patch 1.15.3 META Guides (`32` Guides)
Searchable, category- and era-filtered library covering **1.9 (World Market/Companies)**, **1.13 (Naval Overhaul)**, and **1.15.3 ("Ivan-Chai" / *State & Revolution*)**:
- **Construction Loop & PM Staggering** (depressing inputs -15% to -30% first, state-by-state transitions, 1.15.3 Bulk Building Actions)
- **Copper Resource (1.15)** alongside Oil & Rubber (SW England, USA, Chile, Peru, Australia, Katanga, Northern Rhodesia; General Electric, Sumitomo, Norsk Hydro)
- **Socialism & Politics Rework (1.15)** — **Factory Councils** prerequisite for **Council Republic**, autonomous Trade Union law pushing & purges, Regime Change exporting, flat political strength rebalance, Women's Suffrage female commanders
- **Literacy Tuning (1.13+)** — slowed weekly literacy growth (0.5% → 0.1%) making early Public Schools + stacked Capital Universities critical
- **Reworked War Support (1.15)** — dynamic 0–100% scale, no auto-capitulation at 0% (double-zero stalemate), **Mid-War Goal Enforcement**, and infamy-free **Mirror War Goals**
- **Post-1.13 4-Class Navy Rework** — physical ships (Capital, Cruiser, Torpedo Craft, Supply), Ship Designer/Flagships, Torpedo/Sub Wolfpacks, single high-rank admiral per fleet, Coaling Stations, **1.15 Auto-Replace queue**, and **Cold System** sea freezes
- **1.15.3 Treaty Articles** — *Become Protectorate* & *Become Tributary*

### 5. Five Integrated Decision Calculators
1. **Construction Loop & Deficit Calculator** — Wooden / Iron-Frame / Steel-Frame / Arc-Welded exact inputs, price % sliders, weekly cost, £/CP, supporting buildings, rank-aware deficit verdict.
2. **Law Reform & Tax Yield Advisor** — Top 3 highest-ROI next reforms (reflects 1.15 Factory Councils → Council Republic path) + workforce-based taxation comparator.
3. **Army & 4-Class Navy Builder** — Army `50/50 Standard`, `100% Inf Defense`, `50/50 Cav Blitz`, `50/40/10 Combined` + mobilization options & supply estimates; **4-Class Navy** (`Balanced Battlefleet`, `Torpedo/Sub Wolfpack`, `Overseas Expeditionary`) with Capital/Cruiser/Torpedo/Supply counts & safe landing capacity.
4. **Infamy, Power Bloc & 1.15 Treaties** — Decay rate, years to `<25` / `0`, coalition alerts, `Become Protectorate/Tributary`, and 1.15 War Support reminders.
5. **State & MAPI Hub Scanner** — Scores Construction / Heavy Industry / Consumer Trade roles with **Copper Mines (1.15 Electrics)** and Coaling Port traits.

### 6. Readability & Companion QoL
- Clean, calm **modern dark mode** with larger proportional fonts (`14.5px` body).
- Persistent top-bar **Text Zoom (`A-` / `100%` / `115%` / `130%` / `145%` / `A+`)** buttons.
- **Pin on Top** mode for Borderless Fullscreen and auto-saved **Campaign Notes** drawer.

## License

MIT
