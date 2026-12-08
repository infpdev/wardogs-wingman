<p align="center">
  <img src="/src-tauri/icons/128x128.png" alt="Wingman Icon">
</p>

<h1 align="center">Wingman</h1>

[![GitHub release](https://img.shields.io/github/v/release/infpdev/wardogs-wingman?style=for-the-badge)](https://github.com/infpdev/wardogs-wingman/releases)
[![GitHub downloads](https://img.shields.io/github/downloads/infpdev/wardogs-wingman/total?style=for-the-badge)](https://github.com/infpdev/wardogs-wingman/releases)
[![Platform](https://img.shields.io/badge/platform-Windows-blue?style=for-the-badge)]()

## Why Wingman?

After extensive (and *absolutely* unverified) research, we discovered that logistics players spend an alarming amount of time holding down keys. Symptoms include tired fingers, questionable keyboard ergonomics, and an uncontrollable urge to use the other hand for literally anything else.

Wingman was born to solve this global crisis.

Whether you want to grab a cup of coffee, scroll through a reel, or simply give your fingers a well-deserved vacation, Wingman has your back.

Less key holding, more hauling. Your fingers weren't enlisted for logistics duty.


<br>
<p align="center"><b>Video Tutorial</b></p>

<p align="center">
  <a href="https://youtu.be/penWWLSXyjU">
    <img src="https://img.youtube.com/vi/penWWLSXyjU/maxresdefault.jpg" width="90%" style="max-width: 1000px;" alt="Wingman Full Tutorial">
  </a>
</p>

## Contents
- [Why Wingman?](#why-wingman)
- [Contents](#contents)
- [Features](#features)
- [Requirements](#requirements)
- [What Wingman Is (and Isn't)](#what-wingman-is-and-isnt)
- [Disclaimer](#disclaimer)
- [Getting Started](#getting-started)
- [Detailed Usage](#detailed-usage)
  - [Forward Holder](#forward-holder)
  - [Deposit / Revive Holder](#deposit--revive-holder)
  - [Build Holder](#build-holder)
  - [Logistics Macros](#logistics-macros)
  - [Keybinds](#keybinds)
  - [Other Features](#other-features)
- [Architecture](#architecture)
- [Build from Source](#build-from-source)
- [Feedback](#feedback)
- [Support the project ᓚᘏᗢ](#support-the-project-ᓚᘏᗢ)

## Features

- **Forward holder** — Holds your configured **forward** or helicopter **collective** keys down while activated.
- **Deposit holder** — Holds your configured **deposit / revive** key down while activated.
- **Build holder** — Holds your configured **build** mouse button down while activated.
- **Logistics macros** — Purchase **Build**, **Ammo**, **Fuel**, or **Mechanical** pallets using configurable function keys. Supports optional double purchases for Urals.
- **WARDOGS binding sync** — Reads the WARDOGS keybinds file and configures Wingman to match.
- **Status overlay** — Displays holder states and key hints while you play.
- **Update checker** — Notifies you when a newer version is available, with release notes and a link to the latest GitHub release.

## Requirements

- **Windows** (tested on Windows 11)
- **WARDOGS**
- **Administrator privileges** (required for keyboard and mouse input functionality)
- **16:9** screen aspect ratio (required for logistics macros only)
- Internet connection (optional, required only for update checks)
- 2457297501 cats (not required, but highly recommended)

> [!NOTE]
> Logistics macros use screen-position clicks scaled from a 1920×1080 reference and are designed for fullscreen 16:9 gameplay. On unsupported aspect ratios, Wingman displays a warning that clicks may miss and provides a GitHub link to request support. You can permanently dismiss this warning using the checkbox.

## What Wingman Is (and Isn't)

<details>
<summary>Is Wingman a mod?</summary>

No. Wingman is an external Windows application that runs alongside WARDOGS. It does not modify the game's files or require modifying the game installation.

</details>

<details>
<summary>Does it access game memory or inject anything into WARDOGS?</summary>

No. Wingman does not read or modify the game's memory, inject DLLs, or hook into the game process. It uses Windows input APIs to handle keyboard and mouse events externally.

</details>

<details>
<summary>How does it work, then?</summary>

Wingman uses Windows APIs to monitor and send keyboard and mouse inputs. It also detects whether WARDOGS is the active window, allowing its features to respond appropriately to game focus.

</details>

<details>
<summary>Does Wingman provide a gameplay advantage?</summary>

Wingman is intended as a companion utility, not a tool for gaining an unfair gameplay advantage. Its features are designed for specific input-related conveniences, rather than modifying game mechanics or accessing hidden game information.

</details>

<details>
<summary>Is it safe to use? Can I get banned?</summary>

In **THE HOTZONE – Episode 2: Anti-Cheat**, Joe Brammer (Executive Producer at BULKHEAD) stated at **10:37**:

> "We don't ban anyone for using auto clickers. You can safely use an auto clicker."

However, later in the episode (**34:39**), he clarified that while an auto-clicker alone isn't grounds for a ban, its detection can contribute to a case when combined with other suspicious activity. The team also recommended against using one.

Wingman is developed with these statements in mind. However, these comments specifically address auto-clickers and should not be interpreted as blanket approval of every feature or automated input. Wingman is an independent external application, and using features in ways they weren't designed or intended for may violate the game's rules.

**Source:** [THE HOTZONE | EP2 | Anti Cheat](https://www.youtube.com/watch?v=V4o4QQBejAE)
</details>

## Disclaimer

**Wingman** is an independent hobby project developed while learning Rust. It is intended for convenience and experimentation, not to provide an unfair gameplay advantage or circumvent WARDOGS' intended mechanics. Please use it responsibly and in accordance with the game's rules. Use at your own discretion.

## Getting Started

> 🔍 VirusTotal scan (for transparency only.): https://infpdev.netlify.app/?vt=wingman


<p align="center">
  <img src="public/Wingman.png" width="100%" style="max-width: 1000px;" alt="Wingman UI">
</p>

1. Download and run the [Wingman installer](https://github.com/infpdev/wardogs-wingman/releases/latest/download/Wingman-Setup.exe).
2. Approve the UAC prompt when launching Wingman.
3. WARDOGS will be focused automatically if it's running.
4. Refer to the keybinds displayed in the overlay or the app and use them to activate the features.

## Detailed Usage

> [!NOTE]
> On first launch, Wingman will attempt to read your WARDOGS keybinds file and configure itself to match. If it cannot find the file, it will use the default keybinds. You can manually configure the keybinds in Wingman's settings.
>
> Subsequent changes to WARDOGS keybinds will be automatically detected and applied by Wingman, unless you have manually overridden the corresponding keybinds in Wingman.

### Forward Holder

Holds the configured **throttle** or **collective raise** key down, allowing you to keep moving forward without having to hold the key yourself.

**Usage:**
- Refer to the overlay for the appropriate keybinds. There will be two: one for a ground vehicle's **throttle** and one for a helicopter's **collective raise**. Use the appropriate one for your vehicle.
- Press the key combination to start holding the key down.
- Press the **throttle**, **brake**, **collective raise** or **collective lower** key to stop holding it down.

**Example:** If your **throttle** key is `W` and your **collective raise** key is `Shift`, press `Alt+W` to start holding the throttle down. Press `W` or `S` (brake keybind) to stop. Similarly, press `Alt+Shift` to start holding collective raise, then press `Shift` or `Ctrl` (collective lower keybind) to stop.

### Deposit / Revive Holder

Holds the configured **deposit / revive** key down. This helps prevent the action from being interrupted, since depositing and reviving require holding the key for an extended period.

**Usage:**
- Refer to the overlay for the appropriate keybind.
- Hold the key (usually `F`) for 1.5 seconds to start holding it down.
- Press the **deposit / revive** key once after depositing or reviving to stop holding it down.
- Repeat the process for subsequent deposits or revives.

**Example:** If your **deposit / revive** key is `F`, hold `F` for 1.5 seconds to start holding it down. Press `F` once after depositing or reviving to stop.

### Build Holder

Holds the configured **build** mouse button down, helping reduce finger fatigue when building requires holding the button for an extended period.

**Usage:**
- Refer to the overlay for the appropriate keybind.
- Press the key combination to start holding the mouse button down.
- Press the **build** mouse button once after building to stop holding it down.

**Example:** If your **build** mouse button is the left mouse button, press `Alt+LMB` to start holding it down, then press `LMB` once after building to stop.

### Logistics Macros

Purchase **Build**, **Ammo**, **Fuel**, or **Mechanical** pallets using configurable function keys. Optionally purchase two of the same pallet for Urals.

**Usage:**
- Refer to the app for the appropriate keybinds.
- Press the corresponding function key to purchase the desired pallet.
- Enable the **Buy Twice** option to purchase two of the selected pallet with one key press. Otherwise, one pallet will be purchased per key press.

**Example:** If your **Build** key is `F9`, press `F9` to purchase a Build pallet. If your **Ammo** key is `F10`, press `F10` to purchase an Ammo pallet. If you're driving a Ural and need two Build pallets, enable **Buy Twice** and press `F9` once.

> [!WARNING]
> Due to a known issue, the first logistics purchase of each match may fail. If the pallet isn't purchased, simply press the corresponding function key again.

### Keybinds

Although keybinds are configurable, changing them is not recommended unless you have a specific reason. Each keybind should match the corresponding control in WARDOGS; otherwise, Wingman may hold down the wrong key.

Wingman already syncs its keybinds with WARDOGS, so manually changing them in Wingman is generally unnecessary.

### Other Features

- **Status Overlay** — Displays the current state of the holders and key hints while you play.
- **Update Checker** — Notifies you when a newer version is available, with release notes and a link to the latest GitHub release.
- **Window Positioning** — Double-click the title bar to center the app window.
- **GitHub Links** — Click the bug icon or app title to open the corresponding GitHub page.

## Architecture

```text
wingman/
│
├── src/                              # Frontend (React, TypeScript, Tailwind)
│
├── src-tauri/
│   ├── capabilities/
│   │   └── default.json              # Tauri permissions and application capabilities
│   │
│   ├── icons/                        # Application icons and Windows branding assets
│   │
│   ├── src/
│   │   ├── commands/
│   │   │   ├── bindings.rs           # Tauri commands for managing keybindings
│   │   │   └── mod.rs                
│   │   │
│   │   ├── config/
│   │   │   ├── config.rs             # Configuration structures and defaults
│   │   │   ├── game_config_parser.rs # Parsing WARDOGS configuration files
│   │   │   ├── ini_watcher.rs        # Watching game configuration changes
│   │   │   ├── persistence.rs        # Loading and saving application settings
│   │   │   └── mod.rs                
│   │   │
│   │   ├── feat/
│   │   │   ├── bob.rs                # Build holder implementation
│   │   │   ├── deposit.rs            # Deposit holder implementation
│   │   │   ├── forward.rs            # Forward holder implementation
│   │   │   ├── logistics.rs          # Logistics macros implementation
│   │   │   └── mod.rs                
│   │   │
│   │   ├── input/
│   │   │   ├── core/
│   │   │   │   ├── event.rs          # Keyboard event definitions
│   │   │   │   ├── key.rs            # Keyboard key representations
│   │   │   │   ├── mouse.rs          # Mouse button representations
│   │   │   │   ├── registry.rs       # Input bindings, pressed keys and callbacks
│   │   │   │   └── mod.rs            
│   │   │   │
│   │   │   ├── platform/
│   │   │   │   ├── injector.rs       # Sending keyboard and mouse input events
│   │   │   │   ├── input_consts.rs   # Windows input constants
│   │   │   │   ├── input_types.rs    # Windows input structure definitions
│   │   │   │   ├── windows.rs        # Windows keyboard and mouse hooks
│   │   │   │   └── mod.rs            
│   │   │   │
│   │   │   └── mod.rs                
│   │   │
│   │   ├── wardogs/
│   │   │   ├── focus.rs              # WARDOGS focus getters
│   │   │   ├── status.rs             # Status overlay implementation
│   │   │   ├── wardogs.rs            # WARDOGS-specific application logic
│   │   │   └── mod.rs                
│   │   │
│   │   ├── lib.rs                    # Application setup and module registration
│   │   ├── logging.rs                # Application logging configuration
│   │   └── main.rs                   # Application entry point
│   │
│   ├── build.rs                      # Build-time configuration and Windows manifest
│
├── build_scripts/
│   └── inno_setup.iss                # Inno Setup installer configuration
│
├── version.json                      # Application version history
│
└── README.md                         # This file
```

## Build from Source

Want to contribute or run Wingman from source? Follow these steps:

1. Clone the repository:

   ```bash
   git clone https://github.com/infpdev/wardogs-wingman.git
   cd wardogs-wingman
   ```

2. Install the following prerequisites if you haven't already:
   - [Bun](https://bun.sh/)
   - [Rust toolchain](https://www.rust-lang.org/tools/install)
   - [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (required by Tauri for Windows builds)

3. Install dependencies and start the development build:

   ```bash
   bun install
   bun run tauri dev
   ```

## Feedback

Found a bug, have an idea for a feature, or need support for your screen aspect ratio? Feel free to open an issue:

- [Report a bug](https://github.com/infpdev/wardogs-wingman/issues/new?template=bug_report.md)
- [Request a feature](https://github.com/infpdev/wardogs-wingman/issues/new?template=feature_request.md)
- [Request support for a new screen aspect ratio](https://github.com/infpdev/wardogs-wingman/issues/new?template=resolution_support.md)


## Support the project ᓚᘏᗢ

while this project does not require funding, if you find it useful, consider feeding my car (or a stray car) some tuna.

i’ll make sure to pet the car for you, and also post a picture of the car with your tag below it :]

[![buy my car a tuna](https://img.shields.io/badge/buy%20my%20car%20a%20tuna-%F0%9F%90%9F-pink?style=for-the-badge)](https://github.com/sponsors/infpdev)

here's a car for reading this far C:

```text
         ⠀⠀⠀⠀⢠⡶⠚⢷⣤⡀⠀⠀⠀⠀⠀⣲⡶⠛⠻⣆⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
         ⠀⠀⠀⢠⡿⠁⠀⠀⠙⣷⣄⠀⢀⣴⡟⠁⠀⠀⢷⢹⡆⠀⠀⠀⠀⠀⠀⠀⠀⠀
         ⠀⠀⠀⣾⠃⠀⠠⠶⠚⠛⠛⠛⠛⠋⠀⠀⣀⡀⢸⠈⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀
         ⠀⠀⢸⣏⡔⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠚⠉⠉⣿⠀⢹⠀⠀⠀⠀⠀⠀⠀⠀⠀
         ⠀⠀⢾⠏⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠸⠀⢸⡇⠀⠀⠀⠀⠀⠀⠀⠀
         ⠀⢠⣿⢠⣶⡆⠀⠀⠀⠀⣀⣀⠀⠀⠀⠀⠀⠀⠀⠀⢸⡇⠀⠀⠀⠀⠀⠀⠀⠀
         ⢒⡾⠁⠘⠟⠁⠀⠀⠀⠀⣿⣿⡆⠀⠀⠀⠀⠀⠀⠀⢸⡇⠀⠀⠀⠀⠀⠀⠀⠀
         ⠉⣧⠀⠀⠀⠀⠃⠀⠀⠀⠈⠉⠠⣍⠀⠀⠀⠀⠀⠀⣸⡇⢀⣤⠶⠛⠛⠻⢦⣄
         ⠀⠸⣧⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣰⡟⣴⠟⠁⠀⠀⠀⠀⠀⢻
         ⠀⠀⠀⠛⣷⡦⠀⠀⠀⠀⠀⠀⠀⠀⣀⣀⣤⡴⠞⠋⢠⡟⠀⠀⠀⠀⠀⠀⢀⡾
         ⠀⠀⠀⢰⡿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠳⣤⡀⢸⠃⠀⠀⠀⠀⢠⡶⠟⠁
         ⠀⠀⠀⣸⠇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠘⢷⣹⡄⠀⠀⠀⠀⣼⠀⠀⠀
         ⠀⠀⠀⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢿⣇⠀⠀⠀⠀⢹⡄⠀⠀
         ⠀⠀⠀⢸⡀⢀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⣿⡄⠀⠀⠀⠈⣧⠀⠀
         ⠀⠀⠀⢸⡇⠘⡇⠀⠀⠀⠀⠀⠀⠀⣀⠀⠀⠀⠀⠀⠀⢸⣿⠀⠀⠀⠀⢹⡇⠀
         ⠀⠀⠀⢸⡇⠀⠙⠀⠀⠀⠀⠀⢠⠞⠁⠀⠀⠀⠀⠀⠀⠀⣿⠇⠀⠀⠀⢸⡇⠀
         ⠀⠀⠀⢸⡇⠀⢸⡆⠀⠀⠀⠀⣟⠀⠀⠀⠀⠀⠀⠀⠀⠀⠛⠀⠀⠀⠀⣸⠇⠀
         ⠀⠀⠀⢸⣿⠀⠀⡇⠀⠀⠀⠀⣿⡀⠀⠀⠀⠀⠀⠀⠀⢀⡇⠀⠀⢀⣴⡟⠀
         ⠀⠀⠀⠘⠿⠶⢶⢧⣦⣦⡴⢾⣥⣽⣤⣤⣤⣤⣤⣤⡴⣯⡤⠛⠋⠀⠀⠀
```