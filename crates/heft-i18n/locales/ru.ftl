### Heft — русский. Ключи и комментарии к ним: en.ftl.

## Числа, размеры, даты

unit-b = Б
unit-kb = КБ
unit-mb = МБ
unit-gb = ГБ
unit-tb = ТБ
unit-auto = Авто
size = { $value }{" "}{ $unit }
percent = { $value }{" "}%
date = { $d }.{ $m }.{ $y }
datetime = { $date } { $time }
seconds = { $s }{" "}с
ago-now = только что
ago-min = { $n }{" "}мин назад
ago-hours = { $n }{" "}ч назад
ago-days = { $n ->
    [one] { $n } день назад
    [few] { $n } дня назад
   *[many] { $n } дней назад
}

## Общее

cancel = Отмена
close = Закрыть
reveal-explorer = Показать в Проводнике
reveal-finder = Показать в Finder

## Панель инструментов

toolbar-drives = Диски
toolbar-choose-folder = Выбрать папку…
toolbar-scan-parent = Сканировать родительскую папку
toolbar-stop = Остановить
toolbar-rescan = Пересканировать
toolbar-show-files = Показывать файлы в дереве
toolbar-treemap = Карта
toolbar-findings-only = Только находки помощника
toolbar-admin = Администратор
toolbar-admin-waiting = Ждём подтверждения…
toolbar-admin-tip = Прочитать защищённые папки без перезапуска
search-placeholder = Поиск по имени

mode-size = Размер
mode-allocated = На диске
mode-files = Файлы

tab-tree = Дерево
tab-top-files = Крупные файлы
tab-extensions = Расширения

## Колонки таблицы

col-name = Имя
col-size = Размер
col-allocated = На диске
col-files = Файлы
col-folders = Папки
col-percent = % от родителя
col-percent-tip-size = Доля в папке, где лежит, по размеру
col-percent-tip-allocated = Доля в папке, где лежит, по месту на диске
col-percent-tip-files = Доля в папке, где лежит, по числу файлов
col-modified = Изменён
col-path = Путь
col-extension = Расширение

table-scanning = Сканирование…
table-unreadable = Не удалось прочитать папку
table-unreadable-hint = Попробуйте от имени администратора
table-unreadable-hint-mac = Разрешите «Полный доступ к диску» в Системных настройках › Конфиденциальность и безопасность, затем просканируйте снова
table-no-match = Ничего не найдено
table-empty = Папка пуста
table-missing = Папка не найдена
table-missing-hint = Возможно, её переместили или удалили, либо диск не подключён
table-no-findings = Здесь помощник ничего не отметил
table-deleting = удаляется…
table-shared-file = Этот файл виден в нескольких местах диска, но хранится один раз. Его размер посчитан только в одном из них.
panel-after-scan = Будет доступно после сканирования
panel-empty = Здесь пока пусто

## Типы файлов

type-video = Видео
type-audio = Аудио
type-images = Изображения
type-archives = Архивы
type-documents = Документы
type-code = Код и текст
type-programs = Программы
type-data = Базы и образы дисков
type-models = ИИ-модели
type-system = Система
type-other = Прочее

## Карта

map-spotlight = Подсветка
map-folder = Папка
map-small-items = Мелочь
map-items = { $n ->
    [one] { $n } объект
    [few] { $n } объекта
   *[many] { $n } объектов
}
map-share = { $share } карты

## Строка состояния

status-scanning = Сканирование
status-stopped = Остановлено
status-done = Готово
status-files = Файлы
status-folders = Папки
status-size = Размер
status-allocated = На диске
status-system-volumes = Ещё { $size } занимает сама macOS: файлы запуска и память. Место, занятое локальными снимками, тоже не учтено.
status-time = Время
status-rate = { $n } файлов/с
elev-waiting = Ждём подтверждения администратора…
elev-queued = Защищённые папки будут прочитаны после сканирования
elev-reading = Читаем защищённые папки…
elev-done = Защищённые папки прочитаны
elev-partial = Часть папок по-прежнему защищена
elev-declined = В правах администратора отказано
denied-count = { $n } без доступа
denied-hint-mac = Разрешите «Полный доступ к диску» в Системных настройках › Конфиденциальность и безопасность, затем нажмите, чтобы перечитать эти папки
denied-hint-reread = Нажмите, чтобы перечитать эти папки
denied-hint-admin = Нажмите, чтобы прочитать их от имени администратора без перезапуска
free-of = свободно { $free } из { $total }

