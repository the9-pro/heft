### Heft — Deutsch. Every other file has the same keys as en.ftl.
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
percent = { $value }{" "}%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }.{ $m }.{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date }, { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}s
# How long ago something happened.
ago-now = gerade eben
ago-min = vor { $n } Min.
ago-hours = vor { $n } Std.
ago-days = { $n ->
    [one] vor { $n } Tag
   *[other] vor { $n } Tagen
}

## Common words

# Button in confirmation dialogs.
cancel = Abbrechen
# Tooltip of an × button that closes a panel.
close = Schließen
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Im Explorer anzeigen
reveal-finder = Im Finder anzeigen

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Laufwerke
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Ordner auswählen …
toolbar-scan-parent = Übergeordneten Ordner scannen
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Stoppen
toolbar-rescan = Neu scannen
toolbar-show-files = Dateien in der Baumansicht anzeigen
toolbar-treemap = Treemap
toolbar-findings-only = Nur die Funde des Assistenten anzeigen
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Administrator
toolbar-admin-waiting = Warte auf Bestätigung …
toolbar-admin-tip = Geschützte Ordner lesen, ohne neu zu starten
search-placeholder = Namen durchsuchen

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Größe
# Space the files really take on the disk (clusters), not their length.
mode-allocated = Belegt
mode-files = Dateien

# Tabs above the table.
tab-tree = Baum
tab-top-files = Größte Dateien
tab-extensions = Endungen

## Table columns (narrow: about 12 characters)

col-name = Name
col-size = Größe
col-allocated = Belegt
col-files = Dateien
col-folders = Ordner
# Share of the parent folder, drawn as a bar.
col-percent = Anteil
col-percent-tip-size = Anteil am übergeordneten Ordner, nach Größe
col-percent-tip-allocated = Anteil am übergeordneten Ordner, nach belegtem Speicherplatz
col-percent-tip-files = Anteil am übergeordneten Ordner, nach Anzahl der Dateien
col-modified = Geändert
col-path = Pfad
col-extension = Endung

table-scanning = Wird gescannt …
table-unreadable = Dieser Ordner konnte nicht gelesen werden
table-unreadable-hint = Versuchen Sie es als Administrator erneut
table-unreadable-hint-mac = Erlauben Sie den vollständigen Festplattenzugriff unter Systemeinstellungen › Datenschutz & Sicherheit und scannen Sie dann erneut
table-no-match = Keine Treffer für die Suche
table-empty = Dieser Ordner ist leer
table-missing = Dieser Ordner wurde nicht gefunden
table-missing-hint = Er wurde vielleicht verschoben oder gelöscht, oder sein Laufwerk ist nicht verbunden
table-no-findings = Der Assistent hat hier nichts markiert
# Next to a row while it is being moved to the trash or deleted.
table-deleting = wird gelöscht …
table-shared-file = Diese Datei erscheint an mehreren Stellen des Laufwerks, ist aber nur einmal gespeichert. Ihre Größe wird nur an einer dieser Stellen mitgezählt.
panel-after-scan = Verfügbar, sobald der Scan abgeschlossen ist
panel-empty = Hier ist nichts anzuzeigen

## File types (legend of the map, the Extensions tab)

type-video = Videos
type-audio = Audio
type-images = Bilder
type-archives = Archive
type-documents = Dokumente
type-code = Code und Text
type-programs = Programme
type-data = Datenbanken und Abbilder
type-models = KI-Modelle
type-system = System
type-other = Sonstige

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Fokus
map-folder = Ordner
# A block that joins many small files and folders.
map-small-items = Kleine Elemente
map-items = { $n ->
    [one] { $n } Element
   *[other] { $n } Elemente
}
# $share is a percentage like "12.5 %".
map-share = { $share } der Karte

## Status bar

status-scanning = Scan läuft
status-stopped = Gestoppt
status-done = Fertig
# Short labels before numbers: "Files 682,904".
status-files = Dateien
status-folders = Ordner
status-size = Größe
status-allocated = Belegt
status-system-volumes = macOS selbst belegt weitere { $size } für Startdateien und Arbeitsspeicher. Speicher, den lokale Snapshots belegen, ist ebenfalls nicht mitgezählt.
status-time = Dauer
# Scan speed.
status-rate = { $n } Dateien/s
elev-waiting = Warten auf Administratorgenehmigung …
elev-queued = Geschützte Ordner werden nach dem Scan gelesen
elev-reading = Geschützte Ordner werden gelesen …
elev-done = Geschützte Ordner gelesen
elev-partial = Einige Ordner sind weiterhin geschützt
elev-declined = Administratorzugriff abgelehnt
# Folders the scan was not allowed to read.
denied-count = { $n } ohne Zugriff
denied-hint-mac = Festplattenvollzugriff in den Systemeinstellungen (Datenschutz & Sicherheit) erlauben, dann klicken, um diese Ordner erneut zu lesen
denied-hint-reread = Klicken, um diese Ordner erneut zu lesen
denied-hint-admin = Klicken, um sie als Administrator zu lesen, ohne neu zu starten
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } frei von { $total }

