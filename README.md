# Victoria 3 META Companion (`vic3meta-guide`)

A fast, lightweight, offline-first **native Rust GUI** companion app for **Victoria 3 (Patch 1.15.3 "Ivan-Chai" / *State & Revolution*)** targeting **Windows 11 (x86_64)** — designed with a clean, calm **modern dark mode**, comfortable larger text, adjustable **UI Zoom (`100%`–`145%` + `A-`/`A+`)**, and an **Always-On-Top** pin mode for Borderless Fullscreen play.

---

## Quick Download (Windows 11 — No Setup Needed)

Just want to run the app without installing Rust or developer tools?

- **Direct Download (Latest `.exe`):** [`vic3meta-guide.exe`](https://github.com/daniskau/vic3meta-guide/releases/latest/download/vic3meta-guide.exe)
- **All Releases:** [GitHub Releases Page](https://github.com/daniskau/vic3meta-guide/releases/latest)

### How to Run
1. Download **`vic3meta-guide.exe`** from the link above (~3.8 MB standalone executable — no installer or extra files needed).
2. Double-click **`vic3meta-guide.exe`** to launch.
3. **If Windows SmartScreen appears** (*"Windows protected your PC"*): this is normal for unsigned open-source `.exe` files. Click **More info** → **Run anyway**.

*(Tips: Use **`Text: A-  100%  115%  130%  145%  A+`** in the top bar for comfortable reading on a second monitor, and click **Pin on Top** while playing Victoria 3 in Borderless Fullscreen.)*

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

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs `cargo test` and `cargo build --release --locked` on `windows-latest` for every push and PR to `main` (uploading `vic3meta-guide.exe` as a workflow artifact). Pushing a version tag like `v0.3.0` automatically creates a GitHub Release with `vic3meta-guide.exe` attached.

---

## Features (v0.3.0)

### 1. Country & Playstyle Launcher + Separate Saved Campaigns
- **24 curated starting countries** (with aliases like `uk`, `usa`, `china`, `ottomans`) + **4 custom country archetypes**, each pre-loaded with accurate **1836 starting laws and starting techs**.
- **Saved Campaigns Manager:** Each run stores its own separate checklist, researched techs, active laws, era, and notes — switch between campaigns cleanly or start a fresh run anytime.

### 2. Live **Up Next** Sidebar & Tailored Campaign Roadmap
- Bottom-left sidebar displays your live, clickable **Next Roadmap Step**, **Next Best Tech**, and **Top Law Reform** — click any card to jump directly to it.
- Interactive phase-by-phase checklist (**Day 0**, **Early 1836–1854**, **Mid 1855–1884**, **Late 1885–1936**).

### 3. Interactive Tech Rush Advisor (Accurate 1836 Starts)
- **28 high-impact Patch 1.15.3 META technologies** across `Production`, `Society`, and `Military` with prerequisite checking and country-accurate **1836 starting techs** pre-checked on fresh runs (plus a **"Load 1836 Starting Techs"** reset button).

### 4. **"What Should I Build Next?"** Market Helper *(NEW in v0.3.0)*
- Mark any of 16 core Patch 1.15.3 goods (`Iron`, `Coal`, `Copper`, `Electricity`, `Transportation`, `Steel`, `Tools`, `Oil`, `Rubber`, `Paper`, etc.) as **+25%+ Expensive** or **Shortage!** — or click presets (`Iron-Frame Loop`, `Steel-Frame Transition`, `1.15 Electrics & Copper`).
- Generates an instant prioritized build queue specifying **Build Locally (Non-Tradable)**, **Build in MAPI Hub**, or **Build or Import (World Market)**.

### 5. **SUPER Companies** META Series & Full Patch 1.15.3 Guide Library (`36` Guides)
- One-click **`SUPER Companies Guide (4)`** button in **META Guides** covering:
  1. Vertical integration, **Investment Rights**, and **Regional HQs** using *foreign* investment pools.
  2. **Company Charters Tier List** (`Investment > Industry > Trade >> Colonization`) & the **Temporary Monopoly Kickstart** trick.
  3. **Prestige Goods & Cultural Obsession Farming** (Top 3 Global Producer + 100 Prosperity + 2x intoxicant obsession odds).
  4. **Best SUPER Companies by Era (1.15.3)** — **Erste Brünner**, Krupp/Carnegie/Cockerill, General Electric/Sumitomo/Norsk Hydro (Copper/Electrics), Ford, and Shell/Standard Oil/Branobel.
- Full coverage of **1.15.3 ("Ivan-Chai" / *State & Revolution*)**: dynamic 0–100% War Support & Mid-War Enforcement, post-1.13 4-class Navy rework, Factory Councils → Council Republic, and 1.15 Copper.

### 6. Multi-Formation Army & 4-Class Navy Planner *(Upgraded in v0.3.0)*
- Plan your **entire empire's army mix** across multiple editable formations (`50/50 Standard`, `70/30 Early Line`, `100% Inf Defense`, `50/50 Cav Blitz`, `50/40/10 Combined`) with per-formation roles, commander trait pairings, **combined empire totals**, and **aggregated wartime supply demand** — alongside the **4-class Navy Builder** (`Balanced Battlefleet`, `Torpedo/Sub Wolfpack`, `Overseas Expeditionary`).

### 7. Additional Decision Calculators
- **Construction Loop & Deficit Calculator** (Wooden / Iron-Frame / Steel-Frame / Arc-Welded, price % sliders, £/CP, rank-aware deficit verdict)
- **Law Reform & Tax Yield Advisor** (top 3 next reforms + workforce-based taxation comparator)
- **Infamy, Power Bloc & 1.15 Treaties** (decay rate, `<25`/`0` timers, coalition alerts)
- **State & MAPI Hub Scanner** (scores Construction, Heavy Industry, and Consumer/Trade roles including **1.15 Copper**)

## License

MIT
