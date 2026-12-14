<p align="center"><img src="dictt.svg" width="120" alt="dictt"></p>

<h1 align="center">dictt</h1>

<p align="center">Локальная голосовая диктовка для macOS и Windows.<br>Зажали клавишу, сказали, отпустили — текст уже в нужном поле.</p>

<p align="center"><a href="https://github.com/hurbatushka/dictt/releases/latest"><b>Скачать последнюю версию</b></a></p>

## Что умеет

- **Работает без интернета.** Речь распознаёт [tinyasr](https://github.com/dkaraush/tinyasr) прямо на компьютере: русский, украинский, английский. Звук никуда не уходит.
- **Пишет на лету.** Текст появляется, пока вы говорите, а знаки препинания и окончания поправляются сами.
- **Любая клавиша.** По умолчанию правый ⌥ Option (на Windows правый Alt): держите и говорите или нажмите дважды и говорите свободно. Esc отменяет.
- **Индикатор, который не мешает.** Снизу, сверху, из чёлки, островком, у курсора или в углу. Точки, полосы или капля, шесть цветов, Liquid Glass на macOS 26. Отдельное место для полноэкранных приложений.
- **Выбор и проверка микрофона.** Выберите устройство или системный микрофон по умолчанию. Проверьте уровень звука и прослушайте тестовую запись прямо в настройках.
- **Запись встреч.** Созвон в Zoom, Meet, Telegram или вживую превращается в файл Markdown: кто что сказал и когда («Я» с микрофона, «Собеседники» со звука компьютера), а сверху по желанию ИИ-разбор: итог, решения и задачи. Папку можно указать любую, например хранилище Obsidian. Голоса собеседников на Mac пишутся с macOS 14.2.
- **Словарь.** «ёдекс» → «Yodesk»: свои слова пишутся как надо.
- **ИИ-обработка по желанию.** Почистить или переписать текст через OpenRouter, OpenAI, Anthropic, Groq, Gemini или локально через Ollama и LM Studio. Выключена по умолчанию, ключи хранятся в связке ключей системы.
- **Живёт в строке меню.** Без значка в Dock, запускается вместе с системой, обновляется сам по кнопке.

## Установка

Скачайте установщик со [страницы релизов](https://github.com/hurbatushka/dictt/releases/latest):

| Система | Файл |
|---|---|
| Mac с Apple M1–M4 | `dictt_*_aarch64.dmg` |
| Mac с Intel | `dictt_*_x64.dmg` |
| Windows 10/11 | `dictt_*_x64-setup.exe` |
| Windows без интернета или без WebView2 | `dictt_*_x64-offline-setup.exe` (~320 МБ) |

dictt пока не подписан у Apple и Microsoft, поэтому при первом запуске система предупредит.

- **Mac:** перетащите dictt в «Программы» и откройте (приложение подписано и проверено Apple). Затем разрешите «Универсальный доступ», «Мониторинг ввода» (нужны, чтобы ловить клавишу и печатать текст) и микрофон.
- **Windows:** в окне SmartScreen нажмите «Подробнее → Выполнить в любом случае».

## Сборка из исходников

Нужны [Rust](https://rustup.rs), [Bun](https://bun.sh) и для macOS — Xcode Command Line Tools.

```bash
git clone https://github.com/hurbatushka/dictt.git
cd dictt
bun install
bun run models        # скачает модели tinyasr и проверит контрольные суммы
bun run tauri dev     # запуск для разработки
bun run tauri build   # установщик в src-tauri/target/release/bundle
```

Устройство приложения описано в [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Выпуск версии

Одна команда:

```bash
bun run ship          # 1.0.0 → 1.0.1; также ship minor, ship major, ship 1.2.0, ship --dry
```

Скрипт `scripts/ship.sh` прогоняет проверки, поднимает версию в `package.json`, `src-tauri/Cargo.toml` и `src-tauri/tauri.conf.json`, отправляет коммит, ставит тег. Проверка на Mac и Windows и сборка идут одновременно; релиз собирается скрытым черновиком и публикуется, только когда прошли и тесты, и все сборки. Затем скрипт проверяет, что `latest.json` видят Mac и Windows. Нужен вход в `gh`.

GitHub Actions соберёт установщики для Mac и Windows, опубликует релиз и `latest.json` для автообновлений. Нужны секреты репозитория `TAURI_SIGNING_PRIVATE_KEY` и `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## Лицензия

[GPL-3.0-or-later](LICENSE). dictt использует tinyasr, который распространяется под GPL-3.0-or-later, поэтому и dictt открыт под той же лицензией.

Спасибо [tinyasr](https://github.com/dkaraush/tinyasr) за модель распознавания и [Silero VAD](https://github.com/snakers4/silero-vad) за детектор речи.