## Стартовый экран

start-title = Что занимает место?
start-subtitle = Выберите диск или папку либо перетащите папку сюда
start-volumes = Диски
start-recent = Недавние папки

## Контекстное меню строки

menu-open = Открыть
menu-copy-path = Копировать путь
menu-scan-folder = Сканировать эту папку
menu-ask-ai = Спросить помощника об этой папке
menu-trash = В корзину
menu-trash-mac = В корзину
menu-delete = Удалить навсегда

## Удаление

remove-trash-title = Переместить в корзину?
remove-trash-title-mac = Переместить в корзину?
remove-delete-title = Удалить навсегда?
remove-trash-ok = В корзину
remove-trash-ok-mac = В корзину
remove-delete-ok = Удалить
remove-cannot-undo = Это нельзя отменить.
remove-self-warning = Здесь лежит сам Heft. После удаления он перестанет работать.
remove-shared-note = Часть этих файлов используется и из других папок, поэтому места может освободиться меньше, чем они занимают.
remove-last-copy-warning = Насколько видит Heft, ни одной копии выделенного не останется.
remove-nothing = Удалять нечего: этих путей уже нет в сканировании
remove-items = { $n ->
    [one] { $n } объект
    [few] { $n } объекта
   *[many] { $n } объектов
}
op-failed = Не получилось: { $error }
internal-error = Внутренняя ошибка: { $error }. Heft работает дальше, подробности в { $log }
crash-closed = Heft закрылся из-за ошибки. Подробности в { $log }
crash-no-start = Heft не смог запуститься: { $error }. Подробности в { $log }
crash-folder-left-out = Heft закрылся из-за ошибки, когда показывал { $folder }, поэтому запустился без этой папки. Подробности в { $log }

## Строка меню на macOS

mac-menu-about = О программе Heft
mac-menu-hide = Скрыть Heft
mac-menu-hide-others = Скрыть остальные
mac-menu-show-all = Показать все
mac-menu-quit = Завершить Heft
mac-menu-edit = Правка
mac-menu-undo = Отменить
mac-menu-redo = Повторить
mac-menu-cut = Вырезать
mac-menu-copy = Скопировать
mac-menu-paste = Вставить
mac-menu-select-all = Выбрать все
mac-menu-window = Окно
mac-menu-minimize = Убрать в Dock
mac-menu-close = Закрыть окно

## Слепки

snapshot-age = Слепок · { $age }
snapshot-updating = обновляется…
snapshot-shown = Показан слепок от { $when }.
snapshot-refreshing = В фоне идёт свежее сканирование, оно заменит слепок, когда закончится.
snapshot-rescan = Пересканируйте, чтобы обновить.
snapshot-offer = Диск изменился в папках из анализа. Обновить анализ?
snapshot-offer-update = Обновить

## Версия в заголовке

version-tip = Сборка { $build } · О программе и обновления
version-new-tip = Доступна новая версия: { $version }
version-restart = Доступна новая версия: перезапустить
version-restarting = Перезапускается…
version-restart-waiting = Heft перезапустится, когда закончит удаление…
version-restart-failed = Новая версия не запустилась: { $error }. Это окно продолжает работать. Если в следующий раз Heft не откроется, скачайте его заново со страницы выпуска.

## О программе и обновления