## Start screen

start-title = Was belegt den Platz?
start-subtitle = Wählen Sie ein Laufwerk oder einen Ordner aus, oder ziehen Sie einen Ordner hierher
start-volumes = Laufwerke
start-recent = Zuletzt verwendete Ordner

## Context menu of a row

menu-open = Öffnen
menu-copy-path = Pfad kopieren
menu-scan-folder = Diesen Ordner scannen
menu-ask-ai = Assistenten zu diesem Ordner fragen
menu-trash = In den Papierkorb legen
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = In den Papierkorb legen
menu-delete = Endgültig löschen

## Removing files

remove-trash-title = In den Papierkorb legen?
remove-trash-title-mac = In den Papierkorb legen?
remove-delete-title = Endgültig löschen?
# Dialog buttons.
remove-trash-ok = In den Papierkorb
remove-trash-ok-mac = In den Papierkorb
remove-delete-ok = Löschen
remove-cannot-undo = Das lässt sich nicht rückgängig machen.
remove-self-warning = Hier ist Heft selbst enthalten. Danach funktioniert Heft nicht mehr.
remove-shared-note = Einige dieser Dateien werden auch von anderen Ordnern aus verwendet, deshalb wird möglicherweise weniger Platz frei, als die Größe angibt.
remove-last-copy-warning = Soweit Heft erkennen kann, bleibt von den markierten Elementen keine Kopie übrig.
remove-nothing = Nichts zu entfernen: Diese Pfade sind nicht mehr im Scan enthalten
remove-items = { $n ->
    [one] { $n } Element
   *[other] { $n } Elemente
}
# A notification; $error is the system's message, usually in English.
op-failed = Vorgang fehlgeschlagen: { $error }
internal-error = Interner Fehler: { $error }. Heft läuft weiter, Details in { $log }
crash-closed = Heft musste wegen eines Fehlers beendet werden. Einzelheiten stehen in { $log }
crash-no-start = Heft konnte nicht gestartet werden: { $error }. Einzelheiten stehen in { $log }
crash-folder-left-out = Heft wurde wegen eines Fehlers bei der Anzeige von { $folder } beendet und ohne diesen Ordner neu gestartet. Einzelheiten stehen in { $log }
mac-menu-about = Über Heft
mac-menu-hide = Heft ausblenden
mac-menu-hide-others = Andere ausblenden
mac-menu-show-all = Alle einblenden
mac-menu-quit = Heft beenden
mac-menu-edit = Bearbeiten
mac-menu-undo = Widerrufen
mac-menu-redo = Wiederholen
mac-menu-cut = Ausschneiden
mac-menu-copy = Kopieren
mac-menu-paste = Einsetzen
mac-menu-select-all = Alles auswählen
mac-menu-window = Fenster
mac-menu-minimize = Im Dock ablegen
mac-menu-close = Fenster schließen

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Schnappschuss · { $age }
snapshot-updating = wird aktualisiert …
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Angezeigt wird der Schnappschuss vom { $when }.
snapshot-refreshing = Im Hintergrund läuft ein neuer Scan, der ihn nach Abschluss ersetzt.
snapshot-rescan = Neu scannen, um ihn zu aktualisieren.
snapshot-offer = Der Inhalt der analysierten Ordner hat sich geändert. Analyse aktualisieren?
# Button.
snapshot-offer-update = Aktualisieren

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Build { $build } · Info und Updates
version-new-tip = Neue Version verfügbar: { $version }
# Small button in the title bar.
version-restart = Neue Version verfügbar: Neu starten
version-restarting = Neustart …
version-restart-waiting = Heft startet neu, sobald das Entfernen abgeschlossen ist …
version-restart-failed = Die neue Version wurde nicht gestartet: { $error }. Dieses Fenster funktioniert weiter. Falls Heft beim nächsten Mal nicht startet, laden Sie es erneut von der Release-Seite herunter.

## About and updates (the window opened by a click on the version)

