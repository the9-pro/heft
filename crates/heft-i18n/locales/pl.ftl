### Heft — polski. Klucze i komentarze do nich: en.ftl.
### Format: Fluent (https://projectfluent.org). How to translate: docs/TRANSLATING.md.
### { $name } is a placeholder: keep it as is, move it where your language needs it.
### Plurals: { $n -> [one] … *[other] … } with your language's CLDR forms; tools/check-locales says which.

## Numbers, sizes, dates

# Size units (binary: 1 KB = 1024 B). Short, as in file managers.
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB
# Toolbar button: pick the unit for each value by itself.
unit-auto = Auto
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }.{ $m }.{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}s
# How long ago something happened.
ago-now = przed chwilą
ago-min = { $n }{" "}min temu
ago-hours = { $n }{" "}godz. temu
ago-days = { $n ->
    [one] { $n } dzień temu
    [few] { $n } dni temu
    [many] { $n } dni temu
   *[other] { $n } dnia temu
}

## Common words

# Button in confirmation dialogs.
cancel = Anuluj
# Tooltip of an × button that closes a panel.
close = Zamknij
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Pokaż w Eksploratorze plików
reveal-finder = Pokaż w Finderze

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Dyski
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Wybierz folder…
toolbar-scan-parent = Skanuj folder nadrzędny
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Zatrzymaj
toolbar-rescan = Skanuj ponownie
toolbar-show-files = Pokaż pliki w drzewie
toolbar-treemap = Mapa
toolbar-findings-only = Pokaż tylko zalecenia asystenta
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Administrator
toolbar-admin-waiting = Oczekiwanie na zatwierdzenie…
toolbar-admin-tip = Odczytaj chronione foldery bez ponownego uruchamiania
search-placeholder = Szukaj nazw

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Rozmiar
# Space the files really take on the disk (clusters), not their length.
mode-allocated = Na dysku
mode-files = Pliki
mode-percent = Procent

# Tabs above the table.
tab-tree = Drzewo
tab-top-files = Największe pliki
tab-extensions = Rozszerzenia

## Table columns (narrow: about 12 characters)

col-name = Nazwa
col-size = Rozmiar
col-allocated = Na dysku
col-files = Pliki
col-folders = Foldery
# Share of the parent folder, drawn as a bar.
col-percent = % folderu
col-modified = Zmieniono
col-path = Ścieżka
col-extension = Rozszerzenie

table-scanning = Skanowanie…
table-unreadable = Nie można odczytać tego folderu
table-unreadable-hint = Spróbuj ponownie jako administrator
table-no-match = Brak wyników wyszukiwania
table-empty = Ten folder jest pusty
# Next to a row while it is being moved to the trash or deleted.
table-deleting = usuwanie…
panel-after-scan = Dostępne po zakończeniu skanowania
panel-empty = Nie ma tu nic do pokazania

## File types (legend of the map, the Extensions tab)

type-video = Wideo
type-audio = Dźwięk
type-images = Obrazy
type-archives = Archiwa
type-documents = Dokumenty
type-code = Kod i tekst
type-programs = Programy
type-data = Bazy danych i dyski
type-models = Modele AI
type-system = System
type-other = Inne

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Wyróżnij
map-folder = Folder
# A block that joins many small files and folders.
map-small-items = Drobne elementy
map-items = { $n ->
    [one] { $n } element
    [few] { $n } elementy
    [many] { $n } elementów
   *[other] { $n } elementu
}
# $share is a percentage like "12.5 %".
map-share = { $share } mapy

## Status bar

