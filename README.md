<div align="center">

<img width="112" height="112" alt="zapp" src="docs/screenshots/icon-128.png" />

# zapp

**Quiet Windows bypass for YouTube and Discord.**  
A soft-minimal client for zapret / Flowseal — including **zapret2 / winws2**. One Smart check finds a working mode, then zapp stays out of the way in the tray.

[![Release](https://img.shields.io/github/v/release/krwg/zapp?style=flat-square&labelColor=0a0a0a&color=e8e8e8)](https://github.com/krwg/zapp/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/krwg/zapp/total?style=flat-square&labelColor=0a0a0a&color=c8c8c8)](https://github.com/krwg/zapp/releases)
[![License](https://img.shields.io/badge/license-MIT-6e6e6e?style=flat-square&labelColor=0a0a0a)](LICENSE)
![Windows 10/11](https://img.shields.io/badge/Windows-10%2F11%20x64-5a5a5a?style=flat-square&labelColor=0a0a0a)
![zapret2](https://img.shields.io/badge/engine-zapret2%20%2F%20winws2-3d3d3d?style=flat-square&labelColor=0a0a0a)
![Tauri](https://img.shields.io/badge/ui-Tauri%202-2a2a2a?style=flat-square&labelColor=0a0a0a)

[English](README.md) · [Русский](README.ru.md) · [Site](https://krwg.github.io/zapp/) · [Releases](https://github.com/krwg/zapp/releases)

<img
  src="https://github.com/user-attachments/assets/663f3cac-15ca-43ca-9668-9c4c5928ed58"
  alt="Screenshot 2026-12-08 015933"
  width="1378"
  height="913"
/>

</div>

I made zapp because I was tired of launching BAT files with a console window you shouldn’t close, guessing which Flowseal strategy fits your ISP, and babysitting `winws` by hand.

zapp wraps zapret and the [Flowseal strategy pack](https://github.com/Flowseal/zapret-discord-youtube) in a small Tauri app. Press Start on the Bypass card, approve UAC once, and `winws` / `winws2` runs hidden in the background. Pack **2.x** (zapret2) is supported when you install that Engine; older packs keep working until you choose to update.

- **Smart check** tries modes against YouTube and Discord and ranks what passes. It cares about real signals (CDN / API for YouTube, Discord web + light voice checks), not a flaky marketing apex alone. **Fast** (default) stops early when a mode scores strongly; **Thorough** digs deeper and ranks soft paths too. Export the run as Markdown, text, or a monochrome PDF.
- **Home** reports YouTube, Discord web and Discord voice separately, because one can work while another doesn’t.
- Modes that worked before are kept, so you can re-apply one in a click.
- While bypass is on, a **watchdog** (on by default, every few minutes; can be turned off in Settings) rechecks quietly and can re-run Smart check if you enable auto re-check.
- Before Start, zapp names competing tools such as GoodbyeDPI or other zapret GUIs.
- **Application**, **Engine** and **Strategies** update as separate channels. Auto-install covers the app; Engine (including a jump to Flowseal 2.x) stays a conscious click. English / Russian UI, light and dark themes, tray icon.

**In progress:** plugin hooks, and Telegram bypass — already under way, not shipping yet.  
**Planned:** a mobile Android client (separate engine under the same zapp UI ideas — not a port of winws/WinDivert).

zapp is not a VPN. Your IP stays visible and nothing is encrypted; the only thing that changes is how your packets look to DPI. Check that this is legal where you live.

## <img src="https://img.shields.io/badge/-Install-e8e8e8?style=flat-square&logo=windows&logoColor=0a0a0a" alt="Install" height="20" /> Install

1. Download `zapp_*_x64-setup.exe` from [Releases](https://github.com/krwg/zapp/releases/latest) and install it.
2. Open zapp (the first run shows a short wizard), press **Start**, approve the UAC prompt.
3. Wait while the engine pack downloads, then run **Smart check**.

Windows 10/11 x64. Admin rights are needed once, to start the helper.

I recommend the NSIS `setup.exe`: on a reinstall it can wipe the old app data. The `.msi` works too but has no cleanup page. SHA256 sums are in each release.

The installers are not Authenticode-signed yet ([why](docs/CODE_SIGNING_POLICY.md)), so SmartScreen may warn. Verify the hash or build from source. In-app updates are checked with minisign.

## <img src="https://img.shields.io/badge/-Machine-e8e8e8?style=flat-square&logo=windows&logoColor=0a0a0a" alt="Machine" height="20" /> What it does on your machine

`winws` / `winws2` uses [WinDivert](https://reqrypt.org/windivert.html), which loads a kernel driver, so it needs admin rights. zapp asks for UAC once and starts one elevated helper, `zapp-helper.exe`. The UI talks to it over a local named pipe (`\\.\pipe\zapp-helper`) with a token on every request. There is no network port. The pipe is open to your normal, unelevated user so the UI can connect. The token lives in `%LOCALAPPDATA%\zapp\helper.token` and is readable by your Windows user — any process under that account could talk to the helper; it never leaves the machine.

The engine pack is downloaded from GitHub on first run and when Engine or Strategies update. New installs (and elevated Engine installs) keep it in `%ProgramData%\zapp\engine\`, writable only by admins. Older packs and fallbacks use `%APPDATA%\app.zapp.desktop\engine\`. After an app upgrade, your existing pack keeps working; the next Engine install prefers ProgramData. Moving to Flowseal **2.0** is optional and manual.

There is no telemetry. Apart from GitHub release checks, traffic goes to YouTube, Discord and hosts you add — when you run Smart check, when Home opens with bypass on (silent site probes), and while the watchdog is active. Settings and logs live in `%APPDATA%\app.zapp.desktop\`, helper state in `%LOCALAPPDATA%\zapp\`.

Antivirus and SmartScreen sometimes flag WinDivert-based tools, because a packet-filter driver looks suspicious by nature. The source is open, so you can check the installer's SHA256 or build it yourself.

## <img src="https://img.shields.io/badge/-Rough%20edges-e8e8e8?style=flat-square&logo=statuspage&logoColor=0a0a0a" alt="Rough edges" height="20" /> Known rough edges

- Smart check and the path verdicts use TCP/HTTPS plus a light UDP check, not a real Discord or YouTube client. Voice can still fail while the web looks fine; Home shows that gap on purpose.
- The first launch needs GitHub to download the engine pack. Updates can import a zip, but there is no offline pack browser yet.
- Closing the window hides zapp in the tray and it keeps running. Quit from the tray before reinstalling (Quit also stops `winws` and the helper), or the setup can’t replace `zapp.exe`.
- Windows 10/11 x64 only. No macOS or Linux build yet; an Android client is planned separately.
- Plugins and Telegram bypass are being built; they are not in the current release.

## <img src="https://img.shields.io/badge/-Help-e8e8e8?style=flat-square&logo=github&logoColor=0a0a0a" alt="Help" height="20" /> If something doesn't work

If SmartScreen blocks the installer, choose *More info → Run anyway*, or verify the SHA256 first. If no mode passes Smart check, close other zapret, VPN or DPI tools and run it again. If a Flowseal `.bat` left `winws.exe` / `winws2.exe` running, stop it first (Quit from the tray, or let zapp’s conflict shield name it); Smart check will tell you.

### <img src="https://img.shields.io/badge/-YouTube-e8e8e8?style=flat-square&logo=youtube&logoColor=0a0a0a" alt="YouTube" height="20" /> YouTube still broken

- Set up [Secure DNS](https://github.com/Flowseal/zapret-discord-youtube#%EF%B8%8F%D0%B8%D1%81%D0%BF%D0%BE%D0%BB%D1%8C%D0%B7%D0%BE%D0%B2%D0%B0%D0%BD%D0%B8%D0%B5) (DoH/DoT). Without it the site may say “no internet” or fail to load even with bypass on.
- “This content isn’t available. Try again later” on the video — turn off your ad blocker for YouTube and retry.
- The page opens but video stalls or never starts — Russian YouTube edges are often unhealthy; see [this discussion](https://github.com/Flowseal/zapret-discord-youtube/discussions/251#discussioncomment-19621478) and [discussion #251](https://github.com/Flowseal/zapret-discord-youtube/discussions/251).
- You already blocked Russian YouTube servers on your side and it still fails — pick another mode in zapp (run **Smart check** again, or re-apply a recent working mode) and confirm Bypass is actually **Start**ed.

### <img src="https://img.shields.io/badge/-Discord-e8e8e8?style=flat-square&logo=discord&logoColor=0a0a0a" alt="Discord" height="20" /> Discord still broken

- Same [Secure DNS](https://github.com/Flowseal/zapret-discord-youtube#%EF%B8%8F%D0%B8%D1%81%D0%BF%D0%BE%D0%BB%D1%8C%D0%B7%D0%BE%D0%B2%D0%B0%D0%BD%D0%B8%D0%B5) tip as YouTube.
- Prefer a mode that already opens YouTube for you (Smart check ranking / recent working modes), then test Discord on that mode.
- Quit Discord fully, clear its local cache (`%APPDATA%\discord\Cache`, `Code Cache`, `GPUCache` — close Discord first), then reopen.
- Try Discord in the browser: https://discord.com/app. If the browser works, you can use that while hunting a better mode.
- If Discord fails in the browser too, run Smart check again (**Thorough** if Fast found nothing useful). One mode can pass YouTube and still fail Discord — that is normal; keep ranking.
- More detail: [discussion #252](https://github.com/Flowseal/zapret-discord-youtube/discussions/252).

### <img src="https://img.shields.io/badge/-WinDivert-e8e8e8?style=flat-square&logo=windows&logoColor=0a0a0a" alt="WinDivert" height="20" /> Anticheat complains about WinDivert

Bypass uses WinDivert. Some games’ anticheat flag that. Upstream notes on hiding / replacing the driver: [zapret-win-bundle / windivert-hide](https://github.com/bol-van/zapret-win-bundle/tree/master/windivert-hide). zapp does not ship a custom hide build; you are on your own if you swap binaries in the engine `bin` folder.

### <img src="https://img.shields.io/badge/-Uninstall-e8e8e8?style=flat-square&logo=windows&logoColor=0a0a0a" alt="Uninstall" height="20" /> WinDivert left behind after uninstall

Uninstall zapp (use the cleanup prompt when offered). If a Divert driver service is still listed:

1. In `cmd`: `driverquery | find "Divert"`
2. Then: `sc stop <name_from_step_1>` and `sc delete <name_from_step_1>`

Also remove `%APPDATA%\app.zapp.desktop`, `%LOCALAPPDATA%\zapp` and, if present, `%ProgramData%\zapp`.

### <img src="https://img.shields.io/badge/-Spotify-e8e8e8?style=flat-square&logo=spotify&logoColor=0a0a0a" alt="Spotify" height="20" /> Spotify

zapret / zapp cannot “fix” Spotify for accounts region-blocked by Spotify itself. Workarounds people post in Discussions are unrelated to this project; please don’t open zapp issues for that.

## <img src="https://img.shields.io/badge/-Build-e8e8e8?style=flat-square&logo=rust&logoColor=0a0a0a" alt="Build" height="20" /> Build from source

```bash
npm install
npm run tauri:dev     # desktop app
npm run tauri:build   # NSIS + MSI
```

You need the Rust toolchain and MSVC Build Tools. See [CONTRIBUTING.md](CONTRIBUTING.md).

## <img src="https://img.shields.io/badge/-Docs-e8e8e8?style=flat-square&logo=gitbook&logoColor=0a0a0a" alt="Docs" height="20" /> Docs

| | |
|--|--|
| [docs/](docs/README.md) | How it works, privacy, troubleshooting, architecture |
| [CHANGELOG.md](CHANGELOG.md) | Version history |
| [SECURITY.md](SECURITY.md) | Vulnerability reporting |
| [Releases](https://github.com/krwg/zapp/releases) | Installers + SHA256 |

## <img src="https://img.shields.io/badge/-Credits-e8e8e8?style=flat-square&logo=github&logoColor=0a0a0a" alt="Credits" height="20" /> Credits

The engine isn't mine. zapp is the UI and the glue around it.

| Project | Author |
|---------|--------|
| [zapret](https://github.com/bol-van/zapret) | [bol-van](https://github.com/bol-van) |
| [zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube) | [Flowseal](https://github.com/Flowseal) |

zapp doesn't ship WinDivert or `winws`; their licenses stay with the upstream projects.

MIT · [krwg](https://github.com/krwg)