upd-stable = Стабильная
upd-dev-build = Сборка для разработки
upd-current = Текущая версия { $version } · { $kind }
upd-checking = Проверяем обновления…
upd-not-checked = Ещё не проверялось
upd-last-checked = Проверено { $ago }
upd-check-now = Проверить сейчас
upd-up-to-date = У вас последняя версия.
upd-check-failed = Не удалось проверить обновления: { $error }
upd-check-failing = Последняя удачная проверка обновлений: { $ago }. Сейчас проверить не удалось: { $error }
upd-new-version = Доступна новая версия: { $version }
upd-downloading = Скачиваем и проверяем подпись… { $done } из { $total }
upd-installed = Установлена версия { $version }
upd-replaced = Более новая версия уже установлена
upd-restart-hint = Перезапустите Heft, чтобы её запустить. Откроется та же папка.
upd-restart = Перезапустить
upd-failed = Обновление не установилось
upd-release-page = Страница выпуска
upd-install = Обновить
upd-no-install-build = Heft запущен из папки сборки: скачайте выпуск вручную.
upd-no-install-readonly = В папку программы нельзя писать: скачайте выпуск вручную.
upd-no-install-bundle = Heft запущен не из Heft.app: скачайте выпуск вручную.
upd-no-install = Скачайте выпуск вручную.
upd-download = Скачать
upd-whats-new = Что нового в Heft { $version }
upd-current-label = Сейчас
upd-new-label = Новая версия
upd-no-notes = Описания выпуска нет.
upd-skip = Пропустить эту версию
upd-skipped = Пропущена: точки на версии для этого выпуска не будет
upd-auto = Проверять обновления автоматически
upd-build = Сборка { $build }
upd-err-key = неверный открытый ключ: { $error }
upd-err-signature = неверная подпись: { $error }
upd-err-signature-text = неверная подпись: это не текст
upd-err-verify = подпись не сходится: { $error }
upd-err-manifest = неверное описание выпуска: { $error }
upd-err-manifest-other = описание выпуска подписано для другого файла
upd-err-address = неожиданный адрес загрузки { $url }
upd-err-file-other = файл подписан как другой файл
upd-err-too-large = файл больше, чем сказано в описании выпуска
upd-err-size = скачано { $got } байт, ожидалось { $want }
upd-err-checksum = контрольная сумма SHA-256 не совпала
upd-err-no-build = в этом выпуске нет сборки для этого компьютера
upd-err-move-old = не удалось отодвинуть работающую копию: { $error }
upd-err-move-new = не удалось поставить новую версию на место: { $error }
upd-err-archive = в скачанном архиве нет Heft.app
lang-label = Язык
lang-system = Как в системе ({ $name })
mcp-connect-title = Подключить к своему ИИ-агенту
mcp-connect-hint = Claude Code, Codex и другие агенты смогут читать сканы Heft. Скопируйте текст настройки и вставьте его агенту.
mcp-connect-copy = Скопировать текст
mcp-connect-copied = Скопировано. Вставьте в чат агента: он сам подключит Heft.

## Помощник: вердикты

verdict-safe = Безопасно
verdict-probably-safe = Скорее безопасно
verdict-review = Проверьте сами
verdict-keep = Оставить
ai-group-keep = Лучше не трогать

## Помощник: панель находок

ai-chip = ИИ
ai-chip-error = ИИ · ошибка
ai-chip-freeable = ИИ · { $size }
ai-offline-tip = Помощник недоступен. Нажмите, чтобы открыть панель находок
ai-insights = Находки
ai-chat = Чат
ai-thinking = Думает
ai-steps = { $n ->
    [one] { $n } шаг
    [few] { $n } шага
   *[many] { $n } шагов
}
ai-stop = Остановить
ai-can-free = Можно освободить
ai-nothing-yet = Пока ничего не отмечено. Помощник посмотрит на это сканирование и подскажет, что можно удалить; сам он ничего не удаляет.
ai-analyze = Проанализировать диск
ai-analyze-via = Работает через { $via }. Имена папок и файлов, которые он читает, отправляются туда.
ai-safe-and-probably = безопасно и скорее безопасно
ai-what-takes = Что занимает место
ai-selected = Выбрано: { $n }
ai-trash-selected = В корзину…
ai-trash-selected-mac = В корзину…
ai-card-folders = { $n ->
    [one] { $n } папка
    [few] { $n } папки
   *[many] { $n } папок
}
ai-card-after = после удаления:
ai-card-more = и ещё { $n } поменьше
ai-card-read-more = Ещё
ai-card-less = Свернуть
ai-card-show = Показать
ai-card-ask = Спросить помощника
ai-card-hide = Скрыть
ai-group-hidden = Скрытые
ai-card-restore = Показать снова
ai-status-offline = помощник недоступен
ai-status-starting = помощник запускается
ai-status-nokey = добавьте ключ DeepSeek в настройках помощника
ai-status-nokey-api = добавьте ключ { $provider } в настройках помощника
ai-waiting = Начнёт, как только помощник запустится
ai-status-failed = ответ не получился

