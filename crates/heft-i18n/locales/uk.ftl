### Heft — English, the source language. Every other file has the same keys.
### Format: Fluent (https://projectfluent.org). How to translate: docs/TRANSLATING.md.
### { $name } is a placeholder: keep it as is, move it where your language needs it.
### Plurals: { $n -> [one] … *[other] … } with your language's CLDR forms; tools/check-locales says which.

## Numbers, sizes, dates

# Size units (binary: 1 KB = 1024 B). Short, as in file managers.
unit-b = Б
unit-kb = КБ
unit-mb = МБ
unit-gb = ГБ
unit-tb = ТБ
# Toolbar button: pick the unit for each value by itself.
unit-auto = Авто
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }{" "}%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }.{ $m }.{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}с
# How long ago something happened.
ago-now = щойно
ago-min = { $n } хв тому
ago-hours = { $n } год тому
ago-days = { $n ->
    [one] { $n } день тому
    [few] { $n } дні тому
   *[many] { $n } днів тому
}

## Common words

# Button in confirmation dialogs.
cancel = Скасувати
# Tooltip of an × button that closes a panel.
close = Закрити
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Показати в Провіднику
reveal-finder = Показати в Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Диски
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Вибрати папку…
toolbar-scan-parent = Сканувати батьківську папку
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Зупинити
toolbar-rescan = Сканувати знову
toolbar-show-files = Показувати файли в дереві
toolbar-treemap = Карта
toolbar-findings-only = Показувати лише знахідки помічника
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Адміністратор
toolbar-admin-waiting = Очікування підтвердження…
toolbar-admin-tip = Читати захищені папки без перезапуску
search-placeholder = Пошук за назвою

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Розмір
# Space the files really take on the disk (clusters), not their length.
mode-allocated = На диску
mode-files = Файли

# Tabs above the table.
tab-tree = Дерево
tab-top-files = Найбільші файли
tab-extensions = Розширення

## Table columns (narrow: about 12 characters)

col-name = Назва
col-size = Розмір
col-allocated = На диску
col-files = Файли
col-folders = Папки
# Share of the parent folder, drawn as a bar.
col-percent = % від папки
col-percent-tip-size = Частка в папці, де лежить, за розміром
col-percent-tip-allocated = Частка в папці, де лежить, за місцем на диску
col-percent-tip-files = Частка в папці, де лежить, за кількістю файлів
col-modified = Змінено
col-path = Шлях
col-extension = Розширення

table-scanning = Сканування…
table-unreadable = Не вдалося прочитати цю папку
table-unreadable-hint = Спробуйте ще раз від імені адміністратора
table-unreadable-hint-mac = Дозвольте «Повний доступ до диска» в Системних параметрах › Конфіденційність і безпека, потім скануйте знову
table-no-match = Нічого не знайдено
table-empty = Ця папка порожня
table-missing = Папку не знайдено
table-missing-hint = Можливо, її перемістили або видалили, або її диск не підключено
table-no-findings = Помічник тут нічого не позначив
# Next to a row while it is being moved to the trash or deleted.
table-deleting = видалення…
table-shared-file = Цей файл видно в кількох місцях диска, але зберігається він один раз. Його розмір пораховано лише в одному з них.
panel-after-scan = Буде доступно після сканування
panel-empty = Тут поки нічого немає

## File types (legend of the map, the Extensions tab)

type-video = Відео
type-audio = Аудіо
type-images = Зображення
type-archives = Архіви
type-documents = Документи
type-code = Код і текст
type-programs = Програми
type-data = Бази даних і диски
type-models = Моделі ШІ
type-system = Системні
type-other = Інше

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Фокус
map-folder = Папка
# A block that joins many small files and folders.
map-small-items = Дрібні елементи
map-items = { $n ->
    [one] { $n } елемент
    [few] { $n } елементи
   *[many] { $n } елементів
}
# $share is a percentage like "12.5 %".
map-share = { $share } карти

## Status bar

