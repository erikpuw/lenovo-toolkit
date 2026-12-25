<p align="center">
  <img src="assets/icon.png" width="112" alt="Lenovo Toolkit icon">
</p>

<h1 align="center">Lenovo Toolkit</h1>

<p align="center"><b>A small Windows app for Lenovo laptops.</b></p>

<p align="center">
  Power modes, fans, battery, lights and Fn keys in one light window that lives in the tray.<br>
  Free, open source, written in Rust.
</p>

<p align="center"><b>English</b> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="https://github.com/erikpuw/lenovo-toolkit/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/lenovo-toolkit?label=Latest" alt="Latest release" valign="middle"></a></p>

> This is an unofficial project, not affiliated with Lenovo. It changes settings in your laptop's firmware, so use it at your own risk. Download it only from this repository's [Releases](https://github.com/erikpuw/lenovo-toolkit/releases).

## Features

| Feature | What it does |
|---|---|
| Power modes | Switch between Quiet, Balance, Performance, Extreme and Custom, depending on your laptop. Fn+Q still works. Performance, Extreme and Custom need the charger plugged in. |
| Custom mode | Set your own power limits. The app warns you about risky values, and you can go back to Lenovo's defaults at any time. |
| Fans and sensors | See temperatures, fan speed, and CPU, GPU and RAM usage. |
| Battery | Charge faster, or stop at 80% to protect the battery. Overnight charging and always-on USB are here too, along with a chart of the last 60 minutes. |
| Graphics and display | Change the GPU mode and refresh rate, or turn off the discrete GPU when nothing needs it. Fn+R cycles the refresh rate. |
| Keys and lights | Set the keyboard, logo and port lights. Lock the touchpad, Fn or Windows key. Fn+F4 mutes the microphone and Fn+F9 opens the app. |
| Notifications | A short message appears when you change the power mode, microphone, touchpad and so on. You can switch each one off, and none of them cover fullscreen games. |
| Lenovo software | Turn off Vantage, Legion Zone and Legion Space without uninstalling them. |
| Tray | Hover over the icon for a quick reading, or right-click it to change the power mode. The app can start hidden with Windows. |
| Languages | English, Vietnamese, Simplified Chinese, Japanese, Korean and Thai. Switch in Settings > App Behavior > Language, or in the top right corner of the installer. |

## Supported laptops

| Group | Lines | What works |
|---|---|---|
| Gaming | Legion, LOQ, IdeaPad Gaming | All features your laptop supports. |
| Everyday | ThinkBook, IdeaPad, Slim, Yoga, XiaoXin, Motobook, Lenovo V | Cooling modes, battery charging, always-on USB, keyboard backlight, Fn lock and refresh rate. |
| ThinkPad | ThinkPad (T, X, P, L, E, Z, X1) | Windows power mode, battery charge limit, refresh rate and system information. |

Controls your laptop does not support stay hidden.

## Screenshots

| | |
|---|---|
| ![Home](assets/screenshots/home.jpg)<br>**Home**: sensors, power mode, battery and graphics | ![Battery](assets/screenshots/battery-en.png)<br>**Battery**: 60-minute chart, power, temperature and capacity |
| ![Settings](assets/screenshots/settings.png)<br>**Settings**: language, start with Windows, minimize to tray | ![About this device](assets/screenshots/about.jpg)<br>**About this device**: model, storage, battery and network |

## Install

1. If Lenovo Toolkit is running, right-click its tray icon and choose Quit.
2. Download `lenovo-toolkit-setup-v<ver>-x64.exe` (about 6.4 MB) from the [latest release](https://github.com/erikpuw/lenovo-toolkit/releases/latest) and run it.
3. Windows asks for administrator permission, because the app talks to Lenovo's drivers. Choose Yes.

The app is not code-signed yet, so SmartScreen may show "Windows protected your PC" the first time. Click More info, then Run anyway.

## Command line (optional)

The installer also adds `lenovo-toolkit-cli`. A few examples:

```
lenovo-toolkit-cli battery set conservation
lenovo-toolkit-cli power set balance
lenovo-toolkit-cli fan sensors
```

Run it without arguments to list every command. Some commands need an administrator terminal.

## Build

You need Windows x64, a recent stable Rust and the Windows SDK.

```
cargo test --workspace

# Build the installer into dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
```

## Credits and license

The idea and the way this app talks to Lenovo hardware come from [LenovoLegionToolkit](https://github.com/BartoszCichecki/LenovoLegionToolkit) by Bartosz Cichecki and the version maintained by the [LenovoLegionToolkit-Team](https://github.com/LenovoLegionToolkit-Team/LenovoLegionToolkit). Thank you to the authors. This version was rewritten in Rust by erikpuw and leaves out many of their features, such as macros, automation and per-key RGB.

Released under the [GNU GPL v3.0](LICENSE).
