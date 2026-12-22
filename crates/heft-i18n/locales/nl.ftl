### Heft — English, the source language. Every other file has the same keys.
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
date = { $d }-{ $m }-{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}s
# How long ago something happened.
ago-now = zojuist
ago-min = { $n } min geleden
ago-hours = { $n } uur geleden
ago-days = { $n ->
    [one] { $n } dag geleden
   *[other] { $n } dagen geleden
}

## Common words

# Button in confirmation dialogs.
cancel = Annuleren
# Tooltip of an × button that closes a panel.
close = Sluiten
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Tonen in Verkenner
reveal-finder = Tonen in Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Schijven
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Map kiezen…
toolbar-scan-parent = De bovenliggende map scannen
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Stoppen
toolbar-rescan = Opnieuw scannen
toolbar-show-files = Bestanden in de structuur tonen
toolbar-treemap = Treemap
toolbar-findings-only = Alleen de bevindingen van de assistent tonen
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Beheerder
toolbar-admin-waiting = Wachten op goedkeuring…
toolbar-admin-tip = Beveiligde mappen lezen zonder opnieuw te starten
search-placeholder = Namen zoeken

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Grootte
# Space the files really take on the disk (clusters), not their length.
mode-allocated = Op schijf
mode-files = Bestanden

# Tabs above the table.
tab-tree = Structuur
tab-top-files = Grootste bestanden
tab-extensions = Extensies

## Table columns (narrow: about 12 characters)

col-name = Naam
col-size = Grootte
col-allocated = Op schijf
col-files = Bestanden
col-folders = Mappen
# Share of the parent folder, drawn as a bar.
col-percent = % van map
col-percent-tip-size = Aandeel in de map waarin het staat, naar grootte
col-percent-tip-allocated = Aandeel in de map waarin het staat, naar ruimte op schijf
col-percent-tip-files = Aandeel in de map waarin het staat, naar aantal bestanden
col-modified = Gewijzigd
col-path = Pad
col-extension = Extensie

table-scanning = Scannen…
table-unreadable = Deze map kan niet worden gelezen
table-unreadable-hint = Probeer het opnieuw als beheerder
table-unreadable-hint-mac = Sta Volledige schijftoegang toe in Systeeminstellingen › Privacy en beveiliging en scan daarna opnieuw
table-no-match = Geen resultaten voor deze zoekopdracht
table-empty = Deze map is leeg
table-missing = Deze map is niet gevonden
table-missing-hint = Hij is misschien verplaatst of verwijderd, of de schijf is niet aangesloten
table-no-findings = De assistent heeft hier niets gemarkeerd
# Next to a row while it is being moved to the trash or deleted.
table-deleting = verwijderen…
table-shared-file = Dit bestand staat op meerdere plekken op de schijf, maar is maar één keer opgeslagen. De grootte telt maar op één van die plekken mee.
panel-after-scan = Beschikbaar als de scan klaar is
panel-empty = Niets om te tonen

## File types (legend of the map, the Extensions tab)

type-video = Video
type-audio = Audio
type-images = Afbeeldingen
type-archives = Archieven
type-documents = Documenten
type-code = Code en tekst
type-programs = Programma’s
type-data = Databases en schijven
type-models = AI-modellen
type-system = Systeem
type-other = Overig

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Uitlichten
map-folder = Map
# A block that joins many small files and folders.
map-small-items = Kleine items
map-items = { $n ->
    [one] { $n } item
   *[other] { $n } items
}
# $share is a percentage like "12.5 %".
map-share = { $share } van de kaart

## Status bar

status-scanning = Scannen
status-stopped = Gestopt
status-done = Klaar
# Short labels before numbers: "Files 682,904".
status-files = Bestanden
status-folders = Mappen
status-size = Grootte
status-allocated = Op schijf
status-system-volumes = macOS zelf gebruikt nog eens { $size } voor opstartbestanden en geheugen. Ruimte die door lokale snapshots wordt gebruikt, telt ook niet mee.
status-time = Tijd
# Scan speed.
status-rate = { $n } bestanden/s
elev-waiting = Wachten op goedkeuring van de beheerder…
elev-queued = Beveiligde mappen worden gelezen als de scan klaar is
elev-reading = Beveiligde mappen lezen…
elev-done = Beveiligde mappen gelezen
elev-partial = Sommige mappen zijn nog steeds beveiligd
elev-declined = Beheerderstoegang geweigerd
# Folders the scan was not allowed to read.
denied-count = { $n } zonder toegang
denied-hint-mac = Geef Heft volledige schijftoegang via Systeeminstellingen › Privacy en beveiliging en klik dan om deze mappen opnieuw te lezen
denied-hint-reread = Klik om deze mappen opnieuw te lezen
denied-hint-admin = Klik om ze als beheerder te lezen, zonder opnieuw te starten
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } vrij van { $total }