status-scanning = Сканування
status-stopped = Зупинено
status-done = Готово
# Short labels before numbers: "Files 682,904".
status-files = Файли
status-folders = Папки
status-size = Розмір
status-allocated = На диску
status-system-volumes = Ще { $size } займає сама macOS: файли запуску та пам’ять. Місце, зайняте локальними знімками, теж не враховано.
status-time = Час
# Scan speed.
status-rate = { $n } файлів/с
elev-waiting = Очікування підтвердження прав адміністратора…
elev-queued = Захищені папки буде прочитано після сканування
elev-reading = Читання захищених папок…
elev-done = Захищені папки прочитано
elev-partial = Частина папок і далі захищена
elev-declined = Права адміністратора не надано
# Folders the scan was not allowed to read.
denied-count = { $n } без доступу
denied-hint-mac = Надайте Heft повний доступ до диска в Системних параметрах › Конфіденційність і безпека, потім натисніть, щоб знову прочитати ці папки
denied-hint-reread = Натисніть, щоб прочитати ці папки знову
denied-hint-admin = Натисніть, щоб прочитати їх від імені адміністратора без перезапуску
# Free space of a disk: "120 GB free of 1 TB".
free-of = вільно { $free } із { $total }

## Start screen

start-title = Що займає місце?
start-subtitle = Виберіть диск, вкажіть папку або перетягніть її сюди
start-volumes = Диски
start-recent = Нещодавні папки

## Context menu of a row

menu-open = Відкрити
menu-copy-path = Копіювати шлях
menu-scan-folder = Сканувати цю папку
menu-ask-ai = Запитати помічника про цю папку
menu-trash = Перемістити до кошика
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Перемістити до смітника
menu-delete = Видалити назавжди

## Removing files

remove-trash-title = Перемістити до кошика?
remove-trash-title-mac = Перемістити до смітника?
remove-delete-title = Видалити назавжди?
# Dialog buttons.
remove-trash-ok = Перемістити до кошика
remove-trash-ok-mac = Перемістити до смітника
remove-delete-ok = Видалити
remove-cannot-undo = Цю дію не можна скасувати.
remove-self-warning = Тут розташовано сам Heft. Після видалення він перестане працювати.
remove-shared-note = Частина цих файлів використовується й з інших папок, тому місця може звільнитися менше, ніж вони займають.
remove-last-copy-warning = Наскільки бачить Heft, жодної копії виділеного не залишиться.
remove-nothing = Нічого видаляти: цих шляхів уже немає в результатах сканування
remove-items = { $n ->
    [one] { $n } елемент
    [few] { $n } елементи
   *[many] { $n } елементів
}
# A notification; $error is the system's message, usually in English.
op-failed = Не вдалося: { $error }
internal-error = Внутрішня помилка: { $error }. Heft працює далі, подробиці в { $log }
crash-closed = Heft закрився через помилку. Подробиці в { $log }
crash-no-start = Heft не вдалося запустити: { $error }. Подробиці в { $log }
crash-folder-left-out = Heft закрився через помилку, коли показував { $folder }, тому запустився без цієї папки. Подробиці в { $log }
mac-menu-about = Про Heft
mac-menu-hide = Сховати Heft
mac-menu-hide-others = Сховати інші
mac-menu-show-all = Показати все
mac-menu-quit = Завершити Heft
mac-menu-edit = Редагування
mac-menu-undo = Скасувати
mac-menu-redo = Повторити
mac-menu-cut = Вирізати
mac-menu-copy = Скопіювати
mac-menu-paste = Вставити
mac-menu-select-all = Вибрати все
mac-menu-window = Вікно
mac-menu-minimize = Сховати в Dock
mac-menu-close = Закрити вікно

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Знімок · { $age }
snapshot-updating = оновлення…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Показано дані зі знімка від { $when }.
snapshot-refreshing = У фоновому режимі триває нове сканування; після завершення воно замінить знімок.
snapshot-rescan = Скануйте знову, щоб оновити дані.
snapshot-offer = Вміст проаналізованих папок змінився. Оновити аналіз?
# Button.
snapshot-offer-update = Оновити

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Збірка { $build } · Про програму й оновлення
version-new-tip = Доступна нова версія: { $version }
# Small button in the title bar.
version-restart = Доступна нова версія: перезапустити
version-restarting = Перезапуск…
version-restart-waiting = Heft перезапуститься, коли закінчить видалення…
version-restart-failed = Нова версія не запустилася: { $error }. Це вікно продовжує працювати. Якщо наступного разу Heft не відкриється, завантажте його знову зі сторінки випуску.

## About and updates (the window opened by a click on the version)