status-scanning = Skanowanie
status-stopped = Zatrzymano
status-done = Gotowe
# Short labels before numbers: "Files 682,904".
status-files = Pliki
status-folders = Foldery
status-size = Rozmiar
status-allocated = Na dysku
status-time = Czas
# Scan speed.
status-rate = { $n } plików/s
elev-waiting = Oczekiwanie na zatwierdzenie uprawnień administratora…
elev-queued = Chronione foldery zostaną odczytane po zakończeniu skanowania
elev-reading = Odczytywanie chronionych folderów…
elev-done = Chronione foldery odczytane
elev-declined = Odmówiono dostępu administratora
# Folders the scan was not allowed to read.
denied-count = { $n } bez dostępu
denied-hint-mac = Zezwól na pełny dostęp do dysku w Ustawieniach systemowych › Prywatność i ochrona, a potem kliknij, aby ponownie odczytać te foldery
denied-hint-reread = Kliknij, aby ponownie odczytać te foldery
denied-hint-admin = Kliknij, aby odczytać je jako administrator, bez ponownego uruchamiania
# Free space of a disk: "120 GB free of 1 TB".
free-of = wolne: { $free } z { $total }

## Start screen

start-title = Co zajmuje miejsce?
start-subtitle = Wybierz dysk lub folder albo przeciągnij folder tutaj
start-volumes = Dyski
start-recent = Ostatnie foldery

## Context menu of a row

menu-open = Otwórz
menu-copy-path = Kopiuj ścieżkę
menu-scan-folder = Skanuj ten folder
menu-ask-ai = Zapytaj asystenta o ten folder
menu-trash = Przenieś do Kosza
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Przenieś do Kosza
menu-delete = Usuń trwale

## Removing files

remove-trash-title = Przenieść do Kosza?
remove-trash-title-mac = Przenieść do Kosza?
remove-delete-title = Usunąć trwale?
# Dialog buttons.
remove-trash-ok = Przenieś do Kosza
remove-trash-ok-mac = Przenieś do Kosza
remove-delete-ok = Usuń
remove-cannot-undo = Tej operacji nie można cofnąć.
remove-self-warning = Wśród nich jest sam Heft. Po usunięciu przestanie działać.
remove-nothing = Nie ma czego usuwać: tych ścieżek nie ma już w wynikach skanowania
remove-items = { $n ->
    [one] { $n } element
    [few] { $n } elementy
    [many] { $n } elementów
   *[other] { $n } elementu
}
# A notification; $error is the system's message, usually in English.
op-failed = Nie udało się: { $error }
internal-error = Błąd wewnętrzny: { $error }. Heft działa dalej, szczegóły w { $log }

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Migawka · { $age }
snapshot-updating = odświeżanie…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Pokazano migawkę z { $when }.
snapshot-refreshing = Nowe skanowanie działa w tle i zastąpi ją po zakończeniu.
snapshot-rescan = Przeskanuj ponownie, aby ją odświeżyć.
snapshot-offer = Zawartość dysku zmieniła się w folderach z analizy. Zaktualizować analizę?
# Button.
snapshot-offer-update = Aktualizuj

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Kompilacja { $build } · Informacje i aktualizacje
version-new-tip = Dostępna nowa wersja: { $version }
# Small button in the title bar.
version-restart = Dostępna nowa wersja: uruchom ponownie

## About and updates (the window opened by a click on the version)

