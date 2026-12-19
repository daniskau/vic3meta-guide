# Victoria 3 META Companion (`vic3meta-guide`)

A fast, lightweight, offline-first **native Rust GUI** companion app for **Victoria 3** targeting **Windows 11 (x86_64)**. Built with `eframe` / `egui` (`glow`) for tiny binary size, instant startup, and minimal RAM usage while running alongside the game (including an **Always-On-Top** pin mode for borderless fullscreen).

---

## Features

### 1. Country & Direction Launcher
- **24 curated starting countries** with aliases (`uk`, `usa`, `china`, `ottomans`, etc.): Great Britain, France, Prussia, Austria, Russia, United States, Great Qing, Japan, Ottoman Empire, Spain, Brazil, Belgium, Sweden, Sardinia-Piedmont, Two Sicilies, Netherlands, East India Company, Egypt, Persia, Sikh Empire, Korea, Mexico, Sokoto, and Dai Nam.
- **Custom country support**: type *any* country in Victoria 3 and choose one of **4 tailored archetypes** (European/Recognized Minor, Unrecognized Major, Unrecognized Minor, Colonial/Vassal Subject).
- **8 strategic play directions**:
  - Hyper-Industrial GDP Maxing
  - Map Painting & World Domination
  - Playing Tall & Max SoL
  - Colonial & World Market Monopoly
  - Unrecognized Modernization & Recognition
  - Subject Swarm & Power Bloc Dominance
  - Fast Unification / Formable Rush
  - Trade Union & Cooperative Snowball
- **Recent campaigns** quick-resume strip and local auto-persistence across restarts (including checklist progress, active laws, and campaign notes).

### 2. Tailored Campaign Roadmap
- Interactive phase-by-phase checklist (**Day 0**, **Early Game 1836–1854**, **Mid Game 1855–1884**, **Late Game 1885–1936**) combining country-specific openers, key MAPI resource states, bottlenecks, signature mechanics, recommended Power Bloc & Companies, and direction milestones.
- Progress bar, priority badges (`CRITICAL`, `HIGH`, `META`), phase filters, and hide-completed toggle.

### 3. Searchable v1.9+ META Compendium
- Instant keyword search, Category filters, and Era filters across **30 deep strategy guides** covering:
  - Construction Loop, MAPI, Deficit Spending & Interest Math, Depeasanting, Laissez-Faire, Early Gold Rushes
  - Breaking Landowners & Corn Laws, Economic/Taxation Tier Lists, Institutions, Consumption Taxes, Multiculturalism
  - Early/Mid/Late Tech Rush Orders & University Innovation Cap Math
  - Companies & Charters (`1.9+`), Prestige Goods, World Market Trade Centers & Treaties, Oil/Rubber Monopolies
  - Power Bloc Types & S-Tier Principles, Infamy Thresholds, Zero-Infamy Diplomatic Tricks
  - **50/50 Infantry/Artillery** Army Meta, Attack/Defense General Splitting, Mobilization Options, 50/50 Navy & Penalty-Free Invasions
  - Signature Country Openers (Super Germany, Great Qing, Meiji Japan, Peaceful 1B+ GDP USA)

### 4. Five Integrated Decision Tools
1. **Construction Loop & Deficit Spending Calculator**: Wooden / Iron-Frame / Steel-Frame / Arc-Welded exact inputs, local market price % sliders, weekly cost & £/CP, recommended supporting building levels, treasury-safe sector count, and rank-aware deficit verdict.
2. **Law Reform & Taxation Advisor**: Set current laws to get your **top 3 highest-impact next reforms** (with supporting/opposing IGs) plus a workforce-driven Taxation Law Yield Comparator (`Consumption-Based`, `Land-Based`, `Per Capita`, `Proportional`, `Graduated`).
3. **Army & Navy Composition Builder**: Live splits for `50/50 Standard`, `100% Infantry Defense`, `50/50 Cav Blitz`, and `50/40/10 Combined`, general Attack/Defense recommendation, estimated Offense/Defense stats, wartime supply demand, and 50/50 Navy + penalty-free invasion capacity.
4. **Infamy, Diplomacy & Power Bloc Advisor**: Projected infamy tier (`Reputable` → `Pariah`), annual decay rate with Influence bonus, years to `<25` and `0`, coalition alerts, and zero-infamy expansion reminders.
5. **State & MAPI Hub Evaluator**: Check resource and modifier traits (Iron, Coal, Wood, Sulfur, Lead, Oil, Rubber, Gold, River +5% MAPI, Harbor, High Pop) to score Construction / Heavy Industry / Consumer Trade roles and get the ideal vertical building stack.

### 5. Companion QoL
- **Pin On Top** toggle keeps the window floating over Victoria 3 (Borderless Fullscreen).
- **Era Switcher** (`1836`, `1855`, `1885`, `1910`) in the top bar.
- Collapsible **Campaign Notes** scratchpad (auto-saved locally).

---

## Running on Windows 11 (x86_64)

### Option A: Build from Source
On Windows 11, you can build with either the MSVC or GNU Rust toolchain:

```powershell
# Run unit tests
cargo test

# Build optimized standalone executable (LTO + stripped)
cargo build --release

# Launch the app
.\target\release\vic3meta-guide.exe
```

> **Note for GNU toolchain (`x86_64-pc-windows-gnu`)**: Ensure MinGW-w64 binutils (`dlltool.exe`) is on `PATH` (for example via WinLibs: `winget install BrechtSanders.WinLibs.POSIX.UCRT`).
>
> **Note for MSVC toolchain (`x86_64-pc-windows-msvc`)**: Works out of the box with Visual Studio Build Tools ("Desktop development with C++").

### Option B: GitHub Actions Artifact
Every push to `main` builds and uploads `vic3meta-guide-windows-x64` (`vic3meta-guide.exe`) via `.github/workflows/ci.yml`.

---

## Project Layout

```text
src/
├── main.rs            # Native window entrypoint (no console window in release)
├── models.rs          # Domain types, law enums, campaign persistence schema
├── theme.rs           # Victorian Grand Strategy dark theme & styled widgets
├── engine.rs          # Roadmap generator, calculators & unit tests
├── data/
│   ├── countries.rs   # 24 country profiles + 4 custom archetypes
│   ├── directions.rs  # 8 play direction blueprints
│   └── meta_guides.rs # 30 modern Victoria 3 (1.9+) META entries
└── ui/
    ├── mod.rs         # Shell, top bar, sidebar, notes panel, persistence
    ├── launcher.rs    # Country search + direction picker screen
    ├── roadmap.rs     # Interactive campaign checklist view
    ├── compendium.rs  # Searchable META guide browser
    └── tools.rs       # All 5 interactive decision tools
```

## License

MIT