## Start screen

start-title = Wat neemt de ruimte in beslag?
start-subtitle = Kies een schijf of map, of sleep een map hierheen
start-volumes = Schijven
start-recent = Recente mappen

## Context menu of a row

menu-open = Openen
menu-copy-path = Pad kopiëren
menu-scan-folder = Deze map scannen
menu-ask-ai = De assistent over deze map vragen
menu-trash = Naar de prullenbak
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Naar de prullenmand
menu-delete = Definitief verwijderen

## Removing files

remove-trash-title = Naar de prullenbak verplaatsen?
remove-trash-title-mac = Naar de prullenmand verplaatsen?
remove-delete-title = Definitief verwijderen?
# Dialog buttons.
remove-trash-ok = Naar de prullenbak
remove-trash-ok-mac = Naar de prullenmand
remove-delete-ok = Verwijderen
remove-cannot-undo = Dit kan niet ongedaan worden gemaakt.
remove-self-warning = Hierin staat Heft zelf. Heft werkt na het verwijderen niet meer.
remove-shared-note = Sommige van deze bestanden worden ook vanuit andere mappen gebruikt, dus er komt mogelijk minder ruimte vrij dan de grootte aangeeft.
remove-last-copy-warning = Voor zover Heft kan zien, blijft er geen kopie over van de gemarkeerde items.
remove-nothing = Niets te verwijderen: deze paden zitten niet meer in de scan
remove-items = { $n ->
    [one] { $n } item
   *[other] { $n } items
}
# A notification; $error is the system's message, usually in English.
op-failed = Mislukt: { $error }
internal-error = Interne fout: { $error }. Heft werkt verder; details in { $log }
crash-closed = Heft moest sluiten vanwege een fout. Details staan in { $log }
crash-no-start = Heft kon niet starten: { $error }. Details staan in { $log }
crash-folder-left-out = Heft is gesloten vanwege een fout bij het tonen van { $folder } en is daarom zonder die map gestart. Details staan in { $log }
mac-menu-about = Over Heft
mac-menu-hide = Verberg Heft
mac-menu-hide-others = Verberg andere
mac-menu-show-all = Toon alles
mac-menu-quit = Stop Heft
mac-menu-edit = Wijzig
mac-menu-undo = Ongedaan maken
mac-menu-redo = Opnieuw
mac-menu-cut = Knip
mac-menu-copy = Kopieer
mac-menu-paste = Plak
mac-menu-select-all = Selecteer alles
mac-menu-window = Venster
mac-menu-minimize = Minimaliseer
mac-menu-close = Sluit venster

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Momentopname · { $age }
snapshot-updating = bijwerken…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Getoond vanuit de momentopname van { $when }.
snapshot-refreshing = Op de achtergrond wordt een nieuwe scan uitgevoerd, die de momentopname vervangt zodra hij klaar is.
snapshot-rescan = Scan opnieuw om bij te werken.
snapshot-offer = Mappen uit de analyse zijn op de schijf gewijzigd. De analyse bijwerken?
# Button.
snapshot-offer-update = Bijwerken

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Build { $build } · Info en updates
version-new-tip = Nieuwe versie beschikbaar: { $version }
# Small button in the title bar.
version-restart = Nieuwe versie beschikbaar: opnieuw starten
version-restarting = Opnieuw starten…
version-restart-waiting = Heft start opnieuw zodra het verwijderen klaar is…
version-restart-failed = De nieuwe versie is niet gestart: { $error }. Dit venster blijft werken. Als Heft de volgende keer niet opent, download het dan opnieuw van de releasepagina.

## About and updates (the window opened by a click on the version)

