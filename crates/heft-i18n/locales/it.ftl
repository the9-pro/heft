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
date = { $d }/{ $m }/{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}s
# How long ago something happened.
ago-now = adesso
ago-min = { $n } min fa
ago-hours = { $n } h fa
ago-days = { $n ->
    [one] { $n } giorno fa
   *[other] { $n } giorni fa
}

## Common words

# Button in confirmation dialogs.
cancel = Annulla
# Tooltip of an × button that closes a panel.
close = Chiudi
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Mostra in Esplora file
reveal-finder = Mostra nel Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Dischi
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Scegli cartella…
toolbar-scan-parent = Scansiona la cartella superiore
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Interrompi
toolbar-rescan = Scansiona di nuovo
toolbar-show-files = Mostra i file nell'albero
toolbar-treemap = Mappa
toolbar-findings-only = Mostra solo le segnalazioni dell'assistente
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Amministratore
toolbar-admin-waiting = In attesa di conferma…
toolbar-admin-tip = Legge le cartelle protette senza riavviare
search-placeholder = Cerca nei nomi

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Dimensione
# Space the files really take on the disk (clusters), not their length.
mode-allocated = Su disco
mode-files = File

# Tabs above the table.
tab-tree = Albero
tab-top-files = File più grandi
tab-extensions = Estensioni

## Table columns (narrow: about 12 characters)

col-name = Nome
col-size = Dimensione
col-allocated = Su disco
col-files = File
col-folders = Cartelle
# Share of the parent folder, drawn as a bar.
col-percent = % cartella
col-percent-tip-size = Quota della cartella che lo contiene, in base alla dimensione
col-percent-tip-allocated = Quota della cartella che lo contiene, in base allo spazio occupato su disco
col-percent-tip-files = Quota della cartella che lo contiene, in base al numero di file
col-modified = Modificato
col-path = Percorso
col-extension = Estensione

table-scanning = Scansione in corso…
table-unreadable = Impossibile leggere questa cartella
table-unreadable-hint = Riprovare come amministratore
table-unreadable-hint-mac = Consenti l'accesso completo al disco in Impostazioni di Sistema › Privacy e sicurezza, poi esegui di nuovo la scansione
table-no-match = Nessun risultato
table-empty = La cartella è vuota
table-missing = Questa cartella non è stata trovata
table-missing-hint = Potrebbe essere stata spostata o eliminata, oppure il suo disco non è collegato
table-no-findings = L'assistente non ha segnalato nulla qui
# Next to a row while it is being moved to the trash or deleted.
table-deleting = eliminazione…
table-shared-file = Questo file compare in più punti del disco ma è memorizzato una sola volta. La sua dimensione è contata solo in uno di questi punti.
panel-after-scan = Disponibile al termine della scansione
panel-empty = Niente da mostrare qui

## File types (legend of the map, the Extensions tab)

type-video = Video
type-audio = Audio
type-images = Immagini
type-archives = Archivi
type-documents = Documenti
type-code = Codice e testo
type-programs = Programmi
type-data = Database e dischi
type-models = Modelli IA
type-system = Sistema
type-other = Altro

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Evidenzia
map-folder = Cartella
# A block that joins many small files and folders.
map-small-items = Elementi piccoli
map-items = { $n ->
    [one] { $n } elemento
   *[other] { $n } elementi
}
# $share is a percentage like "12.5 %".
map-share = { $share } della mappa

## Status bar

status-scanning = Scansione
status-stopped = Interrotta
status-done = Completata
# Short labels before numbers: "Files 682,904".
status-files = File
status-folders = Cartelle
status-size = Dimensione
status-allocated = Su disco
status-system-volumes = macOS stesso usa altri { $size } per i file di avvio e la memoria. Non è contato nemmeno lo spazio occupato dagli snapshot locali.
status-time = Tempo
# Scan speed.
status-rate = { $n } file/s
elev-waiting = In attesa dell'approvazione dell'amministratore…
elev-queued = Le cartelle protette verranno lette al termine della scansione
elev-reading = Lettura delle cartelle protette…
elev-done = Cartelle protette lette
elev-partial = Alcune cartelle sono ancora protette
elev-declined = Accesso come amministratore negato
# Folders the scan was not allowed to read.
denied-count = { $n } senza accesso
denied-hint-mac = Consentire l'accesso completo al disco in Impostazioni di Sistema › Privacy e sicurezza, poi fare clic per rileggere queste cartelle
denied-hint-reread = Fare clic per rileggere queste cartelle
denied-hint-admin = Fare clic per leggerle come amministratore, senza riavviare
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } liberi su { $total }

