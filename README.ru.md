<div align="center">

<img width="112" height="112" alt="zapp" src="docs/screenshots/icon-128.png" />

# zapp

**Тихий Windows-обход для YouTube и Discord.**  
Soft-minimal клиент для zapret / Flowseal — в том числе **zapret2 / winws2**. Одна умная проверка подбирает режим — дальше zapp сидит в трее и не мешает.

[![Release](https://img.shields.io/github/v/release/krwg/zapp?style=flat-square&labelColor=0a0a0a&color=e8e8e8)](https://github.com/krwg/zapp/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/krwg/zapp/total?style=flat-square&labelColor=0a0a0a&color=c8c8c8)](https://github.com/krwg/zapp/releases)
[![License](https://img.shields.io/badge/license-MIT-6e6e6e?style=flat-square&labelColor=0a0a0a)](LICENSE)
![Windows 10/11](https://img.shields.io/badge/Windows-10%2F11%20x64-5a5a5a?style=flat-square&labelColor=0a0a0a)
![zapret2](https://img.shields.io/badge/engine-zapret2%20%2F%20winws2-3d3d3d?style=flat-square&labelColor=0a0a0a)
![Tauri](https://img.shields.io/badge/ui-Tauri%202-2a2a2a?style=flat-square&labelColor=0a0a0a)

[English](README.md) · [Русский](README.ru.md) · [Сайт](https://krwg.github.io/zapp/) · [Релизы](https://github.com/krwg/zapp/releases)

<img
  src="https://github.com/user-attachments/assets/663f3cac-15ca-43ca-9668-9c4c5928ed58"
  alt="zapp, главная"
  width="1378"
  height="913"
/>

</div>

Я сделал zapp, потому что запускать BAT-файлы с консолью надоело: окно, которое нельзя закрыть, угадайка стратегии Flowseal под провайдера и ручной присмотр за `winws`.

zapp оборачивает zapret и [пакет стратегий Flowseal](https://github.com/Flowseal/zapret-discord-youtube) в небольшое приложение на Tauri. На карточке Обход нажимаете Start, один раз подтверждаете UAC, и `winws` / `winws2` работает скрыто в фоне. Пакет **2.x** (zapret2) поддерживается, когда вы ставите такой Engine; старые пакеты продолжают работать, пока сами не обновите.

- **Умная проверка** прогоняет режимы по YouTube и Discord и ранжирует то, что проходит. Смотрит на живые сигналы (CDN / API для YouTube, Discord web + лёгкие проверки голоса), а не только на «верхний» домен, который DPI часто режет. **Быстрый** (по умолчанию) останавливается раньше при сильном score; **Тщательный** копает глубже и учитывает soft-пути. Результат можно сохранить в Markdown, текст или ч/б PDF.
- На **Главной** отдельно видно YouTube, Discord web и Discord voice — один путь может работать, другой нет.
- Режимы, которые уже сработали, сохраняются — можно включить снова одним кликом.
- Пока обход включён, **watchdog** (по умолчанию раз в несколько минут; отключается в Настройках) тихо перепроверяет связь и может снова запустить умную проверку, если включить авто-повтор.
- Перед Start zapp называет конкурирующие инструменты вроде GoodbyeDPI или других GUI для zapret.
- **Application**, **Engine** и **Strategies** обновляются отдельными каналами. Автоустановка касается приложения; Engine (включая переход на Flowseal 2.x) — осознанный клик. Интерфейс на русском и английском, светлая и тёмная темы, иконка в трее.

**В работе:** плагины и обход Telegram — уже делаются, в текущем релизе ещё нет.  
**В планах:** мобильный Android-клиент (отдельный движок под те же идеи UI zapp — не порт winws/WinDivert).

zapp не VPN. IP остаётся виден, ничего не шифруется — меняется только вид пакетов для DPI. Проверьте, что это законно там, где вы живёте.

## <img src="https://img.shields.io/badge/-Install-e8e8e8?style=flat-square&logo=windows&logoColor=0a0a0a" alt="Install" height="20" /> Установка

1. Скачайте `zapp_*_x64-setup.exe` со страницы [релизов](https://github.com/krwg/zapp/releases/latest) и установите.
2. Откройте zapp (при первом запуске — короткий мастер), нажмите **Start**, подтвердите UAC.
3. Дождитесь загрузки пакета движка и запустите **Умную проверку**.

Windows 10/11 x64. Права администратора нужны один раз, чтобы запустить helper.

Советую NSIS `setup.exe`: при переустановке он умеет стереть старые данные приложения. `.msi` тоже работает, но без страницы очистки. SHA256 указаны в каждом релизе.

Установщики пока без Authenticode ([почему](docs/CODE_SIGNING_POLICY.md)), поэтому SmartScreen может предупредить. Сверьте хеш или соберите из исходников. Обновления в приложении проверяются minisign.

## <img src="https://img.shields.io/badge/-Machine-e8e8e8?style=flat-square&logo=windows&logoColor=0a0a0a" alt="Machine" height="20" /> Что происходит на вашей машине

`winws` / `winws2` использует [WinDivert](https://reqrypt.org/windivert.html) и загружает драйвер ядра, поэтому нужны права администратора. zapp один раз запрашивает UAC и запускает elevated helper `zapp-helper.exe`. UI общается с ним через локальный named pipe (`\\.\pipe\zapp-helper`) с токеном на каждый запрос. Сетевого порта нет. Pipe доступен обычному (не elevated) пользователю, чтобы UI мог подключиться. Токен лежит в `%LOCALAPPDATA%\zapp\helper.token` и читается вашим пользователем Windows — любой процесс от этой учётки теоретически может говорить с helper; с машины токен не уходит.

Пакет движка скачивается с GitHub при первом запуске и при обновлении Engine или Strategies. Новые установки (и elevated-установка Engine) кладут его в `%ProgramData%\zapp\engine\` — писать туда могут только админы. Старые пакеты и запасной путь — `%APPDATA%\app.zapp.desktop\engine\`. После обновления приложения текущий пакет продолжает работать; следующая установка Engine предпочитает ProgramData. Переход на Flowseal **2.0** — по желанию и вручную.

Телеметрии нет. Кроме проверок релизов на GitHub, трафик идёт к YouTube, Discord и хостам, которые вы добавили — при умной проверке, при открытии Главной с включённым обходом (тихие пробы сайтов) и пока активен watchdog. Настройки и логи — в `%APPDATA%\app.zapp.desktop\`, состояние helper — в `%LOCALAPPDATA%\zapp\`.

Антивирус и SmartScreen иногда ругаются на инструменты с WinDivert: драйвер-перехватчик пакетов по природе выглядит подозрительно. Исходники открыты — можно сверить SHA256 установщика или собрать самому.

## <img src="https://img.shields.io/badge/-Rough%20edges-e8e8e8?style=flat-square&logo=statuspage&logoColor=0a0a0a" alt="Rough edges" height="20" /> Известные шероховатости

- Умная проверка и вердикты путей — это TCP/HTTPS плюс лёгкая UDP-проверка, не живой клиент Discord или YouTube. Голос всё ещё может падать при зелёном web; на Главной этот разрыв показан специально.
- Первый запуск тянет пакет движка с GitHub. На Обновлениях можно импортировать zip, но офлайн-браузера пакетов пока нет.
- Закрытие окна прячет zapp в трей, процесс жив. Перед переустановкой выйдите из трея (Quit также останавливает `winws` и helper), иначе setup не заменит `zapp.exe`.
- Только Windows 10/11 x64. Сборок под macOS и Linux пока нет; Android-клиент планируется отдельно.
- Плагины и обход Telegram в разработке; в текущем релизе их ещё нет.

## <img src="https://img.shields.io/badge/-Help-e8e8e8?style=flat-square&logo=github&logoColor=0a0a0a" alt="Help" height="20" /> Если что-то не работает

Если SmartScreen блокирует установщик, нажмите *Подробнее → Выполнить в любом случае* или сначала сверьте SHA256. Если ни один режим не проходит умную проверку, закройте другие zapret, VPN и DPI-инструменты и запустите снова. Если от Flowseal `.bat` остался живой `winws.exe` / `winws2.exe` — остановите его сначала (Quit из трея или щит конфликтов в zapp); умная проверка об этом скажет.

### <img src="https://img.shields.io/badge/-YouTube-e8e8e8?style=flat-square&logo=youtube&logoColor=0a0a0a" alt="YouTube" height="20" /> YouTube всё ещё не работает

- Настройте [Secure DNS](https://github.com/Flowseal/zapret-discord-youtube#%EF%B8%8F%D0%B8%D1%81%D0%BF%D0%BE%D0%BB%D1%8C%D0%B7%D0%BE%D0%B2%D0%B0%D0%BD%D0%B8%D0%B5) (DoH/DoT). Без этого сайт может писать «нет интернета» или не открываться даже с включённым обходом.
- На видео «Этот контент недоступен. Повторите попытку позже» — отключите блокировщик рекламы для YouTube и попробуйте снова.
- Страница открывается, но видео тормозит или не грузится — российские edge YouTube часто болеют; см. [этот комментарий](https://github.com/Flowseal/zapret-discord-youtube/discussions/251#discussioncomment-19621478) и [discussion #251](https://github.com/Flowseal/zapret-discord-youtube/discussions/251).
- Российские серверы YouTube вы уже отрезали у себя, а всё равно не помогает — смените режим в zapp (снова **Умная проверка** или недавний рабочий режим) и убедитесь, что Обход реально **Start**.

### <img src="https://img.shields.io/badge/-Discord-e8e8e8?style=flat-square&logo=discord&logoColor=0a0a0a" alt="Discord" height="20" /> Discord всё ещё не работает

- Тот же совет про [Secure DNS](https://github.com/Flowseal/zapret-discord-youtube#%EF%B8%8F%D0%B8%D1%81%D0%BF%D0%BE%D0%BB%D1%8C%D0%B7%D0%BE%D0%B2%D0%B0%D0%BD%D0%B8%D0%B5), что и для YouTube.
- Сначала возьмите режим, на котором у вас уже открывается YouTube (рейтинг умной проверки / недавние рабочие режимы), и проверьте Discord на нём.
- Полностью закройте Discord, очистите кэш (`%APPDATA%\discord\Cache`, `Code Cache`, `GPUCache` — Discord должен быть закрыт), затем откройте снова.
- Проверьте Discord в браузере: https://discord.com/app. Если в браузере работает — можно пользоваться им, пока ищете лучший режим.
- Если и в браузере нет — снова умная проверка (**Тщательный**, если Быстрый ничего полезного не дал). Нормально, когда на одном режиме YouTube есть, а Discord нет — продолжайте ранжирование.
- Подробнее: [discussion #252](https://github.com/Flowseal/zapret-discord-youtube/discussions/252).

### <img src="https://img.shields.io/badge/-WinDivert-e8e8e8?style=flat-square&logo=windows&logoColor=0a0a0a" alt="WinDivert" height="20" /> Античит ругается на WinDivert

Обход использует WinDivert. Часть игровых античитов это замечает. Заметки upstream про скрытие / замену драйвера: [zapret-win-bundle / windivert-hide](https://github.com/bol-van/zapret-win-bundle/tree/master/windivert-hide). zapp не поставляет отдельную hide-сборку; если меняете бинарники в `bin` пакета движка — на свой страх и риск.

### <img src="https://img.shields.io/badge/-Uninstall-e8e8e8?style=flat-square&logo=windows&logoColor=0a0a0a" alt="Uninstall" height="20" /> WinDivert остался после удаления

Удалите zapp (согласитесь на очистку, если предложат). Если служба Divert всё ещё в списке:

1. В `cmd`: `driverquery | find "Divert"`
2. Затем: `sc stop <имя_из_шага_1>` и `sc delete <имя_из_шага_1>`

Также удалите `%APPDATA%\app.zapp.desktop`, `%LOCALAPPDATA%\zapp` и, если есть, `%ProgramData%\zapp`.

### <img src="https://img.shields.io/badge/-Spotify-e8e8e8?style=flat-square&logo=spotify&logoColor=0a0a0a" alt="Spotify" height="20" /> Spotify

zapret / zapp не «чинят» Spotify для аккаунтов, которые Spotify сам режет по региону. Обходные пути из Discussions к этому проекту не относятся — issues по Spotify в zapp лучше не открывать.

## <img src="https://img.shields.io/badge/-Build-e8e8e8?style=flat-square&logo=rust&logoColor=0a0a0a" alt="Build" height="20" /> Сборка из исходников

```bash
npm install
npm run tauri:dev     # десктопное приложение
npm run tauri:build   # NSIS + MSI
```

Нужны Rust и MSVC Build Tools. См. [CONTRIBUTING.md](CONTRIBUTING.md).

## <img src="https://img.shields.io/badge/-Docs-e8e8e8?style=flat-square&logo=gitbook&logoColor=0a0a0a" alt="Docs" height="20" /> Документация

| | |
|--|--|
| [docs/](docs/README.md) | Как работает, приватность, troubleshooting, архитектура |
| [CHANGELOG.md](CHANGELOG.md) | История версий |
| [SECURITY.md](SECURITY.md) | Сообщения об уязвимостях |
| [Releases](https://github.com/krwg/zapp/releases) | Установщики + SHA256 |

## <img src="https://img.shields.io/badge/-Credits-e8e8e8?style=flat-square&logo=github&logoColor=0a0a0a" alt="Credits" height="20" /> Авторы движка

Движок не мой. zapp — интерфейс и обвязка вокруг него.

| Проект | Автор |
|--------|-------|
| [zapret](https://github.com/bol-van/zapret) | [bol-van](https://github.com/bol-van) |
| [zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube) | [Flowseal](https://github.com/Flowseal) |

zapp не содержит WinDivert и `winws`; их лицензии остаются за upstream-проектами.

MIT · [krwg](https://github.com/krwg)