upd-stable = Stabilna
upd-dev-build = Wersja deweloperska
# $kind is upd-stable or upd-dev-build.
upd-current = Aktualna wersja { $version } · { $kind }
upd-checking = Sprawdzanie aktualizacji…
upd-not-checked = Jeszcze nie sprawdzano
# $ago is one of the ago-… texts.
upd-last-checked = Ostatnie sprawdzenie: { $ago }
upd-check-now = Sprawdź teraz
upd-up-to-date = Masz najnowszą wersję Heft.
# $error explains why, often in English (network messages).
upd-check-failed = Nie udało się sprawdzić aktualizacji: { $error }
upd-new-version = Dostępna nowa wersja: { $version }
# $done and $total are sizes.
upd-downloading = Pobieranie i sprawdzanie podpisu… { $done } / { $total }
upd-installed = Zainstalowano wersję { $version }
upd-restart-hint = Uruchom Heft ponownie, aby jej użyć. Otworzy się ten sam folder.
upd-restart = Uruchom ponownie
upd-failed = Nie zainstalowano aktualizacji
upd-release-page = Strona wydania
# Button: download and install the new version.
upd-install = Aktualizuj
upd-no-install-build = Uruchomiono z folderu kompilacji: pobierz wydanie ręcznie.
upd-no-install-readonly = Folder programu jest chroniony przed zapisem: pobierz wydanie ręcznie.
upd-no-install-bundle = Uruchomiono poza Heft.app: pobierz wydanie ręcznie.
upd-no-install = Pobierz wydanie ręcznie.
upd-download = Pobierz
upd-whats-new = Co nowego w Heft { $version }
# Small labels above version numbers.
upd-current-label = Aktualna wersja
upd-new-label = Nowa wersja
upd-no-notes = Brak informacji o wydaniu.
upd-skip = Pomiń tę wersję
upd-skipped = Pominięto: ta wersja nie będzie już oznaczana kropką
upd-auto = Sprawdzaj aktualizacje automatycznie
upd-build = Kompilacja { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = nieprawidłowy klucz publiczny: { $error }
upd-err-signature = nieprawidłowy podpis: { $error }
upd-err-signature-text = nieprawidłowy podpis: to nie jest tekst
upd-err-verify = podpis się nie zgadza: { $error }
upd-err-manifest = nieprawidłowy opis wydania: { $error }
upd-err-manifest-other = opis wydania jest podpisany dla innego pliku
upd-err-address = nieoczekiwany adres pobierania { $url }
upd-err-file-other = plik jest podpisany jako inny plik
upd-err-too-large = plik jest większy, niż wynika z opisu wydania
upd-err-size = pobrano { $got } bajtów, oczekiwano { $want }
upd-err-checksum = suma kontrolna SHA-256 się nie zgadza
upd-err-no-build = to wydanie nie ma wersji dla tego komputera
upd-err-move-old = nie udało się odłożyć na bok działającej kopii: { $error }
upd-err-move-new = nie udało się wstawić nowej wersji w jej miejsce: { $error }
upd-err-archive = pobrane archiwum nie zawiera Heft.app
# The interface language picker.
lang-label = Język
# First item of the list: follow the system. $name is that language's own name.
lang-system = Jak w systemie ({ $name })
mcp-connect-title = Połącz z agentem AI
mcp-connect-hint = Pozwala Claude Code, Codex i innym agentom czytać skany Heft. Skopiuj tekst konfiguracji i wklej go do swojego agenta.
mcp-connect-copy = Kopiuj tekst konfiguracji
mcp-connect-copied = Skopiowano. Wklej do czatu agenta: sam połączy się z Heft.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Bezpieczne
verdict-probably-safe = Raczej bezpieczne
# Needs the person to look before deciding.
verdict-review = Sprawdź
verdict-keep = Zostaw
# Heading of the group of findings shown only to explain them.
ai-group-keep = Zostaw bez zmian

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · błąd
ai-chip-freeable = AI · { $size }
ai-offline-tip = Asystent jest niedostępny. Kliknij, aby otworzyć panel zaleceń
# Title of the panel with the assistant's findings.
ai-insights = Zalecenia
ai-chat = Czat
ai-thinking = Myślę
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } krok
    [few] { $n } kroki
    [many] { $n } kroków
   *[other] { $n } kroku
}
ai-stop = Zatrzymaj
ai-can-free = Można zwolnić
ai-nothing-yet = Nic jeszcze nie oznaczono. Asystent przegląda to skanowanie i podpowiada, co można bezpiecznie usunąć; sam niczego nie usuwa.
# Main button: the standard analysis.
ai-analyze = Przeanalizuj ten dysk
# Under the big number of what can be freed.
ai-safe-and-probably = bezpieczne i raczej bezpieczne
ai-what-takes = Co zajmuje miejsce
ai-selected = { $n ->
    [one] Zaznaczono: { $n }
    [few] Zaznaczono: { $n }
    [many] Zaznaczono: { $n }
   *[other] Zaznaczono: { $n }
}
ai-trash-selected = Przenieś do Kosza…
ai-trash-selected-mac = Przenieś do Kosza…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } folder
    [few] { $n } foldery
    [many] { $n } folderów
   *[other] { $n } folderu
}
ai-card-after = po usunięciu:
ai-card-more = { $n ->
    [one] + { $n } mniejszy
    [few] + { $n } mniejsze
    [many] + { $n } mniejszych
   *[other] + { $n } mniejszego
}
ai-card-show = Pokaż
ai-card-ask = Zapytaj asystenta
ai-card-hide = Ukryj
# Status texts.
ai-status-offline = asystent jest niedostępny
ai-status-starting = uruchamianie asystenta
ai-status-nokey = dodaj klucz API DeepSeek w ustawieniach asystenta
ai-status-failed = nie udało się uzyskać odpowiedzi

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Co mogę usunąć?
ask-space = Co zajmuje najwięcej miejsca?
ask-what-folder = Co to za folder?
ask-folder = Co to za folder i czy można coś z niego usunąć?
# $title is the name of a finding.
ask-group = Powiedz więcej o grupie „{ $title }”: co w niej jest i co się stanie po usunięciu?