upd-stable = Стабільна
upd-dev-build = Збірка для розробників
# $kind is upd-stable or upd-dev-build.
upd-current = Поточна версія { $version } · { $kind }
upd-checking = Перевірка оновлень…
upd-not-checked = Ще не перевірялося
# $ago is one of the ago-… texts.
upd-last-checked = Остання перевірка: { $ago }
upd-check-now = Перевірити
upd-up-to-date = У вас остання версія Heft.
# $error explains why, often in English (network messages).
upd-check-failed = Не вдалося перевірити оновлення: { $error }
upd-check-failing = Остання успішна перевірка оновлень: { $ago }. Цього разу перевірити не вдалося: { $error }
upd-new-version = Доступна нова версія: { $version }
# $done and $total are sizes.
upd-downloading = Завантаження та перевірка підпису… { $done } / { $total }
upd-installed = Встановлено версію { $version }
upd-replaced = Новіша версія вже встановлена
upd-restart-hint = Перезапустіть Heft, щоб перейти на нову версію. Відкриється та сама папка.
upd-restart = Перезапустити
upd-failed = Оновлення не встановлено
upd-release-page = Сторінка випуску
# Button: download and install the new version.
upd-install = Оновити
upd-no-install-build = Запущено з папки збірки: завантажте випуск самостійно.
upd-no-install-readonly = Папка програми захищена від запису: завантажте випуск самостійно.
upd-no-install-bundle = Запущено не з Heft.app: завантажте випуск самостійно.
upd-no-install = Завантажте випуск самостійно.
upd-download = Завантажити
upd-whats-new = Що нового в Heft { $version }
# Small labels above version numbers.
upd-current-label = Поточна версія
upd-new-label = Нова версія
upd-no-notes = Приміток до випуску немає.
upd-skip = Пропустити цю версію
upd-skipped = Пропущено: для цього випуску немає номера версії з крапкою
upd-auto = Автоматично перевіряти оновлення
upd-build = Збірка { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = недійсний відкритий ключ: { $error }
upd-err-signature = недійсний підпис: { $error }
upd-err-signature-text = недійсний підпис: це не текст
upd-err-verify = підпис не збігається: { $error }
upd-err-manifest = недійсний опис випуску: { $error }
upd-err-manifest-other = опис випуску підписано для іншого файлу
upd-err-address = несподівана адреса завантаження { $url }
upd-err-file-other = файл підписано як інший файл
upd-err-too-large = файл більший, ніж зазначено в описі випуску
upd-err-size = завантажено байтів: { $got }, очікувалося: { $want }
upd-err-checksum = контрольна сума SHA-256 не збігається
upd-err-no-build = для цього комп’ютера в цьому випуску немає збірки
upd-err-move-old = не вдалося перемістити запущену копію: { $error }
upd-err-move-new = не вдалося замінити програму новою версією: { $error }
upd-err-archive = у завантаженому архіві немає Heft.app
# The interface language picker.
lang-label = Мова
# First item of the list: follow the system. $name is that language's own name.
lang-system = Системна ({ $name })
mcp-connect-title = Підключити до вашого ШІ-агента
mcp-connect-hint = Claude Code, Codex та інші агенти зможуть читати скани Heft. Скопіюйте текст налаштування й вставте його агентові.
mcp-connect-copy = Скопіювати текст налаштування
mcp-connect-copied = Скопійовано. Вставте в чат агента: він сам підключить Heft.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Безпечно
verdict-probably-safe = Імовірно безпечно
# Needs the person to look before deciding.
verdict-review = Перевірте самі
verdict-keep = Залишити
# Heading of the group of findings shown only to explain them.
ai-group-keep = Не чіпати

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = ШІ
ai-chip-error = ШІ · помилка
ai-chip-freeable = ШІ · { $size }
ai-offline-tip = Помічник недоступний. Натисніть, щоб відкрити панель знахідок
# Title of the panel with the assistant's findings.
ai-insights = Знахідки
ai-chat = Чат
ai-thinking = Міркує
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } крок
    [few] { $n } кроки
   *[many] { $n } кроків
}
ai-stop = Зупинити
ai-can-free = Можна звільнити
ai-nothing-yet = Знахідок поки немає. Помічник вивчає результати цього сканування й радить, що можна безпечно видалити; сам він нічого не видаляє.
# Main button: the standard analysis.
ai-analyze = Проаналізувати диск
ai-analyze-via = Працює через { $via }. Назви папок і файлів, які він читає, надсилаються туди.
# Under the big number of what can be freed.
ai-safe-and-probably = безпечно та імовірно безпечно
ai-what-takes = Що займає місце
ai-selected = { $n ->
    [one] Вибрано { $n }
    [few] Вибрано { $n }
   *[many] Вибрано { $n }
}
ai-trash-selected = Перемістити до кошика…
ai-trash-selected-mac = Перемістити до смітника…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } папка
    [few] { $n } папки
   *[many] { $n } папок
}
ai-card-after = після видалення:
ai-card-more = { $n ->
    [one] + ще { $n }
    [few] + ще { $n }
   *[many] + ще { $n }
}
ai-card-read-more = Ще
ai-card-less = Згорнути
ai-card-show = Показати
ai-card-ask = Запитати помічника
ai-card-hide = Приховати
ai-group-hidden = Приховані
ai-card-restore = Показати знову
# Status texts.
ai-status-offline = помічник недоступний
ai-status-starting = запуск помічника
ai-status-nokey = додайте ключ DeepSeek API в налаштуваннях помічника
ai-status-nokey-api = додайте ключ { $provider } у налаштуваннях помічника
ai-waiting = Почнеться, щойно помічник запуститься
ai-status-failed = не вдалося отримати відповідь

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Що можна видалити?
ask-space = Що займає найбільше місця?
ask-what-folder = Що це за папка?
ask-folder = Що це за папка і чи можна щось із неї видалити?
# $title is the name of a finding.
ask-group = Розкажіть докладніше про групу «{ $title }»: що в ній є і що станеться, якщо її видалити?