upd-stable = Stabiel
upd-dev-build = Ontwikkelbuild
# $kind is upd-stable or upd-dev-build.
upd-current = Huidige versie { $version } · { $kind }
upd-checking = Controleren op updates…
upd-not-checked = Nog niet gecontroleerd
# $ago is one of the ago-… texts.
upd-last-checked = Laatst gecontroleerd: { $ago }
upd-check-now = Nu controleren
upd-up-to-date = Heft is up-to-date.
# $error explains why, often in English (network messages).
upd-check-failed = Controleren op updates mislukt: { $error }
upd-check-failing = Laatste geslaagde controle op updates: { $ago }. De meest recente is mislukt: { $error }
upd-new-version = Nieuwe versie beschikbaar: { $version }
# $done and $total are sizes.
upd-downloading = Downloaden en handtekening controleren… { $done } / { $total }
upd-installed = Versie { $version } geïnstalleerd
upd-replaced = Er is al een nieuwere versie geïnstalleerd
upd-restart-hint = Start Heft opnieuw om de nieuwe versie te gebruiken. Dezelfde map wordt weer geopend.
upd-restart = Opnieuw starten
upd-failed = De update is niet geïnstalleerd
upd-release-page = Releasepagina
# Button: download and install the new version.
upd-install = Bijwerken
upd-no-install-build = Gestart vanuit een buildmap: download de release handmatig.
upd-no-install-readonly = In de programmamap kan niet worden geschreven: download de release handmatig.
upd-no-install-bundle = Niet gestart vanuit Heft.app: download de release handmatig.
upd-no-install = Download de release handmatig.
upd-download = Downloaden
upd-whats-new = Nieuw in Heft { $version }
# Small labels above version numbers.
upd-current-label = Huidige versie
upd-new-label = Nieuwe versie
upd-no-notes = Geen releaseopmerkingen.
upd-skip = Deze versie overslaan
upd-skipped = Overgeslagen: geen stip bij de versie voor deze release
upd-auto = Automatisch op updates controleren
upd-build = Build { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = ongeldige openbare sleutel: { $error }
upd-err-signature = ongeldige handtekening: { $error }
upd-err-signature-text = ongeldige handtekening: geen tekst
upd-err-verify = de handtekening komt niet overeen: { $error }
upd-err-manifest = ongeldige releasebeschrijving: { $error }
upd-err-manifest-other = de releasebeschrijving is ondertekend voor een ander bestand
upd-err-address = onverwacht downloadadres { $url }
upd-err-file-other = het bestand is ondertekend als een ander bestand
upd-err-too-large = het bestand is groter dan de releasebeschrijving aangeeft
upd-err-size = { $got } bytes gedownload, { $want } verwacht
upd-err-checksum = de SHA-256-controlesom komt niet overeen
upd-err-no-build = deze release heeft geen build voor deze computer
upd-err-move-old = kan de actieve kopie niet opzijzetten: { $error }
upd-err-move-new = kan de nieuwe versie niet op de juiste plek zetten: { $error }
upd-err-archive = het gedownloade archief bevat geen Heft.app
# The interface language picker.
lang-label = Taal
# First item of the list: follow the system. $name is that language's own name.
lang-system = Systeem ({ $name })
mcp-connect-title = Verbinden met uw AI-agent
mcp-connect-hint = Hiermee kunnen Claude Code, Codex en andere agenten de scans van Heft lezen. Kopieer de installatietekst en plak die in uw agent.
mcp-connect-copy = Installatietekst kopiëren
mcp-connect-copied = Gekopieerd. Plak het in de chat van uw agent: die verbindt zelf met Heft.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Veilig
verdict-probably-safe = Waarschijnlijk veilig
# Needs the person to look before deciding.
verdict-review = Eerst controleren
verdict-keep = Behouden
# Heading of the group of findings shown only to explain them.
ai-group-keep = Laten staan

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · fout
ai-chip-freeable = AI · { $size }
ai-offline-tip = De assistent is niet beschikbaar. Klik om het paneel met bevindingen te openen
# Title of the panel with the assistant's findings.
ai-insights = Bevindingen
ai-chat = Chat
ai-thinking = Nadenken
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } stap
   *[other] { $n } stappen
}
ai-stop = Stoppen
ai-can-free = Vrij te maken
ai-nothing-yet = Er is nog niets gemarkeerd. De assistent bekijkt deze scan en stelt voor wat veilig kan worden verwijderd; hij verwijdert zelf nooit iets.
# Main button: the standard analysis.
ai-analyze = Deze schijf analyseren
ai-analyze-via = Werkt via { $via }. De namen van mappen en bestanden die het leest, worden daarheen gestuurd.
# Under the big number of what can be freed.
ai-safe-and-probably = veilig en waarschijnlijk veilig
ai-what-takes = Wat de ruimte inneemt
ai-selected = { $n ->
    [one] { $n } geselecteerd
   *[other] { $n } geselecteerd
}
ai-trash-selected = Naar de prullenbak…
ai-trash-selected-mac = Naar de prullenmand…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } map
   *[other] { $n } mappen
}
ai-card-after = na verwijderen:
ai-card-more = { $n ->
    [one] + { $n } kleinere
   *[other] + { $n } kleinere
}
ai-card-read-more = Meer
ai-card-less = Minder
ai-card-show = Tonen
ai-card-ask = Assistent vragen
ai-card-hide = Verbergen
ai-group-hidden = Verborgen
ai-card-restore = Weer tonen
# Status texts.
ai-status-offline = de assistent is niet beschikbaar
ai-status-starting = de assistent wordt gestart
ai-status-nokey = voeg een DeepSeek-API-sleutel toe in de instellingen van de assistent
ai-status-nokey-api = voeg een { $provider }-sleutel toe in de instellingen van de assistent
ai-waiting = Start zodra de assistent klaar is
ai-status-failed = het antwoord is mislukt

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Wat kan ik verwijderen?
ask-space = Wat neemt de meeste ruimte in?
ask-what-folder = Wat is dit voor map?
ask-folder = Wat is dit voor map, en kan er iets van weg?
# $title is the name of a finding.
ask-group = Vertel me meer over de groep “{ $title }”: wat zit erin en wat gebeurt er als ik het verwijder?