upd-stable = Stabil
upd-dev-build = Entwicklungs-Build
# $kind is upd-stable or upd-dev-build.
upd-current = Aktuelle Version { $version } · { $kind }
upd-checking = Suche nach Updates …
upd-not-checked = Noch nicht geprüft
# $ago is one of the ago-… texts.
upd-last-checked = Zuletzt geprüft: { $ago }
upd-check-now = Jetzt prüfen
upd-up-to-date = Heft ist auf dem neuesten Stand.
# $error explains why, often in English (network messages).
upd-check-failed = Die Suche nach Updates ist fehlgeschlagen: { $error }
upd-check-failing = Letzte erfolgreiche Suche nach Updates: { $ago }. Die letzte Suche ist fehlgeschlagen: { $error }
upd-new-version = Neue Version verfügbar: { $version }
# $done and $total are sizes.
upd-downloading = Download läuft, Signatur wird geprüft … { $done } / { $total }
upd-installed = Version { $version } installiert
upd-replaced = Eine neuere Version ist bereits installiert
upd-restart-hint = Starten Sie Heft neu, um die neue Version zu nutzen. Derselbe Ordner wird wieder geöffnet.
upd-restart = Neu starten
upd-failed = Das Update wurde nicht installiert
upd-release-page = Release-Seite
# Button: download and install the new version.
upd-install = Aktualisieren
upd-no-install-build = Aus einem Build-Ordner gestartet: Laden Sie die Version manuell herunter.
upd-no-install-readonly = Der Programmordner ist schreibgeschützt: Laden Sie die Version manuell herunter.
upd-no-install-bundle = Nicht aus Heft.app gestartet: Laden Sie die Version manuell herunter.
upd-no-install = Laden Sie die Version manuell herunter.
upd-download = Herunterladen
upd-whats-new = Neu in Heft { $version }
# Small labels above version numbers.
upd-current-label = Aktuelle Version
upd-new-label = Neue Version
upd-no-notes = Keine Versionshinweise.
upd-skip = Diese Version überspringen
upd-skipped = Übersprungen: Für diese Version erscheint kein Hinweis mehr
upd-auto = Automatisch nach Updates suchen
upd-build = Build { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = ungültiger öffentlicher Schlüssel: { $error }
upd-err-signature = ungültige Signatur: { $error }
upd-err-signature-text = ungültige Signatur: kein Text
upd-err-verify = Signaturprüfung fehlgeschlagen: { $error }
upd-err-manifest = ungültige Versionsbeschreibung: { $error }
upd-err-manifest-other = die Versionsbeschreibung ist für eine andere Datei signiert
upd-err-address = unerwartete Download-Adresse { $url }
upd-err-file-other = die Signatur gehört zu einer anderen Datei
upd-err-too-large = die Datei ist größer als in der Versionsbeschreibung angegeben
upd-err-size = { $got } Byte geladen, erwartet waren { $want }
upd-err-checksum = die SHA-256-Prüfsumme stimmt nicht überein
upd-err-no-build = diese Version enthält keinen Build für diesen Computer
upd-err-move-old = die laufende Kopie konnte nicht verschoben werden: { $error }
upd-err-move-new = die neue Version konnte nicht eingesetzt werden: { $error }
upd-err-archive = das heruntergeladene Archiv enthält keine Heft.app
# The interface language picker.
lang-label = Sprache
# First item of the list: follow the system. $name is that language's own name.
lang-system = System ({ $name })
mcp-connect-title = Mit Ihrem KI-Agenten verbinden
mcp-connect-hint = Claude Code, Codex und andere Agenten können so die Scans von Heft lesen. Kopieren Sie den Einrichtungstext und fügen Sie ihn in Ihren Agenten ein.
mcp-connect-copy = Einrichtungstext kopieren
mcp-connect-copied = Kopiert. Fügen Sie ihn in den Chat Ihres Agenten ein: Er verbindet sich dann selbst mit Heft.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Sicher
verdict-probably-safe = Wahrscheinlich sicher
# Needs the person to look before deciding.
verdict-review = Erst prüfen
verdict-keep = Behalten
# Heading of the group of findings shown only to explain them.
ai-group-keep = Unverändert lassen

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = KI
ai-chip-error = KI · Fehler
ai-chip-freeable = KI · { $size }
ai-offline-tip = Der Assistent ist nicht verfügbar. Klicken, um die Funde anzuzeigen
# Title of the panel with the assistant's findings.
ai-insights = Funde
ai-chat = Chat
ai-thinking = Denkt nach
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } Schritt
   *[other] { $n } Schritte
}
ai-stop = Stoppen
ai-can-free = Lässt sich freigeben
ai-nothing-yet = Noch ist nichts markiert. Der Assistent sieht sich diesen Scan an und schlägt vor, was sich gefahrlos entfernen lässt. Er löscht nie selbst etwas.
# Main button: the standard analysis.
ai-analyze = Dieses Laufwerk analysieren
ai-analyze-via = Arbeitet über { $via }. Die Namen der Ordner und Dateien, die es liest, werden dorthin gesendet.
# Under the big number of what can be freed.
ai-safe-and-probably = sicher und wahrscheinlich sicher
ai-what-takes = Was den Platz belegt
ai-selected = { $n ->
    [one] { $n } ausgewählt
   *[other] { $n } ausgewählt
}
ai-trash-selected = In den Papierkorb …
ai-trash-selected-mac = In den Papierkorb …
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } Ordner
   *[other] { $n } Ordner
}
ai-card-after = nach dem Entfernen:
ai-card-more = { $n ->
    [one] + { $n } kleinerer
   *[other] + { $n } kleinere
}
ai-card-read-more = Mehr
ai-card-less = Weniger
ai-card-show = Anzeigen
ai-card-ask = Assistenten fragen
ai-card-hide = Ausblenden
ai-group-hidden = Ausgeblendet
ai-card-restore = Wieder anzeigen
# Status texts.
ai-status-offline = der Assistent ist nicht verfügbar
ai-status-starting = der Assistent wird gestartet
ai-status-nokey = DeepSeek-API-Schlüssel in den Assistenten-Einstellungen hinzufügen
ai-status-nokey-api = Schlüssel für { $provider } in den Assistenten-Einstellungen hinzufügen
ai-waiting = Startet, sobald der Assistent bereit ist
ai-status-failed = die Antwort ist fehlgeschlagen

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Was kann ich löschen?
ask-space = Was belegt am meisten Platz?
ask-what-folder = Was ist das für ein Ordner?
ask-folder = Was ist das für ein Ordner, und lässt sich etwas davon entfernen?
# $title is the name of a finding.
ask-group = Was steckt in der Gruppe „{ $title }“, und was passiert, wenn ich sie entferne?