## The assistant: chat

chat-placeholder = Запитайте помічника…
chat-placeholder-queue = Пишіть: повідомлення піде після відповіді…
chat-untitled = Чат без назви
chat-new = Новий чат
chat-settings = Налаштування помічника
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Налаштування помічника · пам’ять { $pct }%
chat-jump-latest = До кінця
chat-opening = Відкриття чату…
chat-intro-title = Чим допомогти?
chat-intro-body = Помічник бачить результати цього сканування: розміри папок, типи й вік файлів. Він лише радить, а видаляєте завжди ви.
chat-queue-held = У черзі, не надіслано: відповідь зупинено
chat-queue-unsent = У черзі, ще не надіслано
chat-queue-waiting = У черзі: піде після відповіді
chat-send = Надіслати
# Small button: put the queued message into the running answer.
chat-queue-now = Зараз
chat-queue-now-tip = Додати до поточної відповіді
chat-send-tip = Надіслати (Enter); Shift+Enter: новий рядок
chat-copied = Скопійовано
chat-stopped = Зупинено
chat-compacting = Стискання пам’яті розмови…
chat-compacted = Пам’ять розмови стиснуто
chat-compact-failed = Не вдалося стиснути пам’ять розмови
chat-not-saved = Поки не збережено ({ $error }). Heft пробує знову. Якщо закрити його зараз, цей чат або новий ключ можуть пропасти.
chat-open-failed = Не вдалося відкрити чат: { $error }
chat-open-elsewhere = Цей чат відкрито в іншому вікні Heft. Продовжуйте його там.
chat-changed-elsewhere = Цей чат продовжили в іншому вікні Heft. Щоб відкрити його тут, перезапустіть Heft.
# Labels in the developer details of a tool call.
chat-tool = Інструмент
chat-request = Запит
chat-result = Результат
chat-no-result = (немає результату)
chat-running = виконується…
# Error cards in the chat.
err-nokey-title = Помічникові потрібен ключ DeepSeek
err-nokey-body = Вставте ключ у налаштуваннях помічника; він зберігається в зашифрованому вигляді для цього користувача.
err-nokey-action = Додати ключ
err-network-title = Немає зв’язку з DeepSeek
err-network-body = Запит не вдалося надіслати. Перевірте підключення й спробуйте ще раз.
err-other-title = Щось пішло не так
err-other-body = Помічник не зміг завершити відповідь.
err-retry = Повторити
err-details = Подробиці для розробників
err-hide-details = Сховати подробиці
err-provider-any = Сервіс ШІ
err-nokey-title-api = Помічникові потрібен ключ { $provider }
err-key-refused-title = { $provider }: ключ не прийнято
err-key-refused-body = Вставте правильний ключ у налаштуваннях помічника.
err-balance-title = { $provider }: на рахунку немає коштів
err-balance-body = Поповніть рахунок на сайті сервісу й повторіть спробу.
err-balance-action = Поповнити
err-limit-title = { $who } зараз не може відповісти
err-limit-body = Ліміт вичерпано або сервіс перевантажений. Зачекайте трохи й повторіть спробу.
err-network-title-api = { $provider }: немає зв’язку
err-signin-title = У { $agent } потрібно увійти знову
err-signin-body = Відкрийте { $agent }, увійдіть і повторіть спробу.
err-agent-title = { $agent } не зміг відповісти