## The assistant: chat

chat-placeholder = Zapytaj asystenta…
chat-placeholder-queue = Pisz dalej: wiadomość wyśle się po odpowiedzi…
chat-untitled = Czat bez nazwy
chat-new = Nowy czat
chat-settings = Ustawienia asystenta
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Ustawienia asystenta · pamięć { $pct }%
chat-jump-latest = Do najnowszych
chat-opening = Otwieranie czatu…
chat-intro-title = W czym mogę pomóc?
chat-intro-body = Asystent widzi to skanowanie: rozmiary folderów, typy i wiek plików. Tylko podpowiada; usuwasz zawsze samodzielnie.
chat-queue-held = W kolejce, niewysłane: odpowiedź została zatrzymana
chat-queue-waiting = W kolejce: wyśle się po odpowiedzi
chat-send = Wyślij
# Small button: put the queued message into the running answer.
chat-queue-now = Teraz
chat-queue-now-tip = Dodaj do bieżącej odpowiedzi
chat-send-tip = Wyślij (Enter); Shift+Enter: nowy wiersz
chat-copied = Skopiowano
chat-stopped = Zatrzymano
chat-compacting = Skracanie pamięci rozmowy…
chat-compacted = Pamięć rozmowy skrócona
chat-compact-failed = Nie udało się skrócić pamięci rozmowy
# Labels in the developer details of a tool call.
chat-tool = Narzędzie
chat-request = Żądanie
chat-result = Wynik
chat-no-result = (brak wyniku)
chat-running = w toku…
# Error cards in the chat.
err-nokey-title = Asystent potrzebuje klucza DeepSeek
err-nokey-body = Wklej klucz w ustawieniach asystenta; jest przechowywany w postaci zaszyfrowanej dla tego użytkownika.
err-nokey-action = Dodaj klucz
err-network-title = Brak połączenia z DeepSeek
err-network-body = Nie udało się wysłać żądania. Sprawdź połączenie i spróbuj ponownie.
err-other-title = Coś poszło nie tak
err-other-body = Asystent nie dokończył tej odpowiedzi.
err-retry = Spróbuj ponownie
err-details = Szczegóły dla programistów
err-hide-details = Ukryj szczegóły

## The assistant: list of chats and settings

