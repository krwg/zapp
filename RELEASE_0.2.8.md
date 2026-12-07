## zapp 0.2.8

Smart check is faster and less noisy, reports export to Markdown / text / PDF, and the app is ready for Flowseal **zapret2 / winws2** (engine 2.x) without breaking older packs. Application auto-update stays on the app channel; the engine pack is not force-upgraded behind your back.

### Upgrading

1. Install `zapp_0.2.8_x64-setup.exe` (NSIS), or let **Application** auto-update download it and confirm UAC.
2. Quit from the tray if the installer can’t replace `zapp.exe`.
3. Your current engine pack keeps working. Updating **Engine** to Flowseal 2.x is **manual** (Updates → Engine) when you are ready — Application auto-install no longer pulls Engine by itself.
4. After switching to engine 2.0.0, re-run Smart check: 2.x modes such as **ALT4 / ALT14** and **FAKE TLS AUTO ALT\*** are included in discovery and ranking.

### Added

- **Smart check export.** After a run, save results as **Markdown**, **plain text**, or a **monochrome PDF** report (zapp header, brand mark, ranking, host probes, link to the repo). Useful for bug reports and release attachments.
- **Sample PDF fixture** for docs/releases: `docs/screenshots/sample-smart-check-report.pdf` (synthetic PASS/FAIL rows, not a live capture).
- **zapret2 / winws2 path.** Pack layout, strategy parsing (`%LUA%`, Youtube WS-style args), and start via helper work with Flowseal 2.x when that pack is installed.
- **Richer probe set for ranking** (CDN / API signals for YouTube, Discord web + soft voice/media), without letting soft noise veto a working strategy.
- **What’s New** shows the real GitHub release body; external links open via ShellExecute (no WebView `target=_blank` crash).

### Faster / optimized

- **Shorter settle** after winws2 spawn before probes (fast / thorough budgets tuned for 2.x hooks).
- **Fewer probe targets** in day-to-day use: Fast mode probes **critical hosts only**; soft CDN/voice polish runs in Thorough.
- **Tighter per-strategy timeouts** and removal of slow QUIC soft probes that almost never answered and only added red noise.
- **Early exit:** Fast stops once a strong working mode is found; Thorough stops after enough high-scoring passes instead of grinding every EXP/ALT.
- **Parallel critical probes** without aborting siblings on a single flaky host (old abort cascade falsely marked all modes dead).
- **DNS cache** still reused across strategies until the network changes.

### Fixed

- **False “0 working” Smart check** while YouTube/Discord worked in the browser: apex `youtube.com` DPI blocks no longer fail the whole strategy when CDN/API signals (`i.ytimg.com`, `youtubei.googleapis.com`) succeed.
- **Soft / CDN / QUIC fails** no longer pull a healthy critical path below the pass bar; soft score is ranking, not a veto.
- **`discord.media` TCP** demoted from critical so an open media port cannot fake “Discord works” alone, and cannot tank pass/fail either.
- **UI scare:** soft host fails are muted; only critical fails stay red. Misleading “Discord voice may still fail” when STUN was OK is gone.
- **HTTPS probe stack** uses Windows **native TLS (schannel)** instead of rustls so DPI/winws paths match system clients more closely; shorter ASCII failure notes for reports.
- **Application auto-update vs Engine:** auto-install applies **Application** only; Engine stays on the pack you chose until you update it manually — avoids surprise 2.x installs and rollback fights with elevated helpers.
- **Release notes / Markdown links** no longer take down the WebView; opens in the system browser.
- **PDF export:** WinAnsi-safe text (no mojibake on parentheses/punctuation), real **shield-64** brand PNG on a black header (no white corner frames from transparent pixels), footer link to https://github.com/krwg/zapp.

### Changed

- YouTube pass/fail is driven by **CDN/API critical signals**, not the marketing apex. Apex remains as an optional soft row when Thorough probes run.
- Strategy **priors** prefer Flowseal 2.x-friendly modes (FAKE TLS AUTO ALT4 / ALT14 family) when scores tie.
- Diagnostics scoring: best critical/signal host wins the service; soft blend cannot drop a strong path below ~70% of that best.

### Known limitations

- Smart check is still TCP/HTTPS (+ light UDP STUN), not a full YouTube or Discord client. A green check does not guarantee every edge CDN or voice region.
- Bare `googlevideo.com` is not used as a hard gate (real video hosts are regional `*.googlevideo.com`).
- First engine download still needs GitHub; zip import remains available offline.
- Installers are not Authenticode-signed; verify SHA256 below. SmartScreen may warn.

### Downloads

| File | Notes |
|------|-------|
| `zapp_0.2.8_x64-setup.exe` | Recommended. NSIS installer with the cleanup page. |
| `zapp_0.2.8_x64_en-US.msi` | Optional. No cleanup page. |

SHA256:

```
(pending build)  zapp_0.2.8_x64-setup.exe
(pending build)  zapp_0.2.8_x64_en-US.msi
```

Check in PowerShell:

```powershell
Get-FileHash .\zapp_0.2.8_x64-setup.exe -Algorithm SHA256
Get-FileHash .\zapp_0.2.8_x64_en-US.msi -Algorithm SHA256
```

**Sample Smart check PDF (fixture):** `docs/screenshots/sample-smart-check-report.pdf`

**Full changelog:** https://github.com/krwg/zapp/compare/0.2.7...0.2.8