## The assistant: chat

chat-placeholder = Stel de assistent een vraag…
chat-placeholder-queue = Typ maar: het wordt verstuurd na het antwoord…
chat-untitled = Naamloze chat
chat-new = Nieuwe chat
chat-settings = Instellingen van de assistent
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Instellingen van de assistent · geheugen { $pct }%
chat-jump-latest = Naar het laatste bericht
chat-opening = Chat openen…
chat-intro-title = Waarmee kan ik helpen?
chat-intro-body = De assistent ziet deze scan: mapgroottes, bestandstypen en leeftijden. Hij adviseert alleen; verwijderen doe je altijd zelf.
chat-queue-held = In de wachtrij, niet verstuurd: het antwoord is gestopt
chat-queue-unsent = In de wachtrij, nog niet verzonden
chat-queue-waiting = In de wachtrij: wordt verstuurd na het antwoord
chat-send = Versturen
# Small button: put the queued message into the running answer.
chat-queue-now = Nu
chat-queue-now-tip = Toevoegen aan het huidige antwoord
chat-send-tip = Versturen (Enter); Shift+Enter: nieuwe regel
chat-copied = Gekopieerd
chat-stopped = Gestopt
chat-compacting = Het gespreksgeheugen wordt ingekort…
chat-compacted = Gespreksgeheugen ingekort
chat-compact-failed = Kan het gespreksgeheugen niet inkorten
chat-not-saved = Nog niet opgeslagen ({ $error }). Heft blijft het proberen. Als je Heft nu sluit, kunnen deze chat of een nieuwe sleutel verloren gaan.
chat-open-failed = Deze chat kon niet worden geopend: { $error }
chat-open-elsewhere = Deze chat is geopend in een ander Heft-venster. Ga daar verder.
chat-changed-elsewhere = Deze chat is voortgezet in een ander Heft-venster. Start Heft opnieuw om hem hier te openen.
# Labels in the developer details of a tool call.
chat-tool = Hulpmiddel
chat-request = Verzoek
chat-result = Resultaat
chat-no-result = (geen resultaat)
chat-running = bezig…
# Error cards in the chat.
err-nokey-title = De assistent heeft een DeepSeek-sleutel nodig
err-nokey-body = Plak je sleutel in de instellingen van de assistent; hij wordt versleuteld opgeslagen voor deze gebruiker.
err-nokey-action = Sleutel toevoegen
err-network-title = Geen verbinding met DeepSeek
err-network-body = Het verzoek is niet doorgekomen. Controleer de verbinding en probeer het opnieuw.
err-other-title = Er ging iets mis
err-other-body = De assistent kon dit antwoord niet afmaken.
err-retry = Opnieuw proberen
err-details = Details voor ontwikkelaars
err-hide-details = Details verbergen
err-provider-any = AI-aanbieder
err-nokey-title-api = De assistent heeft een { $provider }-sleutel nodig
err-key-refused-title = { $provider } heeft de sleutel niet geaccepteerd
err-key-refused-body = Plak de juiste sleutel in de instellingen van de assistent.
err-balance-title = { $provider }: geen tegoed meer op het account
err-balance-body = Waardeer het account op via de website van de aanbieder en probeer het daarna opnieuw.
err-balance-action = Opwaarderen
err-limit-title = { $who } kan nu niet antwoorden
err-limit-body = De limiet is bereikt of de dienst is druk. Wacht even en probeer het opnieuw.
err-network-title-api = Geen verbinding met { $provider }
err-signin-title = { $agent } vraagt je opnieuw in te loggen
err-signin-body = Open { $agent }, log in en probeer het daarna opnieuw.
err-agent-title = { $agent } kon niet antwoorden

## The assistant: list of chats and settings