## Start screen

start-title = Cosa occupa spazio?
start-subtitle = Scegli un disco o una cartella, oppure trascinala qui
start-volumes = Dischi
start-recent = Cartelle recenti

## Context menu of a row

menu-open = Apri
menu-copy-path = Copia percorso
menu-scan-folder = Scansiona questa cartella
menu-ask-ai = Chiedi all'assistente su questa cartella
menu-trash = Sposta nel Cestino
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Sposta nel Cestino
menu-delete = Elimina definitivamente

## Removing files

remove-trash-title = Spostare nel Cestino?
remove-trash-title-mac = Spostare nel Cestino?
remove-delete-title = Eliminare definitivamente?
# Dialog buttons.
remove-trash-ok = Sposta nel Cestino
remove-trash-ok-mac = Sposta nel Cestino
remove-delete-ok = Elimina
remove-cannot-undo = L'operazione non può essere annullata.
remove-self-warning = Contiene Heft stesso. Dopo la rimozione Heft smetterà di funzionare.
remove-shared-note = Alcuni di questi file sono usati anche da altre cartelle, quindi lo spazio liberato potrebbe essere inferiore alla loro dimensione.
remove-last-copy-warning = Per quanto Heft riesca a vedere, non resterà alcuna copia degli elementi evidenziati.
remove-nothing = Niente da rimuovere: questi percorsi non sono più nella scansione
remove-items = { $n ->
    [one] { $n } elemento
   *[other] { $n } elementi
}
# A notification; $error is the system's message, usually in English.
op-failed = Operazione non riuscita: { $error }
internal-error = Errore interno: { $error }. Heft continua a funzionare; dettagli in { $log }
crash-closed = Heft si è dovuto chiudere a causa di un errore. I dettagli sono in { $log }
crash-no-start = Heft non è riuscito ad avviarsi: { $error }. I dettagli sono in { $log }
crash-folder-left-out = Heft si è chiuso a causa di un errore durante la visualizzazione di { $folder }, quindi si è avviato senza quella cartella. I dettagli sono in { $log }
mac-menu-about = Informazioni su Heft
mac-menu-hide = Nascondi Heft
mac-menu-hide-others = Nascondi altre
mac-menu-show-all = Mostra tutte
mac-menu-quit = Esci da Heft
mac-menu-edit = Modifica
mac-menu-undo = Annulla
mac-menu-redo = Ripeti
mac-menu-cut = Taglia
mac-menu-copy = Copia
mac-menu-paste = Incolla
mac-menu-select-all = Seleziona tutto
mac-menu-window = Finestra
mac-menu-minimize = Riduci a icona
mac-menu-close = Chiudi finestra

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Istantanea · { $age }
snapshot-updating = aggiornamento…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Mostrata dall'istantanea del { $when }.
snapshot-refreshing = Una nuova scansione è in corso in background e la sostituirà al termine.
snapshot-rescan = Scansiona di nuovo per aggiornarla.
snapshot-offer = Le cartelle analizzate sono cambiate sul disco. Aggiornare l'analisi?
# Button.
snapshot-offer-update = Aggiorna

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Build { $build } · Informazioni e aggiornamenti
version-new-tip = Nuova versione disponibile: { $version }
# Small button in the title bar.
version-restart = Nuova versione disponibile: riavvia
version-restarting = Riavvio…
version-restart-waiting = Heft si riavvierà al termine della rimozione…
version-restart-failed = La nuova versione non si è avviata: { $error }. Questa finestra continua a funzionare. Se Heft non si apre la prossima volta, scaricalo di nuovo dalla pagina delle versioni.

## About and updates (the window opened by a click on the version)