## The assistant: chat

chat-placeholder = Assistenten fragen …
chat-placeholder-queue = Weiterschreiben: wird nach der Antwort gesendet …
chat-untitled = Chat ohne Titel
chat-new = Neuer Chat
chat-settings = Assistenten-Einstellungen
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Assistenten-Einstellungen · Gedächtnis { $pct } %
chat-jump-latest = Zum Ende springen
chat-opening = Chat wird geöffnet …
chat-intro-title = Wie kann ich helfen?
chat-intro-body = Der Assistent sieht diesen Scan: Ordnergrößen, Dateitypen und Alter. Er gibt nur Empfehlungen; gelöscht wird nur auf Ihren Klick hin.
chat-queue-held = In der Warteschlange, nicht gesendet: Die Antwort wurde gestoppt
chat-queue-unsent = In der Warteschlange, noch nicht gesendet
chat-queue-waiting = In der Warteschlange: wird nach der Antwort gesendet
chat-send = Senden
# Small button: put the queued message into the running answer.
chat-queue-now = Jetzt
chat-queue-now-tip = Zur laufenden Antwort hinzufügen
chat-send-tip = Senden (Eingabetaste); Umschalt+Eingabetaste: neue Zeile
chat-copied = Kopiert
chat-stopped = Gestoppt
chat-compacting = Chatverlauf wird gekürzt …
chat-compacted = Chatverlauf gekürzt
chat-compact-failed = Der Chatverlauf konnte nicht gekürzt werden
chat-not-saved = Noch nicht gespeichert ({ $error }). Heft versucht es weiter. Wenn Sie es jetzt schließen, können dieser Chat oder ein neuer Schlüssel verloren gehen.
chat-open-failed = Dieser Chat konnte nicht geöffnet werden: { $error }
chat-open-elsewhere = Dieser Chat ist in einem anderen Heft-Fenster geöffnet. Setzen Sie ihn dort fort.
chat-changed-elsewhere = Dieser Chat wurde in einem anderen Heft-Fenster fortgesetzt. Starten Sie Heft neu, um ihn hier zu öffnen.
# Labels in the developer details of a tool call.
chat-tool = Werkzeug
chat-request = Anfrage
chat-result = Ergebnis
chat-no-result = (kein Ergebnis)
chat-running = läuft …
# Error cards in the chat.
err-nokey-title = Der Assistent braucht einen DeepSeek-Schlüssel
err-nokey-body = Fügen Sie Ihren Schlüssel in den Assistenten-Einstellungen ein; er wird für diesen Benutzer verschlüsselt gespeichert.
err-nokey-action = Schlüssel hinzufügen
err-network-title = Keine Verbindung zu DeepSeek
err-network-body = Die Anfrage ist nicht durchgekommen. Prüfen Sie die Verbindung und versuchen Sie es erneut.
err-other-title = Etwas ist schiefgelaufen
err-other-body = Der Assistent konnte diese Antwort nicht abschließen.
err-retry = Erneut versuchen
err-details = Details für Entwickler
err-hide-details = Details ausblenden
err-provider-any = KI-Anbieter
err-nokey-title-api = Der Assistent braucht einen Schlüssel für { $provider }
err-key-refused-title = { $provider } hat den Schlüssel nicht akzeptiert
err-key-refused-body = Fügen Sie in den Assistenten-Einstellungen den richtigen Schlüssel ein.
err-balance-title = { $provider }: Guthaben aufgebraucht
err-balance-body = Laden Sie das Konto auf der Website des Anbieters auf und versuchen Sie es dann erneut.
err-balance-action = Aufladen
err-limit-title = { $who } kann gerade nicht antworten
err-limit-body = Das Limit ist aufgebraucht oder der Dienst ist ausgelastet. Warten Sie einen Moment und versuchen Sie es erneut.
err-network-title-api = Keine Verbindung zu { $provider }
err-signin-title = { $agent } verlangt eine erneute Anmeldung
err-signin-body = Öffnen Sie { $agent }, melden Sie sich an und versuchen Sie es dann erneut.
err-agent-title = { $agent } konnte nicht antworten

## The assistant: list of chats and settings