chats-title = Chats
chats-removed = Chat uit de lijst verwijderd
chats-undo = Ongedaan maken
chats-empty = Nog geen chats
chats-busy = Andere chats zijn beschikbaar zodra het antwoord klaar is
settings-key = DeepSeek-sleutel
settings-key-store-win = Versleuteld opgeslagen voor deze Windows-gebruiker (DPAPI); wordt nooit meer getoond en nergens heen gestuurd behalve naar DeepSeek.
settings-key-store-mac = Opgeslagen in je macOS-sleutelhanger; wordt nooit meer getoond en nergens heen gestuurd behalve naar DeepSeek.
settings-key-store-other = Opgeslagen in de gegevensmap van Heft voor deze gebruiker; wordt nergens heen gestuurd behalve naar DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Sleutel opgeslagen
settings-key-remove = Sleutel verwijderen
settings-key-save = Opslaan
settings-starting = De assistent wordt gestart…
settings-key-checking = Sleutel controleren bij DeepSeek…
settings-key-ok = De sleutel werkt.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = De sleutel werkt. Saldo: { $balance }
settings-key-rejected = DeepSeek heeft deze sleutel niet geaccepteerd. Verwijder hem en plak de juiste.
settings-key-offline = DeepSeek was niet bereikbaar om de sleutel te controleren; hij is wel opgeslagen.
settings-key-no-balance = De sleutel werkt, maar er is geen tegoed meer op het account ({ $balance }). Waardeer het op, anders mislukken de vragen.
settings-key-not-stored = De sleutel kon niet worden opgeslagen: { $error }
settings-key-unreadable = De eerder opgeslagen sleutel kon niet worden gelezen. Plak hem opnieuw.
settings-key-change-lost = De laatste wijziging van je API-sleutel is niet opgeslagen ({ $error }) en gaat verloren wanneer Heft sluit. Open de instellingen van de assistent, verwijder de sleutel en voer hem opnieuw in. Als macOS om toegang tot de sleutelhanger vraagt, sta die dan toe.
settings-key-none = Werkt zonder sleutel
settings-key-optional = Laat dit leeg als de server geen sleutel nodig heeft.
settings-engine-failed = Dit onderdeel van de assistent kon niet starten, dus er kan nu geen sleutel worden gebruikt. Start Heft opnieuw om het nog eens te proberen. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Haal een sleutel op via platform.deepseek.com
settings-model = Model
# How long the model thinks before answering.
settings-reasoning = Redeneren
effort-default = Standaard
effort-off = Uit
effort-low = Laag
effort-high = Hoog
effort-max = Max
settings-actions = Acties
settings-details = Details altijd tonen (verzoeken en resultaten)
settings-memory = Geheugen
# $pct is a whole number of percent.
settings-memory-used = Deze chat gebruikt { $pct }%
settings-memory-hint = Als het vol raakt, kort de assistent het gesprek zelf in.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = De schijf in zijn geheel bekijken
act-overview-done = De schijf in zijn geheel bekeken
act-list-run = Kijken in { $path }
act-list-done = Gekeken in { $path }
act-describe-run = { $path } onderzoeken
act-describe-done = { $path } onderzocht
act-find-run = Zoeken naar { $what }
act-find-done = Gezocht naar { $what }
act-find-files-run = Bestanden zoeken
act-find-files-done = Bestanden doorzocht
act-detect-run = Caches, builds en tijdelijke bestanden controleren
act-detect-done = Caches, builds en tijdelijke bestanden gecontroleerd
act-query-run = Tellen in de scan
act-query-done = Geteld in de scan
act-look-run = De kaart van { $path } bekijken
act-look-done = De kaart van { $path } bekeken
act-look-disk-run = De kaart van de schijf bekijken
act-look-disk-done = De kaart van de schijf bekeken
act-image-run = De afbeelding bestuderen
act-image-done = De afbeelding bestudeerd
act-apps-run = Geïnstalleerde programma’s controleren
act-apps-done = Geïnstalleerde programma’s gecontroleerd
act-web-search-run = Zoeken op internet: “{ $query }”
act-web-search-done = Gezocht op internet: “{ $query }”
act-web-read-run = { $host } lezen
act-web-read-done = { $host } gelezen
act-flag-run = Markeren: { $title }
act-flag-done = Gemarkeerd: { $title }
act-unflag-run = Markering weghalen: { $title }
act-unflag-done = Markering weggehaald: { $title }
act-highlight-run = { $path } uitlichten
act-highlight-done = { $path } uitgelicht
act-summary-run = De samenvatting schrijven
act-summary-done = De samenvatting geschreven
act-tip-run = Een tip schrijven
act-tip-done = Een tip achtergelaten
act-clear-run = Mijn markeringen wissen
act-clear-done = Mijn markeringen gewist
act-skill-run = De gids voor schijfanalyse openen
act-skill-done = De gids voor schijfanalyse geopend
act-read-run = Een bestand lezen
act-read-done = Een bestand gelezen
# $name is a tool's technical name.
act-other-run = Bezig…
act-other-done = { $name } uitgevoerd
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Mislukt: { $action }
act-thinking-run = Nadenken…
act-thinking-done = Nagedacht
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } actie
   *[other] { $n } acties
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Buildresultaten
detect-build-consequence = wordt opnieuw gemaakt bij de volgende build van dat project; de eerste build duurt langer
detect-deps-title = Projectafhankelijkheden (node_modules, venv)
detect-deps-consequence = wordt hersteld met npm install of pip install in dat project
detect-pkg-cache-title = Caches van pakketbeheerders
detect-pkg-cache-consequence = pakketten worden opnieuw gedownload wanneer dat nodig is
detect-app-cache-title = Browser- en app-caches
detect-app-cache-consequence = apps maken ze opnieuw aan; sluit eerst de app
detect-temp-title = Tijdelijke bestanden
detect-temp-consequence = niets; bestanden die in gebruik zijn worden overgeslagen
detect-logs-title = Logbestanden
detect-logs-consequence = alleen nodig bij het oplossen van problemen
detect-dumps-title = Crashdumps
detect-dumps-consequence = alleen ontwikkelaars die oude crashes analyseren hebben ze nodig
detect-old-downloads-title = Oude installatieprogramma’s en schijfkopieën in Downloads
detect-old-downloads-consequence = download opnieuw als je het opnieuw moet installeren
detect-big-old-title = Grote bestanden die al ruim een jaar ongewijzigd zijn
detect-big-old-consequence = hangt af van het bestand: controleer ze stuk voor stuk
detect-extra-copies-title = Grote bestanden die op overbodige kopieën lijken
detect-extra-copies-consequence = van elk blijft één kopie over; alleen namen en groottes zijn vergeleken, dus open een bestand voordat je het verwijdert
detect-last-copies-consequence = bij sommige heeft Heft geen kopie gevonden die zou blijven; alleen namen en groottes zijn vergeleken, dus controleer of je nog een andere kopie hebt voordat je ze verwijdert
detect-old-archives-title = Oude archieven in Downloads
detect-old-archives-consequence = kunnen de enige kopie van foto's, back-ups of werk zijn: kijk eerst wat erin zit
detect-win-update-title = Gedownloade Windows-updates
detect-win-update-consequence = Windows downloadt de updates die het nog nodig heeft opnieuw
detect-recycle-title = Prullenbak
detect-recycle-title-mac = Prullenmand
detect-recycle-consequence = verwijderde bestanden kunnen niet meer worden hersteld
detect-system-files-title = Sluimerstand- en wisselbestanden
detect-system-files-consequence = door het systeem beheerd; verklein ze via de systeeminstellingen, verwijder ze nooit
detect-models-title = Gewichten van AI-modellen
detect-models-consequence = de modellen moeten opnieuw worden gedownload (vaak vele GB)
detect-vm-title = Virtuele machines en Docker-schijven
detect-vm-consequence = alles in de virtuele machine of container gaat verloren
detect-games-title = Spelbibliotheken
detect-games-consequence = spellen moeten opnieuw worden gedownload; verwijder ze via de launcher
detect-old-system-title = Vorige Windows-installatie
detect-old-system-consequence = je kunt niet meer terug naar de vorige Windows-versie; verwijder dit via Schijfopruiming
detect-backups-title = Back-ups van apparaten
detect-backups-consequence = de back-up gaat verloren; bewaar de nieuwste
detect-other-title = Overig

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust-buildresultaten
demo-rust-reason = Gecompileerde bestanden van Rust-projecten (target-mappen naast Cargo.toml). Cargo schrijft ze bij elke build en kan ze altijd opnieuw maken; incrementele caches groeien in de loop van maanden onbeperkt.
demo-rust-consequence = wordt opnieuw gemaakt bij de volgende cargo build, die eenmalig langer duurt
demo-tools-title = Caches van hulpprogramma’s
demo-tools-reason = Caches van Python, testrunners en webbundelaars. Elk programma vult ze bij de volgende start weer aan.
demo-tools-consequence = de eerste run van elk programma is iets trager
demo-node-title = Node.js-afhankelijkheden
demo-node-reason = Geïnstalleerde npm-pakketten van JavaScript-projecten. npm install herstelt ze uit package-lock.json, maar een oud project laat zich soms niet meer netjes installeren.
demo-node-consequence = voer npm install uit in het project voordat je er weer mee werkt
demo-venv-title = Virtuele Python-omgevingen
demo-venv-reason = Aparte Python-installaties met de pakketten van een project. Ze worden opnieuw gemaakt uit requirements of pyproject, met een download als prijs.
demo-venv-consequence = maak opnieuw aan met uv sync of pip install -r requirements.txt
demo-dist-title = Build- en releaseresultaten
demo-dist-reason = Mappen die meestal gegenereerde bestanden bevatten, maar soms de enige kopie van een releasebuild. Kijk erin voordat je ze verwijdert.
demo-dist-consequence = wordt opnieuw gemaakt door de build van het project, als die nog werkt
demo-git-title = Git-geschiedenis
demo-git-reason = De volledige geschiedenis van elke repository. Als je die verwijdert, raak je elke commit kwijt die nergens naartoe is gepusht.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } van deze map
demo-summary-build = { $n ->
    [one] Buildresultaten en afhankelijkheden van { $n } project, verspreid over veel mappen
   *[other] Buildresultaten en afhankelijkheden van { $n } projecten, verspreid over veel mappen
}
demo-largest-label = grootste bestand
demo-largest-note = Het grootste afzonderlijke bestand in deze scan.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Met cargo clean in elk project maak je dit vrij.
demo-tip-sort = Schakel over naar “Op schijf” om te zien wat echt ruimte op de schijf inneemt.
demo-status = caches in AppData controleren