ask-delete = Что можно удалить?
ask-space = Что занимает больше всего места?
ask-what-folder = Что это за папка?
ask-folder = Что это за папка и можно ли что-то из неё удалить?
ask-group = Расскажи подробнее о группе «{ $title }»: что в ней и что будет, если её удалить?

## Помощник: чат

chat-placeholder = Спросите помощника…
chat-placeholder-queue = Пишите: отправится после ответа…
chat-untitled = Без названия
chat-new = Новый разговор
chat-settings = Настройки помощника
chat-settings-memory = Настройки помощника · память { $pct }%
chat-jump-latest = К последнему
chat-opening = Открываем разговор…
chat-intro-title = Чем помочь?
chat-intro-body = Помощник видит это сканирование: размеры папок, типы и возраст файлов. Он только советует, удаляете всегда вы сами.
chat-queue-held = В очереди, не отправлено: ответ остановлен
chat-queue-unsent = В очереди, ещё не отправлено
chat-queue-waiting = В очереди: отправится после ответа
chat-send = Отправить
chat-queue-now = Сейчас
chat-queue-now-tip = Добавить в текущий ответ
chat-send-tip = Отправить (Enter); Shift+Enter — новая строка
chat-copied = Скопировано
chat-stopped = Остановлено
chat-compacting = Сжимаем память разговора…
chat-compacted = Память разговора сжата
chat-compact-failed = Не удалось сжать память разговора
chat-not-saved = Пока не сохранено ({ $error }). Heft пробует снова. Если закрыть его сейчас, этот разговор или новый ключ могут пропасть.
chat-open-failed = Не удалось открыть разговор: { $error }
chat-open-elsewhere = Этот разговор открыт в другом окне Heft. Продолжайте его там.
chat-changed-elsewhere = Этот разговор продолжили в другом окне Heft. Чтобы открыть его здесь, перезапустите Heft.
chat-tool = Инструмент
chat-request = Запрос
chat-result = Ответ
chat-no-result = (пусто)
chat-running = выполняется…
err-nokey-title = Помощнику нужен ключ DeepSeek
err-nokey-body = Вставьте ключ в настройках помощника; он хранится зашифрованным для этого пользователя.
err-nokey-action = Ввести ключ
err-network-title = Нет связи с DeepSeek
err-network-body = Запрос не прошёл. Проверьте подключение и попробуйте ещё раз.
err-other-title = Что-то пошло не так
err-other-body = Помощник не смог закончить ответ.
err-retry = Повторить
err-details = Подробности для разработчика
err-hide-details = Скрыть подробности
err-provider-any = Сервис ИИ
err-nokey-title-api = Помощнику нужен ключ { $provider }
err-key-refused-title = { $provider }: ключ не принят
err-key-refused-body = Вставьте правильный ключ в настройках помощника.
err-balance-title = { $provider }: на счёте нет денег
err-balance-body = Пополните счёт на сайте сервиса и повторите.
err-balance-action = Пополнить
err-limit-title = { $who } сейчас не может ответить
err-limit-body = Лимит исчерпан или сервис перегружен. Подождите немного и повторите.
err-network-title-api = { $provider }: нет связи
err-signin-title = В { $agent } нужно войти заново
err-signin-body = Откройте { $agent }, войдите и повторите.
err-agent-title = { $agent } не смог ответить

## Помощник: разговоры и настройки

