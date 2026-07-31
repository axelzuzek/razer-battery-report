<h1 align="center">razer-battery-report</h1>

<p align="center">
  <b>Lightweight Razer battery percentage tray indicator</b>
</p>

<p align="center">
  <img src="img/demo.png" alt="Razer Battery Report tray icon preview">
</p>

Display the exact battery level of supported wireless Razer devices directly in the system tray - without Razer Synapse.

This fork adds dynamically rendered percentage icons, color-coded battery levels and configurable icon sizes.

## Features

* Exact battery percentage displayed directly in the system tray
* No Razer Synapse required
* Color-coded percentage display:

  * 50-100%: green
  * 40-49%: yellow
  * 30-39%: orange
  * 0-29%: red
* Configurable tray icon size:

  * Small
  * Medium
  * Large
* Icon-size changes are applied immediately
* Settings are stored in `config.toml`
* Automatic device detection
* Support for multiple detected devices
* Device selection through the tray menu
* Optional Windows autostart
* Optional battery notifications
* Cached battery state while a device is sleeping
* Low background resource usage

Windows is the primary supported and tested platform.

The architecture also contains a Linux tray implementation using `ksni`, but additional platform-specific testing may be required.

## Supported devices

* Razer DeathAdder V3 Pro
* Razer DeathAdder V3 HyperSpeed
* Razer DeathAdder V2 Pro

> **Note:** Additional Razer devices can be added by defining their HID identifiers. Contributions and pull requests are welcome.

## Usage

Run `razer-battery-report.exe`.

The application appears in the system tray and automatically searches for supported Razer devices.

Right-click the tray icon to access:

* Device selection
* Icon size
* Notifications
* Autostart
* Log window
* About
* Restart
* Quit

### Tray icon colors

The displayed percentage changes color according to the current battery level:

| Battery level | Color  |
| ------------- | ------ |
| 50-100%       | Green  |
| 40-49%        | Yellow |
| 30-39%        | Orange |
| 0-29%         | Red    |

The configured notification thresholds are independent from these icon colors.

### Tray icon size

Right-click the tray icon and choose:

* `Icon size: Small`
* `Icon size: Medium`
* `Icon size: Large`

The selected size is applied immediately and saved in the application configuration.

## Installation

Prebuilt releases can be published on the repository's [Releases](https://github.com/axelzuzek/razer-battery-report/releases) page.

Until a prebuilt release is available, build the application from source as described below.

After building:

1. Move `razer-battery-report.exe` to a permanent location, for example:

   ```text
   C:\Program Files\Razer Battery Report\
   ```

2. Start the executable.

3. Enable autostart through the application's tray menu if desired.

A manually created Startup-folder shortcut is no longer required when the built-in autostart option is used.

## Building from source

### Requirements

* [Rust](https://www.rust-lang.org/tools/install)
* [Git](https://git-scm.com/)
* Microsoft Visual C++ Build Tools when building with the Windows MSVC target

### Clone and build

```powershell
git clone https://github.com/axelzuzek/razer-battery-report.git
cd razer-battery-report
git switch feature/percentage-tray-icons
cargo build --release --locked --target x86_64-pc-windows-msvc
```

The executable will be created at:

```text
target\x86_64-pc-windows-msvc\release\razer-battery-report.exe
```

For the default Rust target, you can also use:

```powershell
cargo build --release --locked
```

The executable will then normally be located at:

```text
target\release\razer-battery-report.exe
```

### Run tests

```powershell
cargo test
```

### Format the source code

```powershell
cargo fmt
```

## Configuration

The application stores its settings in `config.toml` using the standard configuration directory for the operating system.

On Windows, this is normally located below the user's AppData directory.

Persisted settings include:

* Selected device
* Notification state
* Battery notification thresholds
* Tray icon size

Example:

```toml
icon_size = "medium"
```

Possible values:

```text
small
medium
large
```

## How it works

### Architecture

The application uses separate threads for the user interface and device communication:

1. **Main thread**

   * System tray
   * Menu interactions
   * Operating-system event loop
   * Tray icon updates

2. **Worker thread**

   * HID communication
   * Device discovery
   * Battery polling
   * Device-state management

### Polling strategy

* **Hotplug check**

  * Performs a lightweight USB-device scan
  * Detects connections and disconnections
  * Does not intentionally wake a sleeping mouse

* **Battery query**

  * Sends HID reports to retrieve the actual battery level
  * Runs at a longer configurable interval

* **State caching**

  * Retains the last known battery value while a device is sleeping
  * Avoids unnecessary connection notifications when the device wakes up

### Percentage icons

Percentage icons from 0 through 100 are rendered when the application starts and stored in memory.

The application does not redraw the icon on every battery update. It selects the already rendered icon corresponding to the current battery level and configured size.

This keeps regular tray updates lightweight.

### Notifications

Notifications are emitted only for relevant state changes, such as:

* Device connected
* Device disconnected
* Charging started
* Battery fully charged
* Low battery
* Critical battery level

## Adding support for another device

Add the device identifiers required by the application's device registry, including values such as:

* Device name
* Product ID
* HID interface
* Usage page
* Usage
* Transaction ID when required

Useful identifiers can often be found in the [OpenRazer device definitions](https://github.com/openrazer/openrazer).

When contributing support for another device, please include:

* Exact device model
* Wired product ID
* Wireless product ID
* Tested connection mode
* Confirmation that battery reporting works

## Development status

This project is under active development.

Possible future improvements include:

* Manual device refresh through the tray menu
* Additional Razer devices
* More configurable polling intervals
* Additional icon themes
* Improved Linux testing
* Automated release builds

## Upstream project

This repository is based on:

* [xzeldon/razer-battery-report](https://github.com/xzeldon/razer-battery-report)
* Branch: `refactor/architecture-rewrite`

The percentage tray icons, color ranges and configurable icon sizes were added in this fork.

## Acknowledgments

* [OpenRazer](https://github.com/openrazer/openrazer)
* [razer-battery-checker](https://github.com/spozer/razer-battery-checker)
* [Elem - Logitech Battery Level Tray Indicator](https://github.com/Fuwn/elem)
