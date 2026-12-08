<div align="center">

<img width="112" height="112" alt="zapp" src="docs/screenshots/icon-128.png" />

# zapp

**Обход DPI на Windows — без консольного окна.**  
Одна кнопка вместо BAT-файлов. zapp подбирает стратегию zapret под вашего провайдера, держит её тихо в фоне и сообщает, когда YouTube или Discord перестают открываться.

На Rust и Tauri. Стратегии Flowseal, включая **zapret2 / winws2**.

[![Release](https://img.shields.io/github/v/release/krwg/zapp?style=flat-square&labelColor=0a0a0a&color=e8e8e8)](https://github.com/krwg/zapp/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/krwg/zapp/total?style=flat-square&labelColor=0a0a0a&color=c8c8c8)](https://github.com/krwg/zapp/releases)
[![License](https://img.shields.io/badge/license-MIT-6e6e6e?style=flat-square&labelColor=0a0a0a)](LICENSE)
![Windows 10/11](https://img.shields.io/badge/Windows-10%2F11%20x64-5a5a5a?style=flat-square&labelColor=0a0a0a)
![zapret2](https://img.shields.io/badge/engine-zapret2%20%2F%20winws2-3d3d3d?style=flat-square&labelColor=0a0a0a)
![Tauri](https://img.shields.io/badge/ui-Tauri%202-2a2a2a?style=flat-square&labelColor=0a0a0a)

[English](README.md) · [Сайт](https://krwg.github.io/zapp/) · [Релизы](https://github.com/krwg/zapp/releases)

<img
  src="https://github.com/user-attachments/assets/663f3cac-15ca-43ca-9668-9c4c5928ed58"
  alt="zapp, главное окно"
  width="900"
/>

</div>

## Зачем zapp

Надоело запускать BAT с консолью, которую нельзя закрыть, угадывать стратегию Flowseal под провайдера и нянчить `winws` руками.

Нажали **Start**, один раз подтвердили UAC — `winws` / `winws2` работает скрыто в фоне. На этом ежедневный ритуал заканчивается.

## Что есть в продукте

- **Умная проверка.** Прогоняет режимы по YouTube и Discord и ранжирует то, что проходит. Смотрит живые сигналы (CDN и API YouTube, Discord web плюс лёгкие проверки голоса), а не один «маркетинговый» домен. **Быстрый** (по умолчанию) останавливается раньше при хорошем score. **Тщательный** копает глубже и учитывает soft-пути. Результат — Markdown, текст или ч/б PDF.
- **Честный статус.** На Главной отдельно YouTube, Discord web и Discord voice: один может работать, другой — нет.
- **Быстрый возврат.** Удачные режимы запоминаются — включить снова одним кликом.
- **Watchdog.** Пока обход включён, zapp тихо перепроверяет связь раз в несколько минут (по умолчанию; можно выключить в Настройках) и при желании сам запускает умную проверку заново.
- **Щит конфликтов.** Перед Start называет конкурирующие инструменты вроде GoodbyeDPI или других GUI для zapret.
- **Отдельные каналы обновлений.** Application, Engine и Strategies обновляются независимо. Приложение может ставиться само; Engine (включая переход на Flowseal 2.x) — всегда осознанный клик.
- **Нативное ощущение.** Русский и английский UI, светлая и тёмная темы, иконка в трее.

**В работе:** хуки плагинов и обход Telegram — уже делаются, в текущем релизе ещё нет.  
**В планах:** мобильный Android-клиент с отдельным движком под те же идеи UI zapp. Это не порт winws/WinDivert.

> zapp не VPN. IP остаётся виден, ничего не шифруется — меняется только вид пакетов для DPI. Проверьте, что это законно там, где вы живёте.

---

## Установка

1. Скачайте `zapp_*_x64-setup.exe` с [Releases](https://github.com/krwg/zapp/releases/latest) и установите.
2. Откройте zapp (при первом запуске — короткий мастер), нажмите **Start**, подтвердите UAC.
3. Дождитесь загрузки пакета движка и запустите **Умную проверку**.

Нужны Windows 10/11 x64. Права администратора — один раз, чтобы запустить helper.

Лучше NSIS `setup.exe`: при переустановке умеет стереть старые данные приложения. `.msi` тоже работает, но без страницы очистки. SHA256 публикуются с каждым релизом.

Установщики пока без Authenticode ([почему](docs/CODE_SIGNING_POLICY.md)), поэтому SmartScreen может предупредить. Сверьте хеш или соберите из исходников. Обновления внутри приложения проверяются minisign.

## Как это устроено на машине

**Модель прав.** `winws` / `winws2` использует [WinDivert](https://reqrypt.org/windivert.html) и грузит драйвер ядра — нужны права администратора. zapp один раз просит UAC и поднимает elevated helper `zapp-helper.exe`. UI говорит с ним по локальному named pipe (`\\.\pipe\zapp-helper`) с токеном на каждый запрос. Сетевого порта нет.

Pipe доступен обычному (не elevated) пользователю, чтобы UI мог подключиться. Токен лежит в `%LOCALAPPDATA%\zapp\helper.token` и читается вашей учёткой Windows. Любой процесс от этой учётки теоретически может говорить с helper. С машины токен не уходит.

**Пакет движка.** Скачивается с GitHub при первом запуске и при обновлении Engine или Strategies.

| Где | Зачем |
|---|---|
| `%ProgramData%\zapp\engine\` | Новые установки и elevated-установка Engine. Писать могут только админы. |
| `%APPDATA%\app.zapp.desktop\engine\` | Старые пакеты и запасной путь. |

После обновления приложения текущий пакет продолжает работать; следующая установка Engine предпочитает ProgramData. Переход на Flowseal **2.0** — по желанию и вручную.

**Сеть и данные.** Телеметрии нет. Кроме проверок релизов на GitHub, трафик идёт к YouTube, Discord и хостам, которые вы добавили: при умной проверке, при открытии Главной с включённым обходом (тихие пробы) и пока активен watchdog.

Настройки и логи — `%APPDATA%\app.zapp.desktop\`, состояние helper — `%LOCALAPPDATA%\zapp\`.

**Антивирус.** Антивирус и SmartScreen иногда ругаются на инструменты с WinDivert: драйвер-фильтр пакетов по природе выглядит подозрительно. Исходники открыты — сверьте SHA256 установщика или соберите сами.

## Известные ограничения

- Умная проверка и вердикты путей — TCP/HTTPS плюс лёгкая UDP-проверка, не живой клиент Discord или YouTube. Голос может падать при зелёном web; на Главной этот разрыв показан специально.
- Первый запуск тянет пакет движка с GitHub. На Обновлениях можно импортировать zip, но офлайн-браузера пакетов пока нет.
- Закрытие окна прячет zapp в трей, процесс жив. Перед переустановкой выйдите из трея (Quit также останавливает `winws` и helper), иначе setup не заменит `zapp.exe`.
- Только Windows 10/11 x64. Сборок под macOS и Linux нет; Android-клиент планируется отдельно.
- Плагины и обход Telegram в текущем релизе ещё нет.

## Если что-то не работает

Если SmartScreen блокирует установщик — *Подробнее → Выполнить в любом случае*, или сначала сверьте SHA256.

Если ни один режим не проходит умную проверку — закройте другие zapret, VPN и DPI-инструменты и запустите снова. Если от Flowseal `.bat` остался живой `winws.exe` / `winws2.exe`, остановите его сначала (Quit из трея или щит конфликтов в zapp). Умная проверка об этом скажет.

### YouTube всё ещё не работает

<img src="brand/icons/youtube.svg" alt="YouTube" width="20" height="20" />

- Настройте [Secure DNS](https://github.com/Flowseal/zapret-discord-youtube#%EF%B8%8F%D0%B8%D1%81%D0%BF%D0%BE%D0%BB%D1%8C%D0%B7%D0%BE%D0%B2%D0%B0%D0%BD%D0%B8%D0%B5) (DoH/DoT). Без этого сайт может писать «нет интернета» или не открываться даже с обходом.
- На видео «Этот контент недоступен. Повторите попытку позже» — отключите блокировщик рекламы для YouTube и попробуйте снова.
- Страница открывается, а видео тормозит или не стартует — российские edge YouTube часто болеют; см. [этот комментарий](https://github.com/Flowseal/zapret-discord-youtube/discussions/251#discussioncomment-19621478) и [discussion #251](https://github.com/Flowseal/zapret-discord-youtube/discussions/251).
- Российские серверы YouTube вы уже отрезали у себя, а всё равно не помогает — смените режим (**Умная проверка** или недавний рабочий) и убедитесь, что Обход реально **Start**.

### Discord всё ещё не работает

<img src="brand/icons/discord.svg" alt="Discord" width="20" height="20" />

- Тот же совет про [Secure DNS](https://github.com/Flowseal/zapret-discord-youtube#%EF%B8%8F%D0%B8%D1%81%D0%BF%D0%BE%D0%BB%D1%8C%D0%B7%D0%BE%D0%B2%D0%B0%D0%BD%D0%B8%D0%B5), что и для YouTube.
- Сначала режим, на котором у вас уже открывается YouTube (рейтинг умной проверки / недавние рабочие), затем проверьте Discord на нём.
- Полностью закройте Discord, очистите кэш (`%APPDATA%\discord\Cache`, `Code Cache`, `GPUCache`; Discord должен быть закрыт), откройте снова.
- Проверьте Discord в браузере: <https://discord.com/app>. Если там работает — пользуйтесь им, пока ищете лучший режим.
- Если и в браузере нет — снова умная проверка (**Тщательный**, если Быстрый ничего полезного не дал). Нормально, когда на одном режиме YouTube есть, а Discord нет — продолжайте ранжирование.
- Подробнее: [discussion #252](https://github.com/Flowseal/zapret-discord-youtube/discussions/252).

### Античит ругается на WinDivert

Обход использует WinDivert; часть игровых античитов это замечает. Заметки upstream про скрытие / замену драйвера: [zapret-win-bundle / windivert-hide](https://github.com/bol-van/zapret-win-bundle/tree/master/windivert-hide). zapp не поставляет отдельную hide-сборку; если меняете бинарники в `bin` пакета движка — на свой страх и риск.

### WinDivert остался после удаления

Удалите zapp (согласитесь на очистку, если предложат). Если служба Divert всё ещё в списке:

1. В `cmd`: `driverquery | find "Divert"`
2. Затем: `sc stop <имя_из_шага_1>` и `sc delete <имя_из_шага_1>`

Также удалите `%APPDATA%\app.zapp.desktop`, `%LOCALAPPDATA%\zapp` и, если есть, `%ProgramData%\zapp`.

### Spotify

<img src="brand/icons/spotify.svg" alt="Spotify" width="20" height="20" />

zapret / zapp не «чинят» Spotify для аккаунтов, которые Spotify сам режет по региону. Обходные пути из Discussions к этому проекту не относятся — issues по Spotify в zapp лучше не открывать.

## Сборка из исходников

```bash
npm install
npm run tauri:dev     # десктопное приложение
npm run tauri:build   # NSIS + MSI
```

Нужны Rust и MSVC Build Tools. См. [CONTRIBUTING.md](CONTRIBUTING.md).

## Документация

| | |
|--|--|
| [docs/](docs/README.md) | Как работает, приватность, troubleshooting, архитектура |
| [CHANGELOG.md](CHANGELOG.md) | История версий |
| [SECURITY.md](SECURITY.md) | Сообщения об уязвимостях |
| [Releases](https://github.com/krwg/zapp/releases) | Установщики + SHA256 |

## Авторы движка

Движок не мой. zapp — интерфейс и обвязка вокруг него.

| Проект | Автор |
|--------|-------|
| [zapret](https://github.com/bol-van/zapret) | [bol-van](https://github.com/bol-van) |
| [zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube) | [Flowseal](https://github.com/Flowseal) |

zapp не содержит WinDivert и `winws`; их лицензии остаются за upstream-проектами.

MIT · [krwg](https://github.com/krwg)