chats-title = Разговоры
chats-removed = Разговор убран из списка
chats-undo = Вернуть
chats-empty = Разговоров пока нет
chats-busy = Другие разговоры откроются, когда ответ закончится
settings-key = Ключ DeepSeek
settings-key-store-win = Хранится зашифрованным для этого пользователя Windows (DPAPI); больше не показывается и уходит только в DeepSeek.
settings-key-store-mac = Хранится в Связке ключей macOS; больше не показывается и уходит только в DeepSeek.
settings-key-store-other = Хранится в папке данных Heft этого пользователя; уходит только в DeepSeek.
settings-key-saved = Ключ сохранён
settings-key-remove = Удалить ключ
settings-key-save = Сохранить
settings-starting = Помощник запускается…
settings-key-checking = Проверяем ключ в DeepSeek…
settings-key-ok = Ключ работает.
settings-key-ok-balance = Ключ работает. Баланс: { $balance }
settings-key-rejected = DeepSeek не принял этот ключ. Удалите его и вставьте правильный.
settings-key-offline = Не удалось связаться с DeepSeek для проверки; ключ сохранён.
settings-key-no-balance = Ключ работает, но на счёте нет денег ({ $balance }). Пополните его, иначе вопросы не пройдут.
settings-key-not-stored = Не удалось сохранить ключ: { $error }
settings-key-unreadable = Не удалось прочитать сохранённый раньше ключ. Вставьте его снова.
settings-key-change-lost = Последнее изменение ключа API не сохранено ({ $error }) и пропадёт, когда Heft закроется. Откройте настройки помощника, удалите ключ и введите его снова. Если macOS спросит о доступе к Связке ключей, разрешите.
settings-key-none = Работает без ключа
settings-key-optional = Оставьте пустым, если серверу не нужен ключ.
settings-engine-failed = Эта часть помощника не запустилась, поэтому ключ сейчас не сработает. Перезапустите Heft, чтобы попробовать снова. { $error }
settings-key-get = Получить ключ на platform.deepseek.com
settings-model = Модель
settings-reasoning = Вдумчивость
effort-default = Как у модели
effort-off = Выкл.
effort-low = Низкая
effort-high = Высокая
effort-max = Максимум
settings-actions = Действия
settings-details = Всегда показывать подробности (запросы и ответы)
settings-memory = Память
settings-memory-used = Этот разговор занимает { $pct }%
settings-memory-hint = Когда память заполнится, помощник сам сожмёт разговор.

## Помощник: что он делает

act-overview-run = Смотрю общую картину диска
act-overview-done = Посмотрел общую картину диска
act-list-run = Смотрю, что в { $path }
act-list-done = Посмотрел, что в { $path }
act-describe-run = Изучаю { $path }
act-describe-done = Изучил { $path }
act-find-run = Ищу { $what }
act-find-done = Поискал { $what }
act-find-files-run = Ищу файлы
act-find-files-done = Поискал файлы
act-detect-run = Проверяю кэши, сборки и временные файлы
act-detect-done = Проверил кэши, сборки и временные файлы
act-query-run = Считаю по данным сканирования
act-query-done = Посчитал по данным сканирования
act-look-run = Смотрю на карту { $path }
act-look-done = Посмотрел на карту { $path }
act-look-disk-run = Смотрю на карту диска
act-look-disk-done = Посмотрел на карту диска
act-image-run = Разглядываю картинку
act-image-done = Разглядел картинку
act-apps-run = Сверяюсь со списком программ
act-apps-done = Сверился со списком программ
act-web-search-run = Ищу в интернете: «{ $query }»
act-web-search-done = Поискал в интернете: «{ $query }»
act-web-read-run = Читаю страницу { $host }
act-web-read-done = Прочитал страницу { $host }
act-flag-run = Отмечаю: { $title }
act-flag-done = Отметил: { $title }
act-unflag-run = Снимаю отметку: { $title }
act-unflag-done = Снял отметку: { $title }
act-highlight-run = Подсвечиваю { $path }
act-highlight-done = Подсветил { $path }
act-summary-run = Пишу сводку
act-summary-done = Написал сводку
act-tip-run = Готовлю подсказку
act-tip-done = Оставил подсказку
act-clear-run = Убираю свои отметки
act-clear-done = Убрал свои отметки
act-skill-run = Открываю инструкцию по анализу диска
act-skill-done = Открыл инструкцию по анализу диска
act-read-run = Читаю файл
act-read-done = Прочитал файл
act-other-run = Работаю…
act-other-done = Выполнил { $name }
act-failed = Не вышло: { $action }
act-thinking-run = Обдумываю…
act-thinking-done = Обдумал задачу
act-count = { $n ->
    [one] { $n } действие
    [few] { $n } действия
   *[many] { $n } действий
}

## Готовые группы (detect)