## The assistant: list of chats and settings

chats-title = Чати
chats-removed = Чат вилучено зі списку
chats-undo = Скасувати
chats-empty = Чатів поки немає
chats-busy = Інші чати відкриються, коли відповідь буде готова
settings-key = Ключ DeepSeek
settings-key-store-win = Зберігається в зашифрованому вигляді для цього користувача Windows (DPAPI); ніколи не показується знову й не надсилається нікуди, крім DeepSeek.
settings-key-store-mac = Зберігається у Зв’язці ключів macOS; ніколи не показується знову й не надсилається нікуди, крім DeepSeek.
settings-key-store-other = Зберігається в папці даних Heft для цього користувача; не надсилається нікуди, крім DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Ключ збережено
settings-key-remove = Видалити ключ
settings-key-save = Зберегти
settings-starting = Помічник запускається…
settings-key-checking = Перевірка ключа в DeepSeek…
settings-key-ok = Ключ працює.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = Ключ працює. Баланс: { $balance }
settings-key-rejected = DeepSeek не прийняв цей ключ. Видаліть його й вставте правильний.
settings-key-offline = Не вдалося зв’язатися з DeepSeek, щоб перевірити ключ; його збережено.
settings-key-no-balance = Ключ працює, але на рахунку немає коштів ({ $balance }). Поповніть його, інакше запитання не пройдуть.
settings-key-not-stored = Не вдалося зберегти ключ: { $error }
settings-key-unreadable = Не вдалося прочитати ключ, збережений раніше. Вставте його знову.
settings-key-change-lost = Останню зміну ключа API не збережено ({ $error }), і вона пропаде, коли Heft закриється. Відкрийте налаштування помічника, видаліть ключ і введіть його знову. Якщо macOS запитає про доступ до Зв’язки ключів, дозвольте.
settings-key-none = Працює без ключа
settings-key-optional = Залиште порожнім, якщо серверу не потрібен ключ.
settings-engine-failed = Ця частина помічника не запустилася, тому ключ зараз не спрацює. Перезапустіть Heft, щоб спробувати знову. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Отримати ключ: platform.deepseek.com
settings-model = Модель
# How long the model thinks before answering.
settings-reasoning = Міркування
effort-default = Типове
effort-off = Вимк.
effort-low = Низьке
effort-high = Високе
effort-max = Макс.
settings-actions = Дії
settings-details = Завжди показувати подробиці (запити й результати)
settings-memory = Пам’ять
# $pct is a whole number of percent.
settings-memory-used = Цей чат займає { $pct }%
settings-memory-hint = Коли пам’ять заповниться, помічник сам стисне розмову.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Оглядає диск загалом
act-overview-done = Оглянув диск загалом
act-list-run = Переглядає вміст { $path }
act-list-done = Переглянув вміст { $path }
act-describe-run = Вивчає { $path }
act-describe-done = Вивчив { $path }
act-find-run = Шукає: { $what }
act-find-done = Шукав: { $what }
act-find-files-run = Шукає файли
act-find-files-done = Шукав файли
act-detect-run = Перевіряє кеші, збірки й тимчасові файли
act-detect-done = Перевірив кеші, збірки й тимчасові файли
act-query-run = Підраховує за результатами сканування
act-query-done = Підрахував за результатами сканування
act-look-run = Дивиться на карту { $path }
act-look-done = Подивився на карту { $path }
act-look-disk-run = Дивиться на карту диска
act-look-disk-done = Подивився на карту диска
act-image-run = Вивчає зображення
act-image-done = Вивчив зображення
act-apps-run = Перевіряє встановлені програми
act-apps-done = Перевірив встановлені програми
act-web-search-run = Шукає в інтернеті: «{ $query }»
act-web-search-done = Шукав в інтернеті: «{ $query }»
act-web-read-run = Читає { $host }
act-web-read-done = Прочитав { $host }
act-flag-run = Позначає: { $title }
act-flag-done = Позначив: { $title }
act-unflag-run = Знімає позначку: { $title }
act-unflag-done = Зняв позначку: { $title }
act-highlight-run = Виділяє { $path }
act-highlight-done = Виділив { $path }
act-summary-run = Пише підсумок
act-summary-done = Написав підсумок
act-tip-run = Пише пораду
act-tip-done = Залишив пораду
act-clear-run = Прибирає свої позначки
act-clear-done = Прибрав свої позначки
act-skill-run = Відкриває інструкцію з аналізу диска
act-skill-done = Відкрив інструкцію з аналізу диска
act-read-run = Читає файл
act-read-done = Прочитав файл
# $name is a tool's technical name.
act-other-run = Працює…
act-other-done = Виконано { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Не вдалося: { $action }
act-thinking-run = Міркує…
act-thinking-done = Поміркував
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } дія
    [few] { $n } дії
   *[many] { $n } дій
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Результати збірки
detect-build-consequence = їх заново створить наступна збірка цього проєкту; перша збірка буде повільнішою
detect-deps-title = Залежності проєктів (node_modules, venv)
detect-deps-consequence = відновлюються командою npm install або pip install у цьому проєкті
detect-pkg-cache-title = Кеші менеджерів пакетів
detect-pkg-cache-consequence = пакети буде завантажено знову, коли знадобляться
detect-app-cache-title = Кеші браузерів і програм
detect-app-cache-consequence = програми створять їх заново; спершу закрийте програму
detect-temp-title = Тимчасові файли
detect-temp-consequence = нічого не станеться; файли, що використовуються, буде пропущено
detect-logs-title = Файли журналів
detect-logs-consequence = потрібні лише для пошуку несправностей
detect-dumps-title = Дампи збоїв
detect-dumps-consequence = потрібні лише розробникам, які розбирають старі збої
detect-old-downloads-title = Старі інсталятори й образи дисків у папці «Завантаження»
detect-old-downloads-consequence = завантажте знову, якщо доведеться перевстановлювати
detect-big-old-title = Великі файли, до яких не зверталися понад рік
detect-big-old-consequence = залежить від файлу: перевірте кожен
detect-extra-copies-title = Великі файли, схожі на зайві копії
detect-extra-copies-consequence = по одній копії залишиться; порівнювалися лише назва й розмір, тому перед видаленням відкрийте файл
detect-last-copies-consequence = для частини з них Heft не знайшов копії, яка залишиться; порівнювалися лише назва й розмір, тому перед видаленням перевірте, що копія у вас є
detect-old-archives-title = Старі архіви в «Завантаженнях»
detect-old-archives-consequence = там може бути єдина копія фото, резервних даних чи роботи: спершу зазирніть усередину
detect-win-update-title = Завантажені оновлення Windows
detect-win-update-consequence = потрібні оновлення Windows завантажить знову
detect-recycle-title = Кошик
detect-recycle-title-mac = Смітник
detect-recycle-consequence = видалені файли вже не можна буде відновити
detect-system-files-title = Файли глибокого сну та підкачування
detect-system-files-consequence = керуються системою; зменшуйте їх у параметрах системи, ніколи не видаляйте
detect-models-title = Ваги моделей ШІ
detect-models-consequence = моделі доведеться завантажувати знову (часто багато гігабайтів)
detect-vm-title = Віртуальні машини та диски Docker
detect-vm-consequence = усе всередині віртуальної машини або контейнера буде втрачено
detect-games-title = Бібліотеки ігор
detect-games-consequence = ігри доведеться завантажувати знову; видаляйте їх у лаунчері
detect-old-system-title = Попереднє встановлення Windows
detect-old-system-consequence = повернутися до попередньої Windows уже не вдасться; видаліть її через «Очищення диска»
detect-backups-title = Резервні копії пристроїв
detect-backups-consequence = резервну копію буде втрачено; залиште найновішу
detect-other-title = Інше

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Результати збірки Rust
demo-rust-reason = Скомпільовані файли проєктів на Rust (папки target поруч із Cargo.toml). Cargo записує їх щоразу під час збірки й завжди може створити знову; інкрементальні кеші за місяці розростаються без обмежень.
demo-rust-consequence = буде створено знову під час наступного cargo build, який цього разу триватиме довше
demo-tools-title = Кеші інструментів
demo-tools-reason = Кеші Python, засобів запуску тестів і веб-збирачів. Кожен інструмент заповнить їх знову під час наступного запуску.
demo-tools-consequence = перший запуск кожного інструмента буде трохи повільнішим
demo-node-title = Залежності Node.js
demo-node-reason = Встановлені npm-пакети проєктів на JavaScript. npm install відновлює їх із package-lock.json, але старий проєкт може вже не встановитися без помилок.
demo-node-consequence = перш ніж знову братися за проєкт, виконайте в ньому npm install
demo-venv-title = Віртуальні середовища Python
demo-venv-reason = Окремі інсталяції Python із пакетами проєкту. Їх можна створити знову за requirements або pyproject, але пакети доведеться завантажити знову.
demo-venv-consequence = створіть знову командою uv sync або pip install -r requirements.txt
demo-dist-title = Результати збірки й випусків
demo-dist-reason = Папки, де зазвичай лежать згенеровані файли, але іноді там єдина копія збірки випуску. Перед видаленням загляньте всередину.
demo-dist-consequence = буде створено збіркою проєкту, якщо він іще збирається
demo-git-title = Історія Git
demo-git-reason = Повна історія кожного репозиторію. Якщо її видалити, буде втрачено всі коміти, які ніде не опубліковано.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } цієї папки
demo-summary-build = { $n ->
    [one] Результати збірки й залежності { $n } проєкту, розкидані по багатьох папках
    [few] Результати збірки й залежності { $n } проєктів, розкидані по багатьох папках
   *[many] Результати збірки й залежності { $n } проєктів, розкидані по багатьох папках
}
demo-largest-label = найбільший файл
demo-largest-note = Найбільший окремий файл у цьому скануванні.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Виконайте cargo clean у кожному проєкті, щоб звільнити це місце.
demo-tip-sort = Перемкніться на «На диску», щоб побачити, що справді займає місце.
demo-status = перевірка кешів у AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = Помічник працює через
settings-via-auto = Автоматично
settings-via-auto-hint = Збережений тут ключ має пріоритет; без ключа працює Claude Code або Codex, якщо встановлено й виконано вхід.
settings-via-key = Ключ API
settings-via-detecting = шукаємо…
settings-via-missing = не встановлено
settings-via-signed-out = вхід не виконано
settings-agent-model = Модель
settings-agent-default = типова для агента
settings-recommended = рекомендовано
settings-agent-other = Інша модель (Enter, щоб вибрати)
settings-agent-note = Працює за вашою підпискою { $agent } і її лімітами. Heft дає йому лише власні інструменти та пошук в інтернеті: без команд, без доступу до файлів, нічого не видаляє.
settings-provider = Провайдер
settings-provider-custom = Сумісний з OpenAI
settings-api-base = Адреса (base URL), Enter — зберегти
settings-api-base-bad = Ця адреса не підходить. Почніть її з https://. Адреса з http:// працює лише для цього комп’ютера та вашої локальної мережі.
settings-api-base-missing = Спершу введіть адресу сервера, наприклад http://localhost:11434/v1.
settings-api-model = Модель, Enter — зберегти
settings-api-key = Ключ { $provider }
settings-api-key-store-win = Зберігається в зашифрованому вигляді для цього користувача Windows (DPAPI); ніколи не показується знову й не надсилається нікуди, крім { $provider }.
settings-api-key-store-mac = Зберігається у Зв’язці ключів macOS; ніколи не показується знову й не надсилається нікуди, крім { $provider }.
settings-api-key-store-other = Зберігається в папці даних Heft для цього користувача; не надсилається нікуди, крім { $provider }.
settings-api-key-checking = Перевірка ключа в { $provider }…
settings-api-key-rejected = { $provider } не прийняв цей ключ. Видаліть його й вставте правильний.
settings-api-key-offline = Не вдалося зв’язатися з { $provider }, щоб перевірити ключ; його збережено.
settings-api-key-get = Отримати ключ { $provider }
err-nokey-agents = Або встановіть Claude Code чи Codex і увійдіть: помічник працюватиме через нього без ключа.
settings-via-unsupported = не підтримується
agent-unsupported = Ця установка { $agent } не підтримується: Heft не може її обмежити. Оновіть її або виберіть інший варіант у налаштуваннях помічника.
settings-models-refresh = Оновити список
settings-models-refreshing = оновлюємо список…
settings-models-more = Ще моделей: { $n }. Знайдіть нижче (Enter, щоб вибрати)
settings-model-use = Використати «{ $name }»
drive-reading = Читання…
drive-unavailable = Зараз недоступний
opening-folder = Відкриття { $path }…
elev-failed = Не вдалося отримати права адміністратора. Спробуйте ще раз
elev-restart = Перезапустіть Heft, щоб завершити оновлення, і спробуйте знову
item-gone = Цього вже немає на диску. Рядок прибрано зі списку
remove-admin-title = Потрібні права адміністратора
remove-admin-trash = Без прав адміністратора Windows не дає це видалити. Перемістити до кошика від імені адміністратора?
remove-admin-delete = Без прав адміністратора Windows не дає це видалити. Видалити назавжди від імені адміністратора? Цю дію не можна скасувати.
remove-admin-ok = Видалити з правами адміністратора
remove-other-disk = Не видалено: ця папка веде на інший диск або до системної папки, і все, що там лежить, зникло б. Heft не рахував її вміст
refused-bin-name = Windows не може покласти це до кошика через назву: власну або однієї з папок, де воно лежить. Щоб видалити, клацніть правою кнопкою миші й виберіть «Видалити назавжди»
refused-shell-name = Windows не може це відкрити: назва або одна з папок на шляху до нього закінчується крапкою чи пробілом або зарезервована системою
refused-unclear-name = у назві є символи, з якими Windows не впорається, або її не відрізнити від сусідньої. Нічого не змінено
refused-mount = усередині цієї папки підключено інший диск: { $path }. Спершу відключіть його, інакше все на ньому буде видалено
refused-mac-trash = { $error } Якщо macOS не дає Heft це видалити, перемістіть до смітника через Finder
err-setup-title = Помічник не може почати роботу
err-setup-settings = Відкрити налаштування
agent-missing = { $agent } не знайдено на цьому комп’ютері. Встановіть його й увійдіть, потім повторіть спробу, або виберіть інший варіант у налаштуваннях.
agent-signed-out = У { $agent } не виконано вхід. Відкрийте { $agent } і увійдіть, потім повторіть спробу, або виберіть інший варіант у налаштуваннях.
snapshot-lost = папка недоступна
snapshot-lost-tip = Папку не вдалося прочитати: можливо, її диск відключено. Підключіть його й натисніть F5, а поки показано попереднє сканування.
remove-size-folder = { $n ->
    [one] { $size } на диску, { $n } файл
    [few] { $size } на диску, { $n } файли
   *[many] { $size } на диску, { $n } файлів
}
remove-warn-system = Ця папка потрібна системі та вашим програмам. Без неї вони можуть перестати працювати.
remove-warn-system-file = Цим файлом керує сама система. Не видаляйте його вручну.
remove-warn-git = Тут зберігається історія проєкту. Усе, що не вивантажено в інше місце, пропаде.
remove-warn-browser = Тут закладки, паролі, історія та входи на сайти вашого браузера.
remove-warn-installer = Це потрібно встановленим програмам, щоб лагодити, оновлювати й видаляти їх.
remove-warn-keep = Heft радить залишити цю папку: вона ще потрібна.
remove-binned = Переміщено до кошика: { $size }. Місце звільниться, коли ви очистите кошик.
remove-binned-mac = Переміщено до смітника: { $size }. Місце звільниться, коли ви очистите смітник.
remove-bin-open = Відкрити кошик
remove-bin-open-mac = Відкрити смітник
remove-bin-refuse = Це вже в кошику. Очистьте його, щоб звільнити місце.
remove-bin-refuse-mac = Це вже в смітнику. Очистьте його, щоб звільнити місце.
ai-bin-hint = Очистьте кошик, щоб звільнити це місце.
ai-bin-hint-mac = Очистьте смітник, щоб звільнити це місце.
remove-failed = Не видалено: { $n } з { $total }
remove-partial = частину файлів уже могло бути видалено ({ $error }). Скануйте знову, щоб побачити, що залишилося.
remove-at-least = щонайменше { $size }
remove-uncounted-warning = Heft порахував тут не все: видалиться більше, ніж показано.
refused-protected = це цілий диск або папка, де містяться Windows, встановлені програми чи профілі користувачів. З правами адміністратора Heft такого не видаляє. Нічого не змінено
remove-admin-needed = Для видалення потрібні права адміністратора, елементів: { $n }
remove-admin-continue = Продовжити…
remove-failed-internal = внутрішня помилка
ai-removing = Видаляється { $n } з { $total }…
close-removing = { $n ->
    [one] Ще видаляється { $n } елемент. Heft закриється, коли закінчить. Закрийте ще раз, щоб закрити одразу.
    [few] Ще видаляються { $n } елементи. Heft закриється, коли закінчить. Закрийте ще раз, щоб закрити одразу.
   *[many] Ще видаляється { $n } елементів. Heft закриється, коли закінчить. Закрийте ще раз, щоб закрити одразу.
}
restart-removing = { $n ->
    [one] Ще видаляється { $n } елемент. Heft перезапуститься, коли закінчить.
    [few] Ще видаляються { $n } елементи. Heft перезапуститься, коли закінчить.
   *[many] Ще видаляється { $n } елементів. Heft перезапуститься, коли закінчить.
}