upd-stable = Stabile
upd-dev-build = Build di sviluppo
# $kind is upd-stable or upd-dev-build.
upd-current = Versione attuale { $version } · { $kind }
upd-checking = Controllo degli aggiornamenti…
upd-not-checked = Non ancora controllato
# $ago is one of the ago-… texts.
upd-last-checked = Ultimo controllo: { $ago }
upd-check-now = Controlla ora
upd-up-to-date = Heft è aggiornato.
# $error explains why, often in English (network messages).
upd-check-failed = Impossibile controllare gli aggiornamenti: { $error }
upd-check-failing = Ultimo controllo degli aggiornamenti riuscito: { $ago }. Quello più recente non è riuscito: { $error }
upd-new-version = Nuova versione disponibile: { $version }
# $done and $total are sizes.
upd-downloading = Download e verifica della firma… { $done } / { $total }
upd-installed = Versione { $version } installata
upd-replaced = È già installata una versione più recente
upd-restart-hint = Riavviare Heft per usarla. Si riaprirà la stessa cartella.
upd-restart = Riavvia
upd-failed = L'aggiornamento non è stato installato
upd-release-page = Pagina della versione
# Button: download and install the new version.
upd-install = Aggiorna
upd-no-install-build = Avviato da una cartella di build: scaricare la versione manualmente.
upd-no-install-readonly = La cartella del programma non è scrivibile: scaricare la versione manualmente.
upd-no-install-bundle = Non avviato da Heft.app: scaricare la versione manualmente.
upd-no-install = Scaricare la versione manualmente.
upd-download = Scarica
upd-whats-new = Novità di Heft { $version }
# Small labels above version numbers.
upd-current-label = Versione attuale
upd-new-label = Nuova versione
upd-no-notes = Nessuna nota di rilascio.
upd-skip = Salta questa versione
upd-skipped = Saltata: nessun punto sul numero di versione di questa versione
upd-auto = Controlla automaticamente gli aggiornamenti
upd-build = Build { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = chiave pubblica non valida: { $error }
upd-err-signature = firma non valida: { $error }
upd-err-signature-text = firma non valida: non è testo
upd-err-verify = la firma non corrisponde: { $error }
upd-err-manifest = descrizione della versione non valida: { $error }
upd-err-manifest-other = la descrizione della versione è firmata per un altro file
upd-err-address = indirizzo di download imprevisto { $url }
upd-err-file-other = il file è firmato come un altro file
upd-err-too-large = il file è più grande di quanto indica la descrizione della versione
upd-err-size = scaricati { $got } byte, attesi { $want }
upd-err-checksum = la somma di controllo SHA-256 non corrisponde
upd-err-no-build = questa versione non ha una build per questo computer
upd-err-move-old = impossibile spostare da parte la copia in esecuzione: { $error }
upd-err-move-new = impossibile mettere la nuova versione al suo posto: { $error }
upd-err-archive = l'archivio scaricato non contiene Heft.app
# The interface language picker.
lang-label = Lingua
# First item of the list: follow the system. $name is that language's own name.
lang-system = Sistema ({ $name })
mcp-connect-title = Collega al tuo agente IA
mcp-connect-hint = Permette a Claude Code, Codex e ad altri agenti di leggere le scansioni di Heft. Copia il testo di configurazione e incollalo nel tuo agente.
mcp-connect-copy = Copia testo di configurazione
mcp-connect-copied = Copiato. Incollalo nella chat del tuo agente: si collegherà a Heft da solo.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Sicuro
verdict-probably-safe = Probabilmente sicuro
# Needs the person to look before deciding.
verdict-review = Da controllare
verdict-keep = Da tenere
# Heading of the group of findings shown only to explain them.
ai-group-keep = Da lasciare così

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = IA
ai-chip-error = IA · errore
ai-chip-freeable = IA · { $size }
ai-offline-tip = L'assistente non è disponibile. Fare clic per aprire il pannello delle segnalazioni
# Title of the panel with the assistant's findings.
ai-insights = Segnalazioni
ai-chat = Chat
ai-thinking = Ragiono
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } passaggio
   *[other] { $n } passaggi
}
ai-stop = Interrompi
ai-can-free = Spazio recuperabile
ai-nothing-yet = Nessuna segnalazione per ora. L'assistente esamina questa scansione e suggerisce cosa si può rimuovere senza rischi; non elimina mai nulla da solo.
# Main button: the standard analysis.
ai-analyze = Analizza questo disco
ai-analyze-via = Funziona tramite { $via }. I nomi delle cartelle e dei file che legge vengono inviati lì.
# Under the big number of what can be freed.
ai-safe-and-probably = sicuri e probabilmente sicuri
ai-what-takes = Cosa occupa spazio
ai-selected = { $n ->
    [one] { $n } selezionato
   *[other] { $n } selezionati
}
ai-trash-selected = Sposta nel Cestino…
ai-trash-selected-mac = Sposta nel Cestino…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } cartella
   *[other] { $n } cartelle
}
ai-card-after = dopo la rimozione:
ai-card-more = { $n ->
    [one] + { $n } più piccolo
   *[other] + { $n } più piccoli
}
ai-card-read-more = Altro
ai-card-less = Meno
ai-card-show = Mostra
ai-card-ask = Chiedi all'assistente
ai-card-hide = Nascondi
ai-group-hidden = Nascosti
ai-card-restore = Mostra di nuovo
# Status texts.
ai-status-offline = l'assistente non è disponibile
ai-status-starting = avvio dell'assistente
ai-status-nokey = aggiungere una chiave API DeepSeek nelle impostazioni dell'assistente
ai-status-nokey-api = aggiungere una chiave { $provider } nelle impostazioni dell'assistente
ai-waiting = Parte non appena l'assistente è pronto
ai-status-failed = errore nella risposta

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Cosa posso eliminare?
ask-space = Cosa occupa più spazio?
ask-what-folder = Cos'è questa cartella?
ask-folder = Cos'è questa cartella? Posso rimuoverne qualcosa?
# $title is the name of a finding.
ask-group = Parlami meglio del gruppo “{ $title }”: cosa contiene e cosa succede se lo rimuovo?