detect-build-title = Результаты сборки
detect-build-consequence = соберутся заново при следующей сборке проекта; первая сборка будет дольше
detect-deps-title = Зависимости проектов (node_modules, venv)
detect-deps-consequence = восстанавливаются через npm install или pip install в проекте
detect-pkg-cache-title = Кэши менеджеров пакетов
detect-pkg-cache-consequence = пакеты скачаются заново, когда понадобятся
detect-app-cache-title = Кэши браузеров и программ
detect-app-cache-consequence = программы создадут их заново; сначала закройте программу
detect-temp-title = Временные файлы
detect-temp-consequence = ничего; занятые файлы система пропустит
detect-logs-title = Журналы
detect-logs-consequence = нужны только для поиска неполадок
detect-dumps-title = Дампы сбоев
detect-dumps-consequence = нужны только разработчикам для разбора старых сбоев
detect-old-downloads-title = Старые установщики и образы в «Загрузках»
detect-old-downloads-consequence = для переустановки скачаете заново
detect-big-old-title = Большие файлы, которые не трогали больше года
detect-big-old-consequence = зависит от файла: проверьте каждый
detect-extra-copies-title = Большие файлы, похожие на лишние копии
detect-extra-copies-consequence = по одной копии останется; сравнивались только имя и размер, поэтому перед удалением откройте файл
detect-last-copies-consequence = для части из них Heft не нашёл копии, которая останется; сравнивались только имя и размер, поэтому перед удалением проверьте, что копия у вас есть
detect-old-archives-title = Старые архивы в «Загрузках»
detect-old-archives-consequence = там может быть единственная копия фото, резервных данных или работы: сначала загляните внутрь
detect-win-update-title = Скачанные обновления Windows
detect-win-update-consequence = нужные обновления Windows скачает заново
detect-recycle-title = Корзина
detect-recycle-title-mac = Корзина
detect-recycle-consequence = удалённые файлы уже не восстановить
detect-system-files-title = Файлы гибернации и подкачки
detect-system-files-consequence = ими управляет система; уменьшайте их в настройках системы, не удаляйте
detect-models-title = Веса ИИ-моделей
detect-models-consequence = модели придётся скачать заново (часто это много гигабайт)
detect-vm-title = Виртуальные машины и диски Docker
detect-vm-consequence = всё внутри виртуальной машины или контейнера пропадёт
detect-games-title = Библиотеки игр
detect-games-consequence = игры придётся скачать заново; удаляйте их через лаунчер
detect-old-system-title = Предыдущая установка Windows
detect-old-system-consequence = откатиться к прежней Windows будет нельзя; удаляйте через «Очистку диска»
detect-backups-title = Резервные копии устройств
detect-backups-consequence = копия пропадёт; оставьте самую свежую
detect-other-title = Прочее

## Выдуманные находки для снимков (HEFT_AI_DEMO)

demo-rust-title = Сборки Rust
demo-rust-reason = Скомпилированные файлы проектов на Rust (папки target рядом с Cargo.toml). Cargo пишет их при каждой сборке и всегда может создать заново; инкрементальные кэши за месяцы разрастаются без предела.
demo-rust-consequence = соберутся при следующем cargo build, один раз это займёт больше времени
demo-tools-title = Кэши инструментов
demo-tools-reason = Кэши Python, запускалок тестов и сборщиков веб-проектов. Каждый инструмент заполнит их снова при следующем запуске.
demo-tools-consequence = первый запуск каждого инструмента будет чуть медленнее
demo-node-title = Зависимости Node.js
demo-node-reason = Установленные npm-пакеты проектов на JavaScript. npm install восстановит их по package-lock.json, но старый проект может уже не установиться без ошибок.
demo-node-consequence = перед работой с проектом запустите в нём npm install
demo-venv-title = Виртуальные окружения Python
demo-venv-reason = Отдельные установки Python с пакетами проекта. Создаются заново по requirements или pyproject, но всё придётся скачать.
demo-venv-consequence = создайте заново через uv sync или pip install -r requirements.txt
demo-dist-title = Сборки и выпуски проектов
demo-dist-reason = Папки, где обычно лежат сгенерированные файлы, но иногда и единственная копия собранного выпуска. Загляните внутрь, прежде чем удалять.
demo-dist-consequence = соберутся заново сборкой проекта, если он ещё собирается
demo-git-title = История Git
demo-git-reason = Полная история каждого репозитория. Без неё пропадут все коммиты, которые никуда не отправлены.
demo-summary-share = { $name }: { $share } этой папки
demo-summary-build = { $n ->
    [one] Сборки и зависимости { $n } проекта, разбросанные по многим папкам
    [few] Сборки и зависимости { $n } проектов, разбросанные по многим папкам
   *[many] Сборки и зависимости { $n } проектов, разбросанные по многим папкам
}
demo-largest-label = самый большой файл
demo-largest-note = Самый большой файл в этом сканировании.
demo-tip-first = { $title }: { $size }. Освободить место поможет cargo clean в каждом проекте.
demo-tip-sort = Переключитесь на «На диске», чтобы увидеть, что на самом деле занимает место.
demo-status = проверяю кэши в AppData