## Through what the assistant runs (settings), agents and other API providers
settings-via = De assistent werkt via
settings-via-auto = Automatisch
settings-via-auto-hint = Een hier opgeslagen sleutel gaat voor; zonder sleutel Claude Code of Codex, als die geïnstalleerd en ingelogd zijn.
settings-via-key = API-sleutel
settings-via-detecting = zoeken…
settings-via-missing = niet geïnstalleerd
settings-via-signed-out = niet ingelogd
settings-agent-model = Model
settings-agent-default = standaard van de agent
settings-recommended = aanbevolen
settings-agent-other = Ander model (Enter om te gebruiken)
settings-agent-note = Werkt op je { $agent }-abonnement en de limieten daarvan. Heft geeft het alleen eigen hulpmiddelen en zoeken op het web: geen opdrachten, geen bestanden, er wordt niets verwijderd.
settings-provider = Aanbieder
settings-provider-custom = OpenAI-compatibel
settings-api-base = Adres (basis-URL), Enter om op te slaan
settings-api-base-bad = Dit adres kan niet worden gebruikt. Het moet met https:// beginnen. Een http://-adres werkt alleen voor deze computer en je lokale netwerk.
settings-api-base-missing = Typ eerst het adres van de server, bijvoorbeeld http://localhost:11434/v1.
settings-api-model = Model, Enter om op te slaan
settings-api-key = { $provider }-sleutel
settings-api-key-store-win = Versleuteld opgeslagen voor deze Windows-gebruiker (DPAPI); wordt nooit meer getoond en nergens heen gestuurd behalve naar { $provider }.
settings-api-key-store-mac = Opgeslagen in je macOS-sleutelhanger; wordt nooit meer getoond en nergens heen gestuurd behalve naar { $provider }.
settings-api-key-store-other = Opgeslagen in de gegevensmap van Heft voor deze gebruiker; wordt nergens heen gestuurd behalve naar { $provider }.
settings-api-key-checking = Sleutel controleren bij { $provider }…
settings-api-key-rejected = { $provider } heeft deze sleutel niet geaccepteerd. Verwijder hem en plak de juiste.
settings-api-key-offline = { $provider } was niet bereikbaar om de sleutel te controleren; hij is wel opgeslagen.
settings-api-key-get = Haal een { $provider }-sleutel op
err-nokey-agents = Of installeer Claude Code of Codex en log in: de assistent gebruikt die zonder sleutel.
settings-via-unsupported = niet ondersteund
agent-unsupported = Deze { $agent }-installatie wordt niet ondersteund: Heft kan haar niet afschermen. Werk haar bij of kies een andere optie in de assistentinstellingen.
settings-models-refresh = Lijst vernieuwen
settings-models-refreshing = lijst wordt vernieuwd…
settings-models-more = Meer modellen: { $n }. Zoek hieronder (Enter om te kiezen)
settings-model-use = “{ $name }” gebruiken
drive-reading = Lezen…
drive-unavailable = Nu niet beschikbaar
opening-folder = { $path } openen…
elev-failed = Beheerderstoegang is niet gestart. Probeer het opnieuw
elev-restart = Start Heft opnieuw om de update af te ronden en probeer het daarna opnieuw
item-gone = Dit item staat niet meer op de schijf. Het is uit de lijst verwijderd
remove-admin-title = Beheerdersrechten nodig
remove-admin-trash = Windows laat Heft dit niet verwijderen zonder beheerdersrechten. Als beheerder naar de prullenbak verplaatsen?
remove-admin-delete = Windows laat Heft dit niet verwijderen zonder beheerdersrechten. Als beheerder definitief verwijderen? Dit kan niet ongedaan worden gemaakt.
remove-admin-ok = Als beheerder verwijderen
remove-other-disk = Niet verwijderd: deze map leidt naar een andere schijf of een systeemmap, en alles daarin zou worden verwijderd. Heft heeft de inhoud niet meegeteld
refused-bin-name = Windows kan dit niet in de prullenbak plaatsen vanwege de naam ervan of de naam van een map waarin het staat. Klik er met de rechtermuisknop op en kies “Definitief verwijderen” om het te verwijderen
refused-shell-name = Windows kan dit niet openen: de naam, of de naam van een map waarin het staat, eindigt op een punt of spatie of is gereserveerd door het systeem
refused-unclear-name = de naam bevat tekens die Windows niet aankan, of is niet te onderscheiden van een ander item hier. Er is niets gewijzigd
refused-mount = in deze map is een andere schijf gekoppeld: { $path }. Koppel die eerst los, anders zou alles erop worden verwijderd
refused-mac-trash = { $error } Als macOS niet toestaat dat Heft dit item verwijdert, verplaats het dan in Finder naar de prullenmand
err-setup-title = De assistent kan niet starten
err-setup-settings = Instellingen openen
agent-missing = { $agent } is niet gevonden op deze computer. Installeer het en log in, probeer het daarna opnieuw, of kies een andere optie in de instellingen.
agent-signed-out = Je bent niet ingelogd bij { $agent }. Open { $agent } één keer en log in, probeer het daarna opnieuw, of kies een andere optie in de instellingen.
snapshot-lost = map niet beschikbaar
snapshot-lost-tip = De map kon niet worden gelezen: de schijf is misschien losgekoppeld. Sluit hem aan en druk op F5; tot dan wordt de laatste scan getoond.
remove-size-folder = { $n ->
    [one] { $size } op schijf, { $n } bestand
   *[other] { $size } op schijf, { $n } bestanden
}
remove-warn-system = Het systeem en je programma's hebben deze map nodig. Zonder de map werken ze mogelijk niet meer.
remove-warn-system-file = Het systeem beheert dit bestand zelf. Verwijder het niet met de hand.
remove-warn-git = Hier staat de geschiedenis van een project. Werk dat niet ergens anders is geüpload, gaat verloren.
remove-warn-browser = Hier worden bladwijzers, wachtwoorden, geschiedenis en logins van een browser bewaard.
remove-warn-installer = Geïnstalleerde programma's hebben dit nodig om te worden hersteld, bijgewerkt of verwijderd.
remove-warn-keep = Heft raadt aan deze map te bewaren: iets heeft hem nog nodig.
remove-binned = { $size } naar de prullenbak verplaatst. De ruimte komt vrij zodra de prullenbak wordt geleegd.
remove-binned-mac = { $size } naar de prullenmand verplaatst. De ruimte komt vrij zodra de prullenmand wordt geleegd.
remove-bin-open = Prullenbak openen
remove-bin-open-mac = Prullenmand openen
remove-bin-refuse = Dit staat al in de prullenbak. Leeg de prullenbak om de ruimte vrij te maken.
remove-bin-refuse-mac = Dit staat al in de prullenmand. Leeg de prullenmand om de ruimte vrij te maken.
ai-bin-hint = Leeg de prullenbak om deze ruimte vrij te maken.
ai-bin-hint-mac = Leeg de prullenmand om deze ruimte vrij te maken.
remove-failed = Niet verwijderd: { $n } van { $total }
remove-partial = sommige bestanden erin zijn mogelijk al verwijderd ({ $error }). Scan opnieuw om te zien wat er over is.
remove-at-least = minstens { $size }
remove-uncounted-warning = Heft heeft hier niet alles geteld: er wordt meer verwijderd dan wordt getoond.
refused-protected = dit is een hele schijf, of Windows, de geïnstalleerde programma's of de gebruikersprofielen staan erin. Dat verwijdert Heft niet als beheerder. Er is niets gewijzigd
remove-admin-needed = Items waarvoor beheerdersrechten nodig zijn om ze te verwijderen: { $n }
remove-admin-continue = Doorgaan…
remove-failed-internal = interne fout
ai-removing = { $n } van { $total } verwijderen…
close-removing = { $n ->
    [one] Er wordt nog { $n } item verwijderd. Heft sluit zodra dat klaar is. Sluit het opnieuw om meteen te sluiten.
   *[other] Er worden nog { $n } items verwijderd. Heft sluit zodra dat klaar is. Sluit het opnieuw om meteen te sluiten.
}
restart-removing = { $n ->
    [one] Er wordt nog { $n } item verwijderd. Heft start opnieuw zodra dat klaar is.
   *[other] Er worden nog { $n } items verwijderd. Heft start opnieuw zodra dat klaar is.
}