## The assistant: chat

chat-placeholder = Chiedi all'assistente…
chat-placeholder-queue = Scrivi: parte dopo la risposta…
chat-untitled = Chat senza titolo
chat-new = Nuova chat
chat-settings = Impostazioni dell'assistente
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Impostazioni dell'assistente · memoria { $pct }%
chat-jump-latest = Vai all'ultimo messaggio
chat-opening = Apertura della chat…
chat-intro-title = Come posso essere utile?
chat-intro-body = L'assistente vede questa scansione: dimensioni delle cartelle, tipi ed età dei file. Si limita a consigliare: eliminare resta sempre una scelta dell'utente.
chat-queue-held = In coda, non inviato: la risposta è stata interrotta
chat-queue-unsent = In coda, non ancora inviato
chat-queue-waiting = In coda: parte dopo la risposta
chat-send = Invia
# Small button: put the queued message into the running answer.
chat-queue-now = Ora
chat-queue-now-tip = Aggiungi alla risposta in corso
chat-send-tip = Invia (Enter); Shift+Enter: a capo
chat-copied = Copiato
chat-stopped = Interrotto
chat-compacting = Riduzione della memoria della conversazione…
chat-compacted = Memoria della conversazione ridotta
chat-compact-failed = Impossibile ridurre la memoria della conversazione
chat-not-saved = Non ancora salvata ({ $error }). Heft continua a provare. Se lo chiudi adesso, questa chat o una nuova chiave potrebbero andare perse.
chat-open-failed = Impossibile aprire questa chat: { $error }
chat-open-elsewhere = Questa chat è aperta in un'altra finestra di Heft. Continuala lì.
chat-changed-elsewhere = Questa chat è stata continuata in un'altra finestra di Heft. Riavvia Heft per aprirla qui.
# Labels in the developer details of a tool call.
chat-tool = Strumento
chat-request = Richiesta
chat-result = Risultato
chat-no-result = (nessun risultato)
chat-running = in corso…
# Error cards in the chat.
err-nokey-title = L'assistente ha bisogno di una chiave DeepSeek
err-nokey-body = Incollare la chiave nelle impostazioni dell'assistente: viene salvata in forma cifrata per questo utente.
err-nokey-action = Aggiungi la chiave
err-network-title = Nessuna connessione a DeepSeek
err-network-body = La richiesta non è andata a buon fine. Controllare la connessione e riprovare.
err-other-title = Qualcosa è andato storto
err-other-body = L'assistente non è riuscito a completare questa risposta.
err-retry = Riprova
err-details = Dettagli per sviluppatori
err-hide-details = Nascondi dettagli
err-provider-any = provider di IA
err-nokey-title-api = L'assistente ha bisogno di una chiave { $provider }
err-key-refused-title = { $provider } non ha accettato la chiave
err-key-refused-body = Incolla la chiave corretta nelle impostazioni dell'assistente.
err-balance-title = { $provider }: credito esaurito sull'account
err-balance-body = Ricarica l'account sul sito del provider, poi riprova.
err-balance-action = Ricarica
err-limit-title = { $who } non può rispondere ora
err-limit-body = Il limite è esaurito oppure il servizio è occupato. Attendi un po' e riprova.
err-network-title-api = Nessuna connessione a { $provider }
err-signin-title = { $agent } richiede di accedere di nuovo
err-signin-body = Apri { $agent }, accedi, poi riprova.
err-agent-title = { $agent } non è riuscito a rispondere

## The assistant: list of chats and settings