## Через что работает помощник (настройки), агенты и другие API
settings-via = Через что работает помощник
settings-via-auto = Автоматически
settings-via-auto-hint = Если здесь сохранён ключ, работает он; без ключа Claude Code или Codex, если установлен и выполнен вход.
settings-via-key = Ключ API
settings-via-detecting = ищем…
settings-via-missing = не установлен
settings-via-signed-out = вход не выполнен
settings-agent-model = Модель
settings-agent-default = по умолчанию агента
settings-recommended = рекомендуем
settings-agent-other = Другая модель (Enter, чтобы выбрать)
settings-agent-note = Работает по вашей подписке { $agent } и её лимитам. Heft даёт ему только свои инструменты и поиск в интернете: без команд, без доступа к файлам, ничего не удаляет.
settings-provider = Провайдер
settings-provider-custom = Совместимый с OpenAI
settings-api-base = Адрес (base URL), Enter — сохранить
settings-api-base-bad = Этот адрес не подходит. Начните его с https://. Адрес с http:// работает только для этого компьютера и вашей локальной сети.
settings-api-base-missing = Сначала введите адрес сервера, например http://localhost:11434/v1.
settings-api-model = Модель, Enter — сохранить
settings-api-key = Ключ { $provider }
settings-api-key-store-win = Хранится зашифрованным для этого пользователя Windows (DPAPI); больше не показывается и уходит только в { $provider }.
settings-api-key-store-mac = Хранится в Связке ключей macOS; больше не показывается и уходит только в { $provider }.
settings-api-key-store-other = Хранится в папке данных Heft этого пользователя; уходит только в { $provider }.
settings-api-key-checking = Проверяем ключ в { $provider }…
settings-api-key-rejected = { $provider } не принял этот ключ. Удалите его и вставьте правильный.
settings-api-key-offline = Не удалось связаться с { $provider } для проверки; ключ сохранён.
settings-api-key-get = Получить ключ { $provider }
err-nokey-agents = Или установите Claude Code или Codex и войдите в него: помощник будет работать через него без ключа.
settings-via-unsupported = не поддерживается
agent-unsupported = Эта установка { $agent } не поддерживается: Heft не может её ограничить. Обновите её или выберите другой вариант в настройках помощника.
settings-models-refresh = Обновить список
settings-models-refreshing = обновляем список…
settings-models-more = Ещё моделей: { $n }. Найдите ниже (Enter, чтобы выбрать)
settings-model-use = Использовать «{ $name }»