chats-title = Chats
chats-removed = Chat aus der Liste entfernt
chats-undo = Rückgängig
chats-empty = Noch keine Chats
chats-busy = Andere Chats lassen sich öffnen, sobald die Antwort fertig ist
settings-key = DeepSeek-Schlüssel
settings-key-store-win = Verschlüsselt für diesen Windows-Benutzer gespeichert (DPAPI); wird nie wieder angezeigt und nur an DeepSeek gesendet.
settings-key-store-mac = In Ihrem macOS-Schlüsselbund gespeichert; wird nie wieder angezeigt und nur an DeepSeek gesendet.
settings-key-store-other = Im Datenordner von Heft für diesen Benutzer gespeichert; wird nur an DeepSeek gesendet.
# Followed by the last four characters of the key.
settings-key-saved = Schlüssel gespeichert
settings-key-remove = Schlüssel entfernen
settings-key-save = Speichern
settings-starting = Der Assistent wird gestartet …
settings-key-checking = Schlüssel wird bei DeepSeek geprüft …
settings-key-ok = Der Schlüssel funktioniert.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = Der Schlüssel funktioniert. Guthaben: { $balance }
settings-key-rejected = DeepSeek hat diesen Schlüssel nicht akzeptiert. Entfernen Sie ihn und fügen Sie den richtigen ein.
settings-key-offline = DeepSeek war zur Prüfung nicht erreichbar; der Schlüssel ist gespeichert.
settings-key-no-balance = Der Schlüssel funktioniert, aber das Konto hat kein Guthaben mehr ({ $balance }). Laden Sie es auf, sonst schlagen die Fragen fehl.
settings-key-not-stored = Der Schlüssel konnte nicht gespeichert werden: { $error }
settings-key-unreadable = Der zuvor gespeicherte Schlüssel konnte nicht gelesen werden. Fügen Sie ihn erneut ein.
settings-key-change-lost = Die letzte Änderung an Ihrem API-Schlüssel wurde nicht gespeichert ({ $error }) und geht beim Schließen von Heft verloren. Öffnen Sie die Assistenten-Einstellungen, entfernen Sie den Schlüssel und geben Sie ihn erneut ein. Wenn macOS um Zugriff auf den Schlüsselbund bittet, erlauben Sie ihn.
settings-key-none = Funktioniert ohne Schlüssel
settings-key-optional = Lassen Sie das Feld leer, wenn der Server keinen Schlüssel braucht.
settings-engine-failed = Dieser Teil des Assistenten konnte nicht gestartet werden, daher kann gerade kein Schlüssel verwendet werden. Starten Sie Heft neu und versuchen Sie es erneut. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Schlüssel auf platform.deepseek.com holen
settings-model = Modell
# How long the model thinks before answering.
settings-reasoning = Denktiefe
effort-default = Standard
effort-off = Aus
effort-low = Niedrig
effort-high = Hoch
effort-max = Maximal
settings-actions = Aktionen
settings-details = Details immer anzeigen (Anfragen und Ergebnisse)
settings-memory = Gedächtnis
# $pct is a whole number of percent.
settings-memory-used = Dieser Chat belegt { $pct } %
settings-memory-hint = Wenn es voll ist, kürzt der Assistent den Chatverlauf selbstständig.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Verschaffe mir einen Überblick über das Laufwerk
act-overview-done = Überblick über das Laufwerk verschafft
act-list-run = Sehe in { $path } nach
act-list-done = In { $path } nachgesehen
act-describe-run = Untersuche { $path }
act-describe-done = { $path } untersucht
act-find-run = Suche nach { $what }
act-find-done = Nach { $what } gesucht
act-find-files-run = Suche Dateien
act-find-files-done = Dateien durchsucht
act-detect-run = Prüfe Caches, Builds und temporäre Dateien
act-detect-done = Caches, Builds und temporäre Dateien geprüft
act-query-run = Werte den Scan aus
act-query-done = Scan ausgewertet
act-look-run = Sehe mir die Karte von { $path } an
act-look-done = Karte von { $path } angesehen
act-look-disk-run = Sehe mir die Karte des Laufwerks an
act-look-disk-done = Karte des Laufwerks angesehen
act-image-run = Sehe mir das Bild an
act-image-done = Bild angesehen
act-apps-run = Prüfe installierte Programme
act-apps-done = Installierte Programme geprüft
act-web-search-run = Suche im Web: „{ $query }“
act-web-search-done = Im Web gesucht: „{ $query }“
act-web-read-run = Lese { $host }
act-web-read-done = { $host } gelesen
act-flag-run = Markiere: { $title }
act-flag-done = Markiert: { $title }
act-unflag-run = Entferne die Markierung: { $title }
act-unflag-done = Markierung entfernt: { $title }
act-highlight-run = Hebe { $path } hervor
act-highlight-done = { $path } hervorgehoben
act-summary-run = Schreibe die Zusammenfassung
act-summary-done = Zusammenfassung geschrieben
act-tip-run = Schreibe einen Tipp
act-tip-done = Tipp hinterlassen
act-clear-run = Entferne meine Markierungen
act-clear-done = Meine Markierungen entfernt
act-skill-run = Öffne die Anleitung zur Laufwerksanalyse
act-skill-done = Anleitung zur Laufwerksanalyse geöffnet
act-read-run = Lese eine Datei
act-read-done = Datei gelesen
# $name is a tool's technical name.
act-other-run = Arbeite …
act-other-done = { $name } ausgeführt
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Fehlgeschlagen: { $action }
act-thinking-run = Denke nach …
act-thinking-done = Nachgedacht
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } Aktion
   *[other] { $n } Aktionen
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Build-Ausgaben
detect-build-consequence = werden beim nächsten Build des Projekts neu erzeugt; der erste Build dauert länger
detect-deps-title = Projektabhängigkeiten (node_modules, venv)
detect-deps-consequence = lassen sich mit npm install oder pip install im Projekt wiederherstellen
detect-pkg-cache-title = Caches der Paketmanager
detect-pkg-cache-consequence = Pakete werden bei Bedarf erneut heruntergeladen
detect-app-cache-title = Browser- und App-Caches
detect-app-cache-consequence = die Apps legen sie neu an; schließen Sie die App zuerst
detect-temp-title = Temporäre Dateien
detect-temp-consequence = keine Folgen; Dateien in Benutzung werden übersprungen
detect-logs-title = Protokolldateien
detect-logs-consequence = werden nur zur Fehlersuche gebraucht
detect-dumps-title = Absturzabbilder
detect-dumps-consequence = werden nur von Entwicklern gebraucht, die alte Abstürze analysieren
detect-old-downloads-title = Alte Installationsprogramme und Datenträgerabbilder in Downloads
detect-old-downloads-consequence = bei einer Neuinstallation erneut herunterladen
detect-big-old-title = Große Dateien, seit über einem Jahr unverändert
detect-big-old-consequence = hängt von der Datei ab: jede einzeln prüfen
detect-extra-copies-title = Große Dateien, die wie überzählige Kopien aussehen
detect-extra-copies-consequence = von jeder bleibt eine Kopie erhalten; verglichen wurden nur Namen und Größen, öffnen Sie daher eine Datei, bevor Sie sie entfernen
detect-last-copies-consequence = bei einigen davon hat Heft keine Kopie gefunden, die erhalten bliebe; verglichen wurden nur Namen und Größen, prüfen Sie daher vor dem Entfernen, ob Sie eine weitere Kopie haben
detect-old-archives-title = Alte Archive in Downloads
detect-old-archives-consequence = könnten die einzige Kopie von Fotos, Backups oder Arbeit sein: schauen Sie zuerst hinein
detect-win-update-title = Heruntergeladene Windows-Updates
detect-win-update-consequence = Windows lädt die Updates, die es noch braucht, erneut herunter
detect-recycle-title = Papierkorb
detect-recycle-title-mac = Papierkorb
detect-recycle-consequence = gelöschte Dateien lassen sich nicht mehr wiederherstellen
detect-system-files-title = Ruhezustands- und Auslagerungsdateien
detect-system-files-consequence = werden vom System verwaltet; verkleinern Sie sie in den Systemeinstellungen, löschen Sie sie nie
detect-models-title = Gewichte von KI-Modellen
detect-models-consequence = die Modelle müssen erneut heruntergeladen werden (oft viele GB)
detect-vm-title = Virtuelle Maschinen und Docker-Datenträgerabbilder
detect-vm-consequence = alles in der virtuellen Maschine oder im Container geht verloren
detect-games-title = Spielebibliotheken
detect-games-consequence = Spiele müssen erneut heruntergeladen werden; deinstallieren Sie sie im Launcher
detect-old-system-title = Vorherige Windows-Installation
detect-old-system-consequence = eine Rückkehr zur vorherigen Windows-Version ist nicht mehr möglich; entfernen Sie sie mit der Datenträgerbereinigung
detect-backups-title = Gerätesicherungen
detect-backups-consequence = die Sicherung geht verloren; behalten Sie die neueste
detect-other-title = Sonstiges

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust-Build-Ausgaben
demo-rust-reason = Kompilierte Dateien von Rust-Projekten (target-Ordner neben der Cargo.toml). Cargo schreibt sie bei jedem Build und kann sie jederzeit neu erzeugen; die inkrementellen Caches wachsen über Monate unbegrenzt.
demo-rust-consequence = werden beim nächsten cargo build neu erzeugt, was einmalig länger dauert
demo-tools-title = Caches von Werkzeugen
demo-tools-reason = Caches von Python, Test-Runnern und Web-Bundlern. Jedes Werkzeug füllt sie beim nächsten Start wieder auf.
demo-tools-consequence = der erste Start jedes Werkzeugs ist etwas langsamer
demo-node-title = Node.js-Abhängigkeiten
demo-node-reason = Installierte npm-Pakete von JavaScript-Projekten. npm install stellt sie anhand der package-lock.json wieder her, ein altes Projekt lässt sich aber unter Umständen nicht mehr sauber installieren.
demo-node-consequence = führen Sie npm install im Projekt aus, bevor Sie wieder daran arbeiten
demo-venv-title = Virtuelle Python-Umgebungen
demo-venv-reason = Eigene Python-Installationen mit den Paketen eines Projekts. Sie werden aus requirements oder pyproject neu angelegt, was einen Download kostet.
demo-venv-consequence = mit uv sync oder pip install -r requirements.txt neu anlegen
demo-dist-title = Build- und Release-Ausgaben
demo-dist-reason = Ordner, die meist erzeugte Dateien enthalten, manchmal aber die einzige Kopie eines Release-Builds. Prüfen Sie den Inhalt vor dem Entfernen.
demo-dist-consequence = werden vom Build des Projekts neu erzeugt, sofern es sich noch bauen lässt
demo-git-title = Git-Verlauf
demo-git-reason = Der vollständige Verlauf jedes Repositorys. Beim Entfernen gehen alle Commits verloren, die nirgendwohin gepusht wurden.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } dieses Ordners
demo-summary-build = { $n ->
    [one] Build-Ausgaben und Abhängigkeiten von { $n } Projekt, verteilt auf viele Ordner
   *[other] Build-Ausgaben und Abhängigkeiten von { $n } Projekten, verteilt auf viele Ordner
}
demo-largest-label = größte Datei
demo-largest-note = Die größte einzelne Datei in diesem Scan.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Mit cargo clean in jedem Projekt lässt sich das freigeben.
demo-tip-sort = Wechseln Sie zu „Belegt“, um zu sehen, was den Datenträger tatsächlich belegt.
demo-status = prüfe Caches in AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = Der Assistent läuft über
settings-via-auto = Automatisch
settings-via-auto-hint = Ein hier gespeicherter Schlüssel hat Vorrang; ohne Schlüssel Claude Code oder Codex, falls installiert und angemeldet.
settings-via-key = API-Schlüssel
settings-via-detecting = suche …
settings-via-missing = nicht installiert
settings-via-signed-out = nicht angemeldet
settings-agent-model = Modell
settings-agent-default = Standard des Agenten
settings-recommended = empfohlen
settings-agent-other = Anderes Modell (Enter zum Übernehmen)
settings-agent-note = Läuft über Ihr { $agent }-Abo und dessen Limits. Heft gibt ihm nur eigene Werkzeuge und Websuche: keine Befehle, keine Dateien, nichts wird gelöscht.
settings-provider = Anbieter
settings-provider-custom = OpenAI-kompatibel
settings-api-base = Adresse (Base-URL), Enter zum Speichern
settings-api-base-bad = Diese Adresse kann nicht verwendet werden. Sie muss mit https:// beginnen. Eine http://-Adresse funktioniert nur für diesen Computer und Ihr lokales Netzwerk.
settings-api-base-missing = Geben Sie zuerst die Adresse des Servers ein, zum Beispiel http://localhost:11434/v1.
settings-api-model = Modell, Enter zum Speichern
settings-api-key = { $provider }-Schlüssel
settings-api-key-store-win = Verschlüsselt für diesen Windows-Benutzer gespeichert (DPAPI); wird nie wieder angezeigt und nur an { $provider } gesendet.
settings-api-key-store-mac = In Ihrem macOS-Schlüsselbund gespeichert; wird nie wieder angezeigt und nur an { $provider } gesendet.
settings-api-key-store-other = Im Datenordner von Heft für diesen Benutzer gespeichert; wird nur an { $provider } gesendet.
settings-api-key-checking = Schlüssel wird bei { $provider } geprüft …
settings-api-key-rejected = { $provider } hat diesen Schlüssel nicht akzeptiert. Entfernen Sie ihn und fügen Sie den richtigen ein.
settings-api-key-offline = { $provider } war zur Prüfung nicht erreichbar; der Schlüssel ist gespeichert.
settings-api-key-get = { $provider }-Schlüssel holen
err-nokey-agents = Oder installieren Sie Claude Code oder Codex und melden Sie sich an: Der Assistent nutzt es ohne Schlüssel.
settings-via-unsupported = nicht unterstützt
agent-unsupported = Diese { $agent }-Installation wird nicht unterstützt: Heft kann sie nicht absichern. Aktualisieren Sie sie oder wählen Sie in den Assistent-Einstellungen eine andere Option.
settings-models-refresh = Liste aktualisieren
settings-models-refreshing = Liste wird aktualisiert…
settings-models-more = Weitere Modelle: { $n }. Unten suchen (Enter zum Auswählen)
settings-model-use = „{ $name }“ verwenden
drive-reading = Wird gelesen …
drive-unavailable = Derzeit nicht verfügbar
opening-folder = { $path } wird geöffnet …
elev-failed = Der Administratorzugriff wurde nicht gestartet. Versuchen Sie es erneut
elev-restart = Starten Sie Heft neu, um das Update abzuschließen, und versuchen Sie es dann erneut
item-gone = Dieses Element ist nicht mehr auf dem Laufwerk. Es wurde aus der Liste entfernt
remove-admin-title = Administratorrechte erforderlich
remove-admin-trash = Windows erlaubt Heft nicht, dies ohne Administratorrechte zu entfernen. Als Administrator in den Papierkorb legen?
remove-admin-delete = Windows erlaubt Heft nicht, dies ohne Administratorrechte zu entfernen. Als Administrator endgültig löschen? Das lässt sich nicht rückgängig machen.
remove-admin-ok = Als Administrator entfernen
remove-other-disk = Nicht entfernt: Dieser Ordner führt auf ein anderes Laufwerk oder in einen Systemordner, und alles dort würde gelöscht. Heft hat seinen Inhalt nicht mitgezählt
refused-bin-name = Windows kann dies wegen seines Namens oder des Namens eines übergeordneten Ordners nicht in den Papierkorb legen. Zum Entfernen klicken Sie es mit der rechten Maustaste an und wählen „Endgültig löschen“
refused-shell-name = Windows kann dies nicht öffnen: Sein Name oder der Name eines übergeordneten Ordners endet mit einem Punkt oder einem Leerzeichen oder ist vom System reserviert
refused-unclear-name = der Name enthält Zeichen, mit denen Windows nicht umgehen kann, oder lässt sich nicht von einem anderen Element hier unterscheiden. Es wurde nichts geändert
refused-mount = in diesem Ordner ist ein weiteres Laufwerk eingebunden: { $path }. Trennen Sie es zuerst, sonst würde alles darauf gelöscht
refused-mac-trash = { $error } Falls macOS Heft das Entfernen dieses Elements nicht erlaubt, legen Sie es im Finder in den Papierkorb
err-setup-title = Der Assistent kann nicht starten
err-setup-settings = Einstellungen öffnen
agent-missing = { $agent } wurde auf diesem Computer nicht gefunden. Installieren Sie es und melden Sie sich an, versuchen Sie es dann erneut oder wählen Sie in den Einstellungen eine andere Option.
agent-signed-out = Bei { $agent } sind Sie nicht angemeldet. Öffnen Sie { $agent } einmal und melden Sie sich an, versuchen Sie es dann erneut oder wählen Sie in den Einstellungen eine andere Option.
snapshot-lost = Ordner nicht verfügbar
snapshot-lost-tip = Der Ordner konnte nicht gelesen werden: Möglicherweise ist sein Laufwerk getrennt. Verbinden Sie es und drücken Sie F5; bis dahin wird der letzte Scan angezeigt.
remove-size-folder = { $n ->
    [one] { $size } belegt, { $n } Datei
   *[other] { $size } belegt, { $n } Dateien
}
remove-warn-system = Das System und Ihre Programme brauchen diesen Ordner. Ohne ihn funktionieren sie möglicherweise nicht mehr.
remove-warn-system-file = Das System verwaltet diese Datei selbst. Löschen Sie sie nicht von Hand.
remove-warn-git = Hier liegt der Verlauf eines Projekts. Arbeit, die nicht anderswo hochgeladen wurde, geht verloren.
remove-warn-browser = Hier werden Lesezeichen, Passwörter, Verlauf und Anmeldungen eines Browsers gespeichert.
remove-warn-installer = Installierte Programme brauchen dies, um repariert, aktualisiert oder deinstalliert zu werden.
remove-warn-keep = Heft rät, diesen Ordner zu behalten: Etwas braucht ihn noch.
remove-binned = { $size } in den Papierkorb gelegt. Der Speicherplatz wird frei, wenn der Papierkorb geleert wird.
remove-binned-mac = { $size } in den Papierkorb gelegt. Der Speicherplatz wird frei, wenn der Papierkorb geleert wird.
remove-bin-open = Papierkorb öffnen
remove-bin-open-mac = Papierkorb öffnen
remove-bin-refuse = Dies liegt bereits im Papierkorb. Leeren Sie den Papierkorb, um den Speicherplatz freizugeben.
remove-bin-refuse-mac = Dies liegt bereits im Papierkorb. Leeren Sie den Papierkorb, um den Speicherplatz freizugeben.
ai-bin-hint = Leeren Sie den Papierkorb, um diesen Speicherplatz freizugeben.
ai-bin-hint-mac = Leeren Sie den Papierkorb, um diesen Speicherplatz freizugeben.
remove-failed = Nicht entfernt: { $n } von { $total }
remove-partial = einige Dateien darin sind möglicherweise schon gelöscht ({ $error }). Scannen Sie erneut, um zu sehen, was übrig ist.
remove-at-least = mindestens { $size }
remove-uncounted-warning = Heft hat hier nicht alles gezählt: Es wird mehr entfernt als angezeigt.
refused-protected = das ist ein ganzes Laufwerk oder enthält Windows, die installierten Programme oder die Benutzerprofile. So etwas entfernt Heft nicht als Administrator. Es wurde nichts geändert
remove-admin-needed = Elemente, für deren Entfernen Administratorrechte nötig sind: { $n }
remove-admin-continue = Weiter…
remove-failed-internal = interner Fehler
ai-removing = { $n } von { $total } werden entfernt …
close-removing = { $n ->
    [one] { $n } Element wird noch entfernt. Heft schließt sich, sobald dies erledigt ist. Schließen Sie es erneut, um sofort zu schließen.
   *[other] { $n } Elemente werden noch entfernt. Heft schließt sich, sobald dies erledigt ist. Schließen Sie es erneut, um sofort zu schließen.
}
restart-removing = { $n ->
    [one] { $n } Element wird noch entfernt. Heft startet neu, sobald dies erledigt ist.
   *[other] { $n } Elemente werden noch entfernt. Heft startet neu, sobald dies erledigt ist.
}
