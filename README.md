# Pomo 🍅

A neumorphic pomodoro and meditation timer with light and dark themes.

[فارسی](README.fa.md)

![Pomo](docs/preview.png)

## Features
- Focus, short break and long break, with ±5 minute buttons
- Analog dial and four digital clock styles
- Built-in chime or your own alarm sound
- Ambient sounds: rain, brown noise, ocean waves
- Meditation with three breathing patterns (Coherent, Box, 4-7-8)
- Do not Disturb (mutes the app's own sounds) and a day streak

## Install
Downloads are on the **Releases** page.

| Platform | File | Notes |
|---|---|---|
| Windows 10/11 (64-bit) | `Pomo-Setup.exe` or `pomo.exe` | Unsigned: in SmartScreen choose *More info*, then *Run anyway* |
| Android | `pomo.apk` | Allow installs from unknown sources. You may need to uninstall the old version before updating |
| iOS | `pomo-unsigned.ipa` | Unsigned: it must be signed with your own Apple account before it can be installed |

On mobile, the alarm only rings while the app is open.

## Build from source
- Windows (Rust): `cd windows && cargo build --release`
- Mobile (Flutter): see `mobile/README.md`

The Geist font is licensed under the OFL (`windows/assets/LICENSE.TXT`).