# Диски на начальном экране и открытие папки
drive-reading = Читаем…
drive-unavailable = Сейчас недоступен
opening-folder = Открываем { $path }…
elev-failed = Не удалось получить права администратора. Попробуйте ещё раз
elev-restart = Перезапустите Heft, чтобы закончить обновление, и попробуйте снова
item-gone = Этого больше нет на диске. Строка убрана из списка
remove-admin-title = Нужны права администратора
remove-admin-trash = Без прав администратора Windows не даёт это удалить. Переместить в корзину от имени администратора?
remove-admin-delete = Без прав администратора Windows не даёт это удалить. Удалить навсегда от имени администратора? Это нельзя отменить.
remove-admin-ok = Удалить с правами администратора
remove-other-disk = Не удалено: эта папка ведёт на другой диск или в системную папку, и всё, что там лежит, пропало бы. Heft не считал её содержимое
refused-bin-name = Windows не может положить это в корзину из-за имени: своего или одной из папок, где оно лежит. Чтобы удалить, нажмите правой кнопкой и выберите «Удалить навсегда»
refused-shell-name = Windows не может это открыть: имя или одна из папок на пути к нему кончается точкой или пробелом либо занята системой
refused-unclear-name = в имени есть символы, с которыми Windows не справляется, или его не отличить от соседнего. Ничего не изменено
refused-mount = внутри этой папки подключён другой диск: { $path }. Сначала отключите его, иначе всё на нём будет удалено
# macOS: { $error } — сообщение самой системы
refused-mac-trash = { $error } Если macOS не даёт Heft это удалить, переместите в корзину через Finder
err-setup-title = Помощник не может начать
err-setup-settings = Открыть настройки
agent-missing = { $agent } не найден на этом компьютере. Установите его и войдите в него, потом повторите, или выберите другой вариант в настройках.
agent-signed-out = В { $agent } не выполнен вход. Откройте { $agent } и войдите, потом повторите, или выберите другой вариант в настройках.

## Удаление и папка, диск которой отключён
snapshot-lost = папка недоступна
snapshot-lost-tip = Папку не удалось прочитать: возможно, её диск отключён. Подключите его и нажмите F5, а пока показано прошлое сканирование.
remove-size-folder = { $n ->
    [one] { $size } на диске, { $n } файл
    [few] { $size } на диске, { $n } файла
   *[many] { $size } на диске, { $n } файлов
}
remove-warn-system = Эта папка нужна системе и вашим программам. Без неё они могут перестать работать.
remove-warn-system-file = Этим файлом управляет сама система. Не удаляйте его вручную.
remove-warn-git = Здесь хранится история проекта. Всё, что не выгружено в другое место, пропадёт.
remove-warn-browser = Здесь закладки, пароли, история и входы на сайты вашего браузера.
remove-warn-installer = Это нужно установленным программам, чтобы чинить, обновлять и удалять их.
remove-warn-keep = Heft советует оставить эту папку: она ещё нужна.
remove-binned = В корзину перемещено: { $size }. Место освободится, когда вы очистите корзину.
remove-binned-mac = В корзину перемещено: { $size }. Место освободится, когда вы очистите корзину.
remove-bin-open = Открыть корзину
remove-bin-open-mac = Открыть корзину
remove-bin-refuse = Это уже в корзине. Очистите её, чтобы освободить место.
remove-bin-refuse-mac = Это уже в корзине. Очистите её, чтобы освободить место.
ai-bin-hint = Очистите корзину, чтобы освободить это место.
ai-bin-hint-mac = Очистите корзину, чтобы освободить это место.
remove-failed = Не удалено: { $n } из { $total }
remove-partial = часть файлов уже могла удалиться ({ $error }). Пересканируйте, чтобы увидеть, что осталось.
remove-at-least = не меньше { $size }
remove-uncounted-warning = Heft посчитал здесь не всё: удалится больше, чем показано.
refused-protected = это целый диск либо папка, где лежат Windows, установленные программы или профили пользователей. С правами администратора Heft такое не удаляет. Ничего не изменено
remove-admin-needed = Для удаления нужны права администратора, элементов: { $n }
remove-admin-continue = Продолжить…
remove-failed-internal = внутренняя ошибка
ai-removing = Удаляется { $n } из { $total }…
close-removing = { $n ->
    [one] Ещё удаляется { $n } объект. Heft закроется, когда закончит. Закройте ещё раз, чтобы закрыть сразу.
    [few] Ещё удаляются { $n } объекта. Heft закроется, когда закончит. Закройте ещё раз, чтобы закрыть сразу.
   *[many] Ещё удаляется { $n } объектов. Heft закроется, когда закончит. Закройте ещё раз, чтобы закрыть сразу.
}
restart-removing = { $n ->
    [one] Ещё удаляется { $n } объект. Heft перезапустится, когда закончит.
    [few] Ещё удаляются { $n } объекта. Heft перезапустится, когда закончит.
   *[many] Ещё удаляется { $n } объектов. Heft перезапустится, когда закончит.
}