chats-title = Chat
chats-removed = Chat rimossa dall'elenco
chats-undo = Annulla
chats-empty = Nessuna chat per ora
chats-busy = Le altre chat si aprono al termine della risposta
settings-key = Chiave DeepSeek
settings-key-store-win = Salvata in forma cifrata per questo utente di Windows (DPAPI); non viene mai mostrata di nuovo né inviata a nessun altro tranne DeepSeek.
settings-key-store-mac = Salvata nel Portachiavi di macOS; non viene mai mostrata di nuovo né inviata a nessun altro tranne DeepSeek.
settings-key-store-other = Salvata nella cartella dati di Heft per questo utente; non viene mai inviata a nessun altro tranne DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Chiave salvata
settings-key-remove = Rimuovi chiave
settings-key-save = Salva
settings-starting = L'assistente si sta avviando…
settings-key-checking = Verifica della chiave con DeepSeek…
settings-key-ok = La chiave funziona.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = La chiave funziona. Saldo: { $balance }
settings-key-rejected = DeepSeek non ha accettato questa chiave. Rimuoverla e incollare quella giusta.
settings-key-offline = Impossibile contattare DeepSeek per verificare la chiave; è stata salvata.
settings-key-no-balance = La chiave funziona, ma sull'account non è rimasto credito ({ $balance }). Ricaricalo, altrimenti le domande non andranno a buon fine.
settings-key-not-stored = Impossibile salvare la chiave: { $error }
settings-key-unreadable = Impossibile leggere la chiave salvata in precedenza. Incollala di nuovo.
settings-key-change-lost = L'ultima modifica alla chiave API non è stata salvata ({ $error }) e andrà persa alla chiusura di Heft. Apri le impostazioni dell'assistente, rimuovi la chiave e inseriscila di nuovo. Se macOS chiede l'accesso al Portachiavi, consentilo.
settings-key-none = Funziona senza chiave
settings-key-optional = Lascia vuoto se il server non richiede una chiave.
settings-engine-failed = Questa parte dell'assistente non è riuscita ad avviarsi, quindi per ora non è possibile usare una chiave. Riavvia Heft per riprovare. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Ottieni una chiave su platform.deepseek.com
settings-model = Modello
# How long the model thinks before answering.
settings-reasoning = Ragionamento
effort-default = Predefinito
effort-off = Disattivato
effort-low = Basso
effort-high = Alto
effort-max = Massimo
settings-actions = Azioni
settings-details = Mostra sempre i dettagli (richieste e risultati)
settings-memory = Memoria
# $pct is a whole number of percent.
settings-memory-used = Questa chat usa il { $pct }%
settings-memory-hint = Quando si riempie, l'assistente riduce da solo la conversazione.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Esamino il disco nel suo insieme
act-overview-done = Esaminato il disco nel suo insieme
act-list-run = Esploro { $path }
act-list-done = Esplorato { $path }
act-describe-run = Analizzo { $path }
act-describe-done = Analizzato { $path }
act-find-run = Cerco { $what }
act-find-done = Cercato { $what }
act-find-files-run = Cerco tra i file
act-find-files-done = Cercato tra i file
act-detect-run = Controllo cache, build e file temporanei
act-detect-done = Controllati cache, build e file temporanei
act-query-run = Calcolo sui dati della scansione
act-query-done = Calcolato sui dati della scansione
act-look-run = Guardo la mappa di { $path }
act-look-done = Guardata la mappa di { $path }
act-look-disk-run = Guardo la mappa del disco
act-look-disk-done = Guardata la mappa del disco
act-image-run = Analizzo l'immagine
act-image-done = Analizzata l'immagine
act-apps-run = Controllo i programmi installati
act-apps-done = Controllati i programmi installati
act-web-search-run = Cerco sul web: “{ $query }”
act-web-search-done = Cercato sul web: “{ $query }”
act-web-read-run = Leggo { $host }
act-web-read-done = Letto { $host }
act-flag-run = Segnalo: { $title }
act-flag-done = Segnalato: { $title }
act-unflag-run = Tolgo la segnalazione: { $title }
act-unflag-done = Tolta la segnalazione: { $title }
act-highlight-run = Evidenzio { $path }
act-highlight-done = Evidenziato { $path }
act-summary-run = Scrivo il riepilogo
act-summary-done = Scritto il riepilogo
act-tip-run = Scrivo un suggerimento
act-tip-done = Lasciato un suggerimento
act-clear-run = Rimuovo le mie segnalazioni
act-clear-done = Rimosse le mie segnalazioni
act-skill-run = Apro la guida all'analisi del disco
act-skill-done = Aperta la guida all'analisi del disco
act-read-run = Leggo un file
act-read-done = Letto un file
# $name is a tool's technical name.
act-other-run = Lavoro…
act-other-done = Eseguito { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Non riuscito: { $action }
act-thinking-run = Ragiono…
act-thinking-done = Ho ragionato
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } azione
   *[other] { $n } azioni
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = File di build
detect-build-consequence = vengono ricreati alla prossima build del progetto; la prima build sarà più lenta
detect-deps-title = Dipendenze dei progetti (node_modules, venv)
detect-deps-consequence = si ripristinano con npm install o pip install nel progetto
detect-pkg-cache-title = Cache dei gestori di pacchetti
detect-pkg-cache-consequence = i pacchetti vengono scaricati di nuovo quando servono
detect-app-cache-title = Cache di browser e app
detect-app-cache-consequence = le app le ricreano; chiudere prima l'app
detect-temp-title = File temporanei
detect-temp-consequence = nessuna conseguenza; i file in uso vengono saltati
detect-logs-title = File di log
detect-logs-consequence = servono solo per la diagnosi dei problemi
detect-dumps-title = Dump di arresto anomalo
detect-dumps-consequence = servono solo agli sviluppatori che analizzano vecchi arresti anomali
detect-old-downloads-title = Vecchi programmi di installazione e immagini disco in Download
detect-old-downloads-consequence = da scaricare di nuovo se serve reinstallare
detect-big-old-title = File grandi non toccati da oltre un anno
detect-big-old-consequence = dipende dal file: controllarli uno per uno
detect-extra-copies-title = File grandi che sembrano copie in più
detect-extra-copies-consequence = ne resta una copia ciascuno; sono stati confrontati solo nomi e dimensioni, quindi apri un file prima di rimuoverlo
detect-last-copies-consequence = per alcuni Heft non ha trovato nessuna copia che resterebbe; sono stati confrontati solo nomi e dimensioni, quindi controlla di avere un'altra copia prima di rimuoverli
detect-old-archives-title = Vecchi archivi in Download
detect-old-archives-consequence = potrebbero essere l'unica copia di foto, backup o lavoro: guarda prima cosa contengono
detect-win-update-title = Aggiornamenti di Windows scaricati
detect-win-update-consequence = Windows scarica di nuovo gli aggiornamenti di cui ha ancora bisogno
detect-recycle-title = Cestino
detect-recycle-title-mac = Cestino
detect-recycle-consequence = i file eliminati non potranno più essere ripristinati
detect-system-files-title = File di ibernazione e di paging
detect-system-files-consequence = gestiti dal sistema; ridurli dalle impostazioni di sistema, mai eliminarli
detect-models-title = Pesi di modelli IA
detect-models-consequence = i modelli andranno scaricati di nuovo (spesso molti GB)
detect-vm-title = Macchine virtuali e dischi Docker
detect-vm-consequence = tutto ciò che è dentro la macchina virtuale o il container andrà perso
detect-games-title = Librerie di giochi
detect-games-consequence = i giochi andranno scaricati di nuovo; disinstallarli dal launcher
detect-old-system-title = Installazione precedente di Windows
detect-old-system-consequence = non sarà più possibile tornare al Windows precedente; rimuoverla con Pulizia disco
detect-backups-title = Backup dei dispositivi
detect-backups-consequence = il backup andrà perso; tenere il più recente
detect-other-title = Altro

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = File di build di Rust
demo-rust-reason = File compilati dei progetti Rust (cartelle target accanto a Cargo.toml). Cargo li scrive a ogni build e può sempre ricrearli; le cache incrementali crescono senza limite nel corso dei mesi.
demo-rust-consequence = ricreati alla prossima cargo build, che stavolta richiede più tempo
demo-tools-title = Cache degli strumenti
demo-tools-reason = Cache di Python, test runner e bundler web. Ogni strumento le riempie di nuovo alla prossima esecuzione.
demo-tools-consequence = la prima esecuzione di ogni strumento è un po' più lenta
demo-node-title = Dipendenze di Node.js
demo-node-reason = Pacchetti npm installati dei progetti JavaScript. npm install li ripristina da package-lock.json, ma un vecchio progetto potrebbe non installarsi più correttamente.
demo-node-consequence = eseguire npm install nel progetto prima di riprendere a lavorarci
demo-venv-title = Ambienti virtuali Python
demo-venv-reason = Installazioni Python separate con i pacchetti di un progetto. Si ricreano da requirements o pyproject, al costo di un download.
demo-venv-consequence = ricreare con uv sync o pip install -r requirements.txt
demo-dist-title = File di build e di release
demo-dist-reason = Cartelle che di solito contengono file generati, ma a volte l'unica copia di una build di release. Guardare dentro prima di rimuovere.
demo-dist-consequence = ricreati dalla build del progetto, se compila ancora
demo-git-title = Cronologia Git
demo-git-reason = La cronologia completa di ogni repository. Rimuovendola si perde ogni commit di cui non è stato fatto il push.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } di questa cartella
demo-summary-build = { $n ->
    [one] File di build e dipendenze di { $n } progetto, sparsi in molte cartelle
   *[other] File di build e dipendenze di { $n } progetti, sparsi in molte cartelle
}
demo-largest-label = file più grande
demo-largest-note = Il singolo file più grande di questa scansione.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Si libera eseguendo cargo clean in ogni progetto.
demo-tip-sort = Passare a “Su disco” per vedere cosa occupa davvero il disco.
demo-status = controllo delle cache in AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = L'assistente funziona tramite
settings-via-auto = Automatico
settings-via-auto-hint = Una chiave salvata qui ha la precedenza; senza chiave, Claude Code o Codex se installati e con accesso effettuato.
settings-via-key = Chiave API
settings-via-detecting = ricerca…
settings-via-missing = non installato
settings-via-signed-out = accesso non effettuato
settings-agent-model = Modello
settings-agent-default = predefinito dell'agente
settings-recommended = consigliato
settings-agent-other = Altro modello (Invio per usarlo)
settings-agent-note = Funziona con il tuo abbonamento a { $agent } e i suoi limiti. Heft gli dà solo i propri strumenti e la ricerca sul web: nessun comando, nessun file, nulla viene eliminato.
settings-provider = Provider
settings-provider-custom = Compatibile con OpenAI
settings-api-base = Indirizzo (URL base), Invio per salvare
settings-api-base-bad = Questo indirizzo non può essere usato. Deve iniziare con https://. Un indirizzo http:// funziona solo per questo computer e la tua rete locale.
settings-api-base-missing = Scrivi prima l'indirizzo del server, per esempio http://localhost:11434/v1.
settings-api-model = Modello, Invio per salvare
settings-api-key = Chiave { $provider }
settings-api-key-store-win = Salvata in forma cifrata per questo utente di Windows (DPAPI); non viene mai mostrata di nuovo né inviata a nessun altro tranne { $provider }.
settings-api-key-store-mac = Salvata nel Portachiavi di macOS; non viene mai mostrata di nuovo né inviata a nessun altro tranne { $provider }.
settings-api-key-store-other = Salvata nella cartella dati di Heft per questo utente; non viene mai inviata a nessun altro tranne { $provider }.
settings-api-key-checking = Verifica della chiave con { $provider }…
settings-api-key-rejected = { $provider } non ha accettato questa chiave. Rimuovila e incolla quella giusta.
settings-api-key-offline = Impossibile contattare { $provider } per verificare la chiave; è stata salvata.
settings-api-key-get = Ottieni una chiave { $provider }
err-nokey-agents = Oppure installa Claude Code o Codex e accedi: l'assistente lo userà senza chiave.
settings-via-unsupported = non supportato
agent-unsupported = Questa installazione di { $agent } non è supportata: Heft non può limitarla. Aggiornala o scegli un'altra opzione nelle impostazioni dell'assistente.
settings-models-refresh = Aggiorna l'elenco
settings-models-refreshing = aggiornamento dell'elenco…
settings-models-more = Altri modelli: { $n }. Cercalo qui sotto (Invio per scegliere)
settings-model-use = Usa «{ $name }»
drive-reading = Lettura…
drive-unavailable = Non disponibile al momento
opening-folder = Apertura di { $path }…
elev-failed = L'accesso come amministratore non è partito. Riprova
elev-restart = Riavvia Heft per completare l'aggiornamento, poi riprova
item-gone = Questo elemento non è più sul disco. È stato rimosso dall'elenco
remove-admin-title = Servono i diritti di amministratore
remove-admin-trash = Windows non consente a Heft di rimuovere questo elemento senza i diritti di amministratore. Spostarlo nel Cestino come amministratore?
remove-admin-delete = Windows non consente a Heft di rimuovere questo elemento senza i diritti di amministratore. Eliminarlo definitivamente come amministratore? L'operazione non può essere annullata.
remove-admin-ok = Rimuovi come amministratore
remove-other-disk = Non rimosso: questa cartella porta a un altro disco o a una cartella di sistema, e tutto il suo contenuto verrebbe eliminato. Heft non ne ha contato il contenuto
refused-bin-name = Windows non può spostare questo elemento nel Cestino a causa del suo nome o del nome di una cartella che lo contiene. Per rimuoverlo, fai clic con il pulsante destro e scegli «Elimina definitivamente»
refused-shell-name = Windows non può aprire questo elemento: il suo nome, o il nome di una cartella che lo contiene, termina con un punto o uno spazio oppure è riservato dal sistema
refused-unclear-name = il nome contiene caratteri che Windows non sa gestire, oppure non si distingue da quello di un altro elemento qui. Non è stato modificato nulla
refused-mount = un altro disco è collegato all'interno di questa cartella: { $path }. Scollegalo prima, altrimenti tutto il suo contenuto verrebbe eliminato
refused-mac-trash = { $error } Se macOS non consente a Heft di rimuovere questo elemento, spostalo nel Cestino dal Finder
err-setup-title = L'assistente non può avviarsi
err-setup-settings = Apri le impostazioni
agent-missing = { $agent } non è stato trovato su questo computer. Installalo e accedi, poi riprova, oppure scegli un'altra opzione nelle impostazioni.
agent-signed-out = Non hai effettuato l'accesso a { $agent }. Apri { $agent } una volta e accedi, poi riprova, oppure scegli un'altra opzione nelle impostazioni.
snapshot-lost = cartella non disponibile
snapshot-lost-tip = Impossibile leggere la cartella: il suo disco potrebbe essere scollegato. Collegalo e premi F5; nel frattempo viene mostrata l'ultima scansione.
remove-size-folder = { $n ->
    [one] { $size } su disco, { $n } file
   *[other] { $size } su disco, { $n } file
}
remove-warn-system = Il sistema e i tuoi programmi hanno bisogno di questa cartella. Senza di essa potrebbero smettere di funzionare.
remove-warn-system-file = Il sistema gestisce questo file da sé. Non eliminarlo a mano.
remove-warn-git = Qui è conservata la cronologia di un progetto. Il lavoro che non è stato caricato altrove andrà perso.
remove-warn-browser = Qui sono conservati i segnalibri, le password, la cronologia e gli accessi di un browser.
remove-warn-installer = I programmi installati ne hanno bisogno per essere riparati, aggiornati o disinstallati.
remove-warn-keep = Heft consiglia di conservare questa cartella: qualcosa ne ha ancora bisogno.
remove-binned = { $size } spostati nel Cestino. Lo spazio si libera quando il Cestino viene svuotato.
remove-binned-mac = { $size } spostati nel Cestino. Lo spazio si libera quando il Cestino viene svuotato.
remove-bin-open = Apri il Cestino
remove-bin-open-mac = Apri il Cestino
remove-bin-refuse = Questo elemento è già nel Cestino. Svuota il Cestino per liberare lo spazio.
remove-bin-refuse-mac = Questo elemento è già nel Cestino. Svuota il Cestino per liberare lo spazio.
ai-bin-hint = Svuota il Cestino per liberare questo spazio.
ai-bin-hint-mac = Svuota il Cestino per liberare questo spazio.
remove-failed = Non rimossi: { $n } su { $total }
remove-partial = alcuni dei suoi file potrebbero essere già stati eliminati ({ $error }). Esegui di nuovo la scansione per vedere cosa resta.
remove-at-least = almeno { $size }
remove-uncounted-warning = Heft non ha contato tutto ciò che c'è qui: verrà rimosso più di quanto mostrato.
refused-protected = è un intero disco oppure contiene Windows, i programmi installati o i profili utente. Heft non lo rimuove come amministratore. Non è stato modificato nulla
remove-admin-needed = Elementi da rimuovere con diritti di amministratore: { $n }
remove-admin-continue = Continua…
remove-failed-internal = errore interno
ai-removing = Rimozione di { $n } su { $total }…
close-removing = { $n ->
    [one] { $n } elemento è ancora in fase di rimozione. Heft si chiuderà al termine. Chiudilo di nuovo per chiuderlo subito.
   *[other] { $n } elementi sono ancora in fase di rimozione. Heft si chiuderà al termine. Chiudilo di nuovo per chiuderlo subito.
}
restart-removing = { $n ->
    [one] { $n } elemento è ancora in fase di rimozione. Heft si riavvierà al termine.
   *[other] { $n } elementi sono ancora in fase di rimozione. Heft si riavvierà al termine.
}