chats-title = Czaty
chats-removed = Czat usunięty z listy
chats-undo = Cofnij
chats-empty = Nie ma jeszcze czatów
chats-busy = Inne czaty otworzą się po zakończeniu odpowiedzi
settings-key = Klucz DeepSeek
settings-key-store-win = Przechowywany w postaci zaszyfrowanej dla tego użytkownika Windows (DPAPI); nigdy nie jest ponownie wyświetlany ani wysyłany nigdzie poza DeepSeek.
settings-key-store-mac = Przechowywany w Pęku kluczy macOS; nigdy nie jest ponownie wyświetlany ani wysyłany nigdzie poza DeepSeek.
settings-key-store-other = Przechowywany w folderze danych Heft dla tego użytkownika; nigdy nie jest wysyłany nigdzie poza DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Klucz zapisany
settings-key-remove = Usuń klucz
settings-key-save = Zapisz
settings-starting = Asystent się uruchamia…
settings-key-checking = Sprawdzanie klucza w DeepSeek…
settings-key-ok = Klucz działa.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = Klucz działa. Saldo: { $balance }
settings-key-rejected = DeepSeek nie przyjął tego klucza. Usuń go i wklej właściwy.
settings-key-offline = Nie udało się połączyć z DeepSeek, aby sprawdzić klucz; został zapisany.
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Uzyskaj klucz na platform.deepseek.com
settings-model = Model
# How long the model thinks before answering.
settings-reasoning = Rozumowanie
effort-default = Domyślne
effort-off = Wył.
effort-low = Niskie
effort-high = Wysokie
effort-max = Maks.
settings-actions = Działania
settings-details = Zawsze pokazuj szczegóły (żądania i wyniki)
settings-memory = Pamięć
# $pct is a whole number of percent.
settings-memory-used = Ten czat zajmuje { $pct }%
settings-memory-hint = Gdy pamięć się zapełni, asystent sam skróci rozmowę.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Przeglądam dysk jako całość
act-overview-done = Przejrzano dysk jako całość
act-list-run = Zaglądam do { $path }
act-list-done = Zajrzano do { $path }
act-describe-run = Badam { $path }
act-describe-done = Zbadano { $path }
act-find-run = Szukam: { $what }
act-find-done = Wyszukano: { $what }
act-find-files-run = Szukam plików
act-find-files-done = Wyszukano pliki
act-detect-run = Sprawdzam pamięci podręczne, kompilacje i pliki tymczasowe
act-detect-done = Sprawdzono pamięci podręczne, kompilacje i pliki tymczasowe
act-query-run = Liczę na podstawie skanowania
act-query-done = Policzono na podstawie skanowania
act-look-run = Oglądam mapę { $path }
act-look-done = Obejrzano mapę { $path }
act-look-disk-run = Oglądam mapę dysku
act-look-disk-done = Obejrzano mapę dysku
act-image-run = Oglądam obraz
act-image-done = Obejrzano obraz
act-apps-run = Sprawdzam zainstalowane programy
act-apps-done = Sprawdzono zainstalowane programy
act-web-search-run = Szukam w internecie: „{ $query }”
act-web-search-done = Przeszukano internet: „{ $query }”
act-web-read-run = Czytam { $host }
act-web-read-done = Przeczytano { $host }
act-flag-run = Oznaczam: { $title }
act-flag-done = Oznaczono: { $title }
act-unflag-run = Zdejmuję oznaczenie: { $title }
act-unflag-done = Zdjęto oznaczenie: { $title }
act-highlight-run = Wyróżniam { $path }
act-highlight-done = Wyróżniono { $path }
act-summary-run = Piszę podsumowanie
act-summary-done = Napisano podsumowanie
act-tip-run = Piszę wskazówkę
act-tip-done = Zostawiono wskazówkę
act-clear-run = Usuwam swoje oznaczenia
act-clear-done = Usunięto moje oznaczenia
act-skill-run = Otwieram poradnik analizy dysku
act-skill-done = Otwarto poradnik analizy dysku
act-read-run = Czytam plik
act-read-done = Przeczytano plik
# $name is a tool's technical name.
act-other-run = Pracuję…
act-other-done = Uruchomiono { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Nie udało się: { $action }
act-thinking-run = Myślę…
act-thinking-done = Przemyślano
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } działanie
    [few] { $n } działania
    [many] { $n } działań
   *[other] { $n } działania
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Pliki wynikowe kompilacji
detect-build-consequence = zostaną odtworzone przy następnej kompilacji projektu; pierwsza będzie wolniejsza
detect-deps-title = Zależności projektów (node_modules, venv)
detect-deps-consequence = przywróci je npm install lub pip install w danym projekcie
detect-pkg-cache-title = Pamięci podręczne menedżerów pakietów
detect-pkg-cache-consequence = pakiety zostaną pobrane ponownie, gdy będą potrzebne
detect-app-cache-title = Pamięci podręczne przeglądarek i aplikacji
detect-app-cache-consequence = aplikacje utworzą je na nowo; najpierw zamknij aplikację
detect-temp-title = Pliki tymczasowe
detect-temp-consequence = nic się nie stanie; pliki w użyciu zostaną pominięte
detect-logs-title = Pliki dzienników
detect-logs-consequence = potrzebne tylko przy diagnozowaniu problemów
detect-dumps-title = Zrzuty awaryjne
detect-dumps-consequence = potrzebują ich tylko programiści analizujący dawne awarie
detect-old-downloads-title = Stare instalatory i obrazy dysków w folderze Pobrane
detect-old-downloads-consequence = pobierz ponownie, jeśli trzeba będzie zainstalować od nowa
detect-big-old-title = Duże pliki nieużywane od ponad roku
detect-big-old-consequence = zależy od pliku: sprawdź każdy z nich
detect-duplicates-title = Duże pliki, które wyglądają na duplikaty
detect-duplicates-consequence = ta sama nazwa i rozmiar w różnych folderach; zostaw jedną kopię (zawartość nie była porównywana)
detect-recycle-title = Kosz
detect-recycle-title-mac = Kosz
detect-recycle-consequence = usuniętych plików nie będzie można już przywrócić
detect-system-files-title = Pliki hibernacji i stronicowania
detect-system-files-consequence = zarządza nimi system; zmniejsz je w ustawieniach systemu, nigdy nie usuwaj
detect-models-title = Wagi modeli AI
detect-models-consequence = modele trzeba będzie pobrać ponownie (często wiele GB)
detect-vm-title = Maszyny wirtualne i dyski Dockera
detect-vm-consequence = wszystko, co jest wewnątrz maszyny wirtualnej lub kontenera, przepadnie
detect-games-title = Biblioteki gier
detect-games-consequence = gry trzeba będzie pobrać ponownie; odinstaluj je w launcherze
detect-old-system-title = Poprzednia instalacja systemu Windows
detect-old-system-consequence = nie będzie już można wrócić do poprzedniego systemu Windows; usuń ją za pomocą Oczyszczania dysku
detect-backups-title = Kopie zapasowe urządzeń
detect-backups-consequence = kopia zapasowa przepadnie; zostaw najnowszą
detect-other-title = Inne

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Pliki wynikowe kompilacji Rusta
demo-rust-reason = Skompilowane pliki projektów Rusta (foldery target obok Cargo.toml). Cargo zapisuje je przy każdej kompilacji i zawsze może je odtworzyć; pamięci podręczne kompilacji przyrostowej rosną bez ograniczeń przez miesiące.
demo-rust-consequence = zostaną odtworzone przy następnym cargo build, który raz potrwa dłużej
demo-tools-title = Pamięci podręczne narzędzi
demo-tools-reason = Pamięci podręczne Pythona, narzędzi do testów i budowania aplikacji webowych. Każde narzędzie wypełni je ponownie przy kolejnym uruchomieniu.
demo-tools-consequence = pierwsze uruchomienie każdego narzędzia będzie nieco wolniejsze
demo-node-title = Zależności Node.js
demo-node-reason = Zainstalowane pakiety npm projektów JavaScript. npm install przywraca je z package-lock.json, ale stary projekt może już nie zainstalować się poprawnie.
demo-node-consequence = uruchom npm install w projekcie, zanim znów zaczniesz w nim pracować
demo-venv-title = Wirtualne środowiska Pythona
demo-venv-reason = Oddzielne instalacje Pythona z pakietami projektu. Można je odtworzyć z requirements lub pyproject kosztem pobierania.
demo-venv-consequence = odtwórz poleceniem uv sync lub pip install -r requirements.txt
demo-dist-title = Pliki wynikowe kompilacji i wydań
demo-dist-reason = Foldery, które zwykle zawierają wygenerowane pliki, ale czasem przechowują jedyną kopię kompilacji wydania. Zajrzyj do środka przed usunięciem.
demo-dist-consequence = zostaną odtworzone przez kompilację projektu, o ile jeszcze się kompiluje
demo-git-title = Historia Gita
demo-git-reason = Pełna historia każdego repozytorium. Po jej usunięciu przepadają wszystkie zatwierdzenia, które nigdzie nie zostały wysłane.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } tego folderu
demo-summary-build = { $n ->
    [one] Pliki wynikowe kompilacji i zależności { $n } projektu, rozrzucone po wielu folderach
    [few] Pliki wynikowe kompilacji i zależności { $n } projektów, rozrzucone po wielu folderach
    [many] Pliki wynikowe kompilacji i zależności { $n } projektów, rozrzucone po wielu folderach
   *[other] Pliki wynikowe kompilacji i zależności { $n } projektu, rozrzucone po wielu folderach
}
demo-largest-label = największy plik
demo-largest-note = Największy pojedynczy plik w tym skanowaniu.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Uruchomienie cargo clean w każdym projekcie zwalnia to miejsce.
demo-tip-sort = Przełącz na „Na dysku”, aby zobaczyć, co naprawdę zajmuje dysk.
demo-status = sprawdzam pamięci podręczne w AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = Asystent działa przez
settings-via-auto = Automatycznie
settings-via-auto-hint = Zapisany tu klucz ma pierwszeństwo; bez klucza Claude Code lub Codex, jeśli są zainstalowane i zalogowane.
settings-via-key = Klucz API
settings-via-detecting = szukam…
settings-via-missing = nie zainstalowano
settings-via-signed-out = niezalogowany
settings-agent-model = Model
settings-agent-default = domyślny agenta
settings-recommended = zalecany
settings-agent-other = Inny model (Enter, aby użyć)
settings-agent-note = Działa w ramach Twojej subskrypcji { $agent } i jej limitów. Heft daje mu tylko własne narzędzia i wyszukiwanie w sieci: bez poleceń, bez plików, nic nie jest usuwane.
settings-provider = Dostawca
settings-provider-custom = Zgodny z OpenAI
settings-api-base = Adres (bazowy URL), Enter, aby zapisać
settings-api-model = Model, Enter, aby zapisać
settings-api-key = Klucz { $provider }
settings-api-key-store-win = Przechowywany w postaci zaszyfrowanej dla tego użytkownika Windows (DPAPI); nigdy nie jest ponownie wyświetlany ani wysyłany nigdzie poza { $provider }.
settings-api-key-store-mac = Przechowywany w Pęku kluczy macOS; nigdy nie jest ponownie wyświetlany ani wysyłany nigdzie poza { $provider }.
settings-api-key-store-other = Przechowywany w folderze danych Heft dla tego użytkownika; nigdy nie jest wysyłany nigdzie poza { $provider }.
settings-api-key-checking = Sprawdzanie klucza w { $provider }…
settings-api-key-rejected = { $provider } nie przyjął tego klucza. Usuń go i wklej właściwy.
settings-api-key-offline = Nie udało się połączyć z { $provider }, aby sprawdzić klucz; został zapisany.
settings-api-key-get = Uzyskaj klucz { $provider }
err-nokey-agents = Albo zainstaluj Claude Code lub Codex i zaloguj się: asystent użyje go bez klucza.
settings-via-unsupported = nieobsługiwane
agent-unsupported = Ta instalacja { $agent } nie jest obsługiwana: Heft nie może jej ograniczyć. Zaktualizuj ją lub wybierz inną opcję w ustawieniach asystenta.
settings-models-refresh = Odśwież listę
settings-models-refreshing = odświeżanie listy…
settings-models-more = Więcej modeli: { $n }. Znajdź poniżej (Enter, aby wybrać)
settings-model-use = Użyj „{ $name }”
