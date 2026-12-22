### Heft — français. Traduction de en.ftl, la langue source ; les clés sont les mêmes.
### Format: Fluent (https://projectfluent.org). How to translate: docs/TRANSLATING.md.
### { $name } is a placeholder: keep it as is, move it where your language needs it.
### Plurals: { $n -> [one] … *[other] … } with your language's CLDR forms; tools/check-locales says which.

## Numbers, sizes, dates

# Size units (binary: 1 KB = 1024 B). Short, as in file managers.
unit-b = o
unit-kb = Ko
unit-mb = Mo
unit-gb = Go
unit-tb = To
# Toolbar button: pick the unit for each value by itself.
unit-auto = Auto
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }{" "}%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }/{ $m }/{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}s
# How long ago something happened.
ago-now = à l’instant
ago-min = il y a { $n } min
ago-hours = il y a { $n } h
ago-days = { $n ->
    [one] il y a { $n } jour
    [many] il y a { $n } de jours
   *[other] il y a { $n } jours
}

## Common words

# Button in confirmation dialogs.
cancel = Annuler
# Tooltip of an × button that closes a panel.
close = Fermer
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Afficher dans l’Explorateur
reveal-finder = Afficher dans le Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Disques
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Choisir un dossier…
toolbar-scan-parent = Analyser le dossier parent
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Arrêter
toolbar-rescan = Réanalyser
toolbar-show-files = Afficher les fichiers dans l’arborescence
toolbar-treemap = Carte
toolbar-findings-only = Afficher uniquement les signalements de l’assistant
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Administrateur
toolbar-admin-waiting = En attente de validation…
toolbar-admin-tip = Lire les dossiers protégés sans redémarrer
search-placeholder = Rechercher un nom

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Taille
# Space the files really take on the disk (clusters), not their length.
mode-allocated = Sur disque
mode-files = Fichiers

# Tabs above the table.
tab-tree = Arborescence
tab-top-files = Plus gros fichiers
tab-extensions = Extensions

## Table columns (narrow: about 12 characters)

col-name = Nom
col-size = Taille
col-allocated = Sur disque
col-files = Fichiers
col-folders = Dossiers
# Share of the parent folder, drawn as a bar.
col-percent = % du parent
col-percent-tip-size = Part du dossier qui le contient, selon la taille
col-percent-tip-allocated = Part du dossier qui le contient, selon l’espace occupé sur le disque
col-percent-tip-files = Part du dossier qui le contient, selon le nombre de fichiers
col-modified = Modifié le
col-path = Chemin
col-extension = Extension

table-scanning = Analyse en cours…
table-unreadable = Impossible de lire ce dossier
table-unreadable-hint = Réessayez en tant qu’administrateur
table-unreadable-hint-mac = Autorisez l’accès complet au disque dans Réglages Système › Confidentialité et sécurité, puis relancez l’analyse
table-no-match = Aucun résultat pour cette recherche
table-empty = Ce dossier est vide
table-missing = Ce dossier est introuvable
table-missing-hint = Il a peut-être été déplacé ou supprimé, ou son disque n’est pas connecté
table-no-findings = L’assistant n’a rien signalé ici
# Next to a row while it is being moved to the trash or deleted.
table-deleting = suppression…
table-shared-file = Ce fichier apparaît à plusieurs endroits du disque mais n’est stocké qu’une seule fois. Sa taille n’est comptée que pour l’un de ces endroits.
panel-after-scan = Disponible à la fin de l’analyse
panel-empty = Rien à afficher ici

## File types (legend of the map, the Extensions tab)

type-video = Vidéo
type-audio = Audio
type-images = Images
type-archives = Archives
type-documents = Documents
type-code = Code et texte
type-programs = Programmes
type-data = Bases de données et disques
type-models = Modèles d’IA
type-system = Système
type-other = Autres

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Surbrillance
map-folder = Dossier
# A block that joins many small files and folders.
map-small-items = Petits éléments
map-items = { $n ->
    [one] { $n } élément
    [many] { $n } d’éléments
   *[other] { $n } éléments
}
# $share is a percentage like "12.5 %".
map-share = { $share } de la carte

## Status bar

status-scanning = Analyse
status-stopped = Arrêtée
status-done = Terminée
# Short labels before numbers: "Files 682,904".
status-files = Fichiers
status-folders = Dossiers
status-size = Taille
status-allocated = Sur disque
status-system-volumes = macOS utilise lui-même { $size } de plus pour les fichiers de démarrage et la mémoire. L’espace occupé par les instantanés locaux n’est pas compté non plus.
status-time = Durée
# Scan speed.
status-rate = { $n } fichiers/s
elev-waiting = En attente de la validation administrateur…
elev-queued = Les dossiers protégés seront lus à la fin de l’analyse
elev-reading = Lecture des dossiers protégés…
elev-done = Dossiers protégés lus
elev-partial = Certains dossiers sont toujours protégés
elev-declined = Accès administrateur refusé
# Folders the scan was not allowed to read.
denied-count = { $n ->
    [one] { $n } inaccessible
    [many] { $n } d’inaccessibles
   *[other] { $n } inaccessibles
}
denied-hint-mac = Autorisez l’accès complet au disque dans Réglages Système › Confidentialité et sécurité, puis cliquez pour relire ces dossiers
denied-hint-reread = Cliquez pour relire ces dossiers
denied-hint-admin = Cliquez pour les lire en tant qu’administrateur, sans redémarrer
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } libres sur { $total }

## Start screen

start-title = Qu’est-ce qui prend de la place ?
start-subtitle = Choisissez un disque ou un dossier, ou déposez-en un ici
start-volumes = Disques
start-recent = Dossiers récents

## Context menu of a row

menu-open = Ouvrir
menu-copy-path = Copier le chemin
menu-scan-folder = Analyser ce dossier
menu-ask-ai = Interroger l’assistant sur ce dossier
menu-trash = Mettre à la corbeille
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Mettre à la corbeille
menu-delete = Supprimer définitivement

## Removing files

remove-trash-title = Mettre à la corbeille ?
remove-trash-title-mac = Mettre à la corbeille ?
remove-delete-title = Supprimer définitivement ?
# Dialog buttons.
remove-trash-ok = Mettre à la corbeille
remove-trash-ok-mac = Mettre à la corbeille
remove-delete-ok = Supprimer
remove-cannot-undo = Cette action est irréversible.
remove-self-warning = Cela inclut Heft lui-même. Heft ne fonctionnera plus après la suppression.
remove-shared-note = Certains de ces fichiers sont aussi utilisés depuis d’autres dossiers ; l’espace libéré peut donc être inférieur à leur taille.
remove-last-copy-warning = D’après ce que Heft peut voir, aucune copie des éléments en surbrillance ne subsistera.
remove-nothing = Rien à supprimer : ces chemins ne figurent plus dans l’analyse
remove-items = { $n ->
    [one] { $n } élément
    [many] { $n } d’éléments
   *[other] { $n } éléments
}
# A notification; $error is the system's message, usually in English.
op-failed = Échec de l’opération : { $error }
internal-error = Erreur interne : { $error }. Heft continue de fonctionner ; détails dans { $log }
crash-closed = Heft a dû se fermer à cause d’une erreur. Détails dans { $log }
crash-no-start = Heft n’a pas pu démarrer : { $error }. Détails dans { $log }
crash-folder-left-out = Heft s’est fermé à cause d’une erreur pendant l’affichage de { $folder } ; il a donc démarré sans ce dossier. Détails dans { $log }
mac-menu-about = À propos de Heft
mac-menu-hide = Masquer Heft
mac-menu-hide-others = Masquer les autres
mac-menu-show-all = Tout afficher
mac-menu-quit = Quitter Heft
mac-menu-edit = Édition
mac-menu-undo = Annuler
mac-menu-redo = Rétablir
mac-menu-cut = Couper
mac-menu-copy = Copier
mac-menu-paste = Coller
mac-menu-select-all = Tout sélectionner
mac-menu-window = Fenêtre
mac-menu-minimize = Placer dans le Dock
mac-menu-close = Fermer la fenêtre

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Instantané · { $age }
snapshot-updating = mise à jour…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Affichage de l’instantané du { $when }.
snapshot-refreshing = Une nouvelle analyse s’exécute en arrière-plan et le remplacera à la fin.
snapshot-rescan = Réanalysez pour le mettre à jour.
snapshot-offer = Des dossiers analysés ont changé sur le disque. Mettre à jour l’analyse ?
# Button.
snapshot-offer-update = Mettre à jour

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Build { $build } · À propos et mises à jour
version-new-tip = Nouvelle version disponible : { $version }
# Small button in the title bar.
version-restart = Nouvelle version : redémarrer
version-restarting = Redémarrage…
version-restart-waiting = Heft redémarrera une fois la suppression terminée…
version-restart-failed = La nouvelle version n’a pas démarré : { $error }. Cette fenêtre continue de fonctionner. Si Heft ne s’ouvre pas la prochaine fois, téléchargez-le de nouveau depuis la page des versions.

## About and updates (the window opened by a click on the version)

upd-stable = Stable
upd-dev-build = Version de développement
# $kind is upd-stable or upd-dev-build.
upd-current = Version actuelle { $version } · { $kind }
upd-checking = Recherche de mises à jour…
upd-not-checked = Pas encore vérifié
# $ago is one of the ago-… texts.
upd-last-checked = Dernière vérification : { $ago }
upd-check-now = Vérifier maintenant
upd-up-to-date = Heft est à jour.
# $error explains why, often in English (network messages).
upd-check-failed = Impossible de rechercher les mises à jour : { $error }
upd-check-failing = Dernière recherche de mises à jour réussie : { $ago }. La plus récente a échoué : { $error }
upd-new-version = Nouvelle version disponible : { $version }
# $done and $total are sizes.
upd-downloading = Téléchargement et vérification de la signature… { $done } / { $total }
upd-installed = Version { $version } installée
upd-replaced = Une version plus récente est déjà installée
upd-restart-hint = Redémarrez Heft pour l’utiliser. Le même dossier sera rouvert.
upd-restart = Redémarrer
upd-failed = La mise à jour n’a pas été installée
upd-release-page = Page de la version
# Button: download and install the new version.
upd-install = Mettre à jour
upd-no-install-build = Lancé depuis un dossier de compilation : téléchargez la version manuellement.
upd-no-install-readonly = Le dossier du programme n’est pas accessible en écriture : téléchargez la version manuellement.
upd-no-install-bundle = Non lancé depuis Heft.app : téléchargez la version manuellement.
upd-no-install = Téléchargez la version manuellement.
upd-download = Télécharger
upd-whats-new = Nouveautés de Heft { $version }
# Small labels above version numbers.
upd-current-label = Version actuelle
upd-new-label = Nouvelle version
upd-no-notes = Aucune note de version.
upd-skip = Ignorer cette version
upd-skipped = Ignorée : cette version ne sera plus signalée
upd-auto = Rechercher les mises à jour automatiquement
upd-build = Build { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = clé publique non valide : { $error }
upd-err-signature = signature non valide : { $error }
upd-err-signature-text = signature non valide : ce n’est pas du texte
upd-err-verify = la signature ne correspond pas : { $error }
upd-err-manifest = description de la version non valide : { $error }
upd-err-manifest-other = la description de la version est signée pour un autre fichier
upd-err-address = adresse de téléchargement inattendue { $url }
upd-err-file-other = le fichier est signé comme un autre fichier
upd-err-too-large = le fichier est plus volumineux que ne l’indique la description de la version
upd-err-size = { $got } octets téléchargés, { $want } attendus
upd-err-checksum = la somme de contrôle SHA-256 ne correspond pas
upd-err-no-build = cette version n’a pas de build pour cet ordinateur
upd-err-move-old = impossible de mettre de côté la copie en cours d’exécution : { $error }
upd-err-move-new = impossible de mettre la nouvelle version en place : { $error }
upd-err-archive = l’archive téléchargée ne contient pas Heft.app
# The interface language picker.
lang-label = Langue
# First item of the list: follow the system. $name is that language's own name.
lang-system = Système ({ $name })
mcp-connect-title = Connecter à votre agent IA
mcp-connect-hint = Permet à Claude Code, Codex et à d’autres agents de lire les analyses de Heft. Copiez le texte de configuration et collez-le dans votre agent.
mcp-connect-copy = Copier le texte de configuration
mcp-connect-copied = Copié. Collez-le dans la conversation de votre agent : il se connectera seul à Heft.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Sans risque
verdict-probably-safe = Plutôt sans risque
# Needs the person to look before deciding.
verdict-review = À vérifier
verdict-keep = À garder
# Heading of the group of findings shown only to explain them.
ai-group-keep = À laisser en place

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = IA
ai-chip-error = IA · erreur
ai-chip-freeable = IA · { $size }
ai-offline-tip = L’assistant n’est pas disponible. Cliquez pour ouvrir le panneau des signalements
# Title of the panel with the assistant's findings.
ai-insights = Signalements
ai-chat = Discussion
ai-thinking = Réflexion
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } étape
    [many] { $n } d’étapes
   *[other] { $n } étapes
}
ai-stop = Arrêter
ai-can-free = Libérable
ai-nothing-yet = Rien n’est signalé pour l’instant. L’assistant examine cette analyse et propose ce qui peut être supprimé sans risque ; il ne supprime jamais rien lui-même.
# Main button: the standard analysis.
ai-analyze = Analyser ce disque
ai-analyze-via = Fonctionne via { $via }. Les noms des dossiers et fichiers qu’il lit y sont envoyés.
# Under the big number of what can be freed.
ai-safe-and-probably = sans risque ou plutôt sans risque
ai-what-takes = Ce qui prend de la place
ai-selected = { $n ->
    [one] { $n } sélectionné
    [many] { $n } sélectionnés
   *[other] { $n } sélectionnés
}
ai-trash-selected = Mettre à la corbeille…
ai-trash-selected-mac = Mettre à la corbeille…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } dossier
    [many] { $n } de dossiers
   *[other] { $n } dossiers
}
ai-card-after = après suppression :
ai-card-more = { $n ->
    [one] + { $n } plus petit
    [many] + { $n } de plus petits
   *[other] + { $n } plus petits
}
ai-card-read-more = Plus
ai-card-less = Moins
ai-card-show = Afficher
ai-card-ask = Demander à l’assistant
ai-card-hide = Masquer
ai-group-hidden = Masquées
ai-card-restore = Afficher de nouveau
# Status texts.
ai-status-offline = l’assistant n’est pas disponible
ai-status-starting = démarrage de l’assistant
ai-status-nokey = ajoutez une clé API DeepSeek dans les réglages de l’assistant
ai-status-nokey-api = ajoutez une clé { $provider } dans les réglages de l’assistant
ai-waiting = Démarrage dès que l’assistant est prêt
ai-status-failed = la réponse a échoué

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Que puis-je supprimer ?
ask-space = Qu’est-ce qui prend le plus de place ?
ask-what-folder = À quoi sert ce dossier ?
ask-folder = À quoi sert ce dossier, et puis-je en supprimer une partie ?
# $title is the name of a finding.
ask-group = Parlez-moi davantage du groupe « { $title } » : que contient-il et que se passe-t-il si je le supprime ?

## The assistant: chat

chat-placeholder = Posez une question à l’assistant…
chat-placeholder-queue = Écrivez : le message partira après la réponse…
chat-untitled = Discussion sans titre
chat-new = Nouvelle discussion
chat-settings = Réglages de l’assistant
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Réglages de l’assistant · mémoire { $pct }{" "}%
chat-jump-latest = Aller au dernier message
chat-opening = Ouverture de la discussion…
chat-intro-title = Comment puis-je vous aider ?
chat-intro-body = L’assistant voit cette analyse : tailles des dossiers, types et âge des fichiers. Il ne fait que des recommandations ; la suppression reste toujours votre décision.
chat-queue-held = En attente, non envoyé : la réponse a été interrompue
chat-queue-unsent = En attente, pas encore envoyé
chat-queue-waiting = En attente : partira après la réponse
chat-send = Envoyer
# Small button: put the queued message into the running answer.
chat-queue-now = Maintenant
chat-queue-now-tip = L’ajouter à la réponse en cours
chat-send-tip = Envoyer (Entrée) ; Maj+Entrée : nouvelle ligne
chat-copied = Copié
chat-stopped = Arrêtée
chat-compacting = Réduction de la mémoire de la discussion…
chat-compacted = Mémoire de la discussion réduite
chat-compact-failed = Impossible de réduire la mémoire de la discussion
chat-not-saved = Pas encore enregistrée ({ $error }). Heft continue d’essayer. Si vous le fermez maintenant, cette conversation ou une nouvelle clé risque d’être perdue.
chat-open-failed = Impossible d’ouvrir cette conversation : { $error }
chat-open-elsewhere = Cette conversation est ouverte dans une autre fenêtre de Heft. Poursuivez-la là-bas.
chat-changed-elsewhere = Cette conversation a été poursuivie dans une autre fenêtre de Heft. Redémarrez Heft pour l’ouvrir ici.
# Labels in the developer details of a tool call.
chat-tool = Outil
chat-request = Requête
chat-result = Résultat
chat-no-result = (aucun résultat)
chat-running = en cours…
# Error cards in the chat.
err-nokey-title = L’assistant a besoin d’une clé DeepSeek
err-nokey-body = Collez votre clé dans les réglages de l’assistant ; elle est stockée sous forme chiffrée pour cet utilisateur.
err-nokey-action = Ajouter la clé
err-network-title = Pas de connexion à DeepSeek
err-network-body = La requête n’a pas abouti. Vérifiez votre connexion et réessayez.
err-other-title = Une erreur s’est produite
err-other-body = L’assistant n’a pas pu terminer cette réponse.
err-retry = Réessayer
err-details = Détails pour les développeurs
err-hide-details = Masquer les détails
err-provider-any = fournisseur d’IA
err-nokey-title-api = L’assistant a besoin d’une clé { $provider }
err-key-refused-title = { $provider } n’a pas accepté la clé
err-key-refused-body = Collez la bonne clé dans les réglages de l’assistant.
err-balance-title = { $provider } : il ne reste plus de crédit sur le compte
err-balance-body = Rechargez le compte sur le site du fournisseur, puis réessayez.
err-balance-action = Recharger
err-limit-title = { $who } ne peut pas répondre pour le moment
err-limit-body = La limite est atteinte ou le service est surchargé. Patientez un instant, puis réessayez.
err-network-title-api = Pas de connexion à { $provider }
err-signin-title = { $agent } vous demande de vous reconnecter
err-signin-body = Ouvrez { $agent }, connectez-vous, puis réessayez.
err-agent-title = { $agent } n’a pas pu répondre

## The assistant: list of chats and settings

chats-title = Discussions
chats-removed = Discussion retirée de la liste
chats-undo = Annuler
chats-empty = Aucune discussion pour l’instant
chats-busy = Les autres discussions s’ouvrent une fois la réponse terminée
settings-key = Clé DeepSeek
settings-key-store-win = Stockée sous forme chiffrée pour cet utilisateur Windows (DPAPI) ; jamais réaffichée ni envoyée ailleurs qu’à DeepSeek.
settings-key-store-mac = Stockée dans le Trousseau d’accès macOS ; jamais réaffichée ni envoyée ailleurs qu’à DeepSeek.
settings-key-store-other = Stockée dans le dossier de données de Heft pour cet utilisateur ; jamais envoyée ailleurs qu’à DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Clé enregistrée
settings-key-remove = Supprimer la clé
settings-key-save = Enregistrer
settings-starting = Démarrage de l’assistant…
settings-key-checking = Vérification de la clé auprès de DeepSeek…
settings-key-ok = La clé fonctionne.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = La clé fonctionne. Solde : { $balance }
settings-key-rejected = DeepSeek n’a pas accepté cette clé. Supprimez-la et collez la bonne.
settings-key-offline = Impossible de joindre DeepSeek pour vérifier la clé ; elle est enregistrée.
settings-key-no-balance = La clé fonctionne, mais il ne reste plus de crédit sur le compte ({ $balance }). Rechargez-le, sinon les questions échoueront.
settings-key-not-stored = Impossible d’enregistrer la clé : { $error }
settings-key-unreadable = Impossible de lire la clé enregistrée précédemment. Collez-la de nouveau.
settings-key-change-lost = La dernière modification de votre clé d’API n’a pas été enregistrée ({ $error }) et sera perdue à la fermeture de Heft. Ouvrez les réglages de l’assistant, supprimez la clé, puis saisissez-la de nouveau. Si macOS demande l’accès au trousseau, autorisez-le.
settings-key-none = Fonctionne sans clé
settings-key-optional = Laissez ce champ vide si le serveur n’a pas besoin de clé.
settings-engine-failed = Cette partie de l’assistant n’a pas pu démarrer ; aucune clé ne peut donc être utilisée pour le moment. Redémarrez Heft pour réessayer. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Obtenir une clé sur platform.deepseek.com
settings-model = Modèle
# How long the model thinks before answering.
settings-reasoning = Raisonnement
effort-default = Par défaut
effort-off = Désactivé
effort-low = Faible
effort-high = Élevé
effort-max = Maximal
settings-actions = Actions
settings-details = Toujours afficher les détails (requêtes et résultats)
settings-memory = Mémoire
# $pct is a whole number of percent.
settings-memory-used = Cette discussion en utilise { $pct }{" "}%
settings-memory-hint = Quand elle est pleine, l’assistant abrège lui-même la conversation.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Examen du disque dans son ensemble
act-overview-done = Disque examiné dans son ensemble
act-list-run = Examen du contenu de { $path }
act-list-done = Contenu examiné : { $path }
act-describe-run = Étude de { $path }
act-describe-done = Étude terminée : { $path }
act-find-run = Recherche de { $what }
act-find-done = Recherche de { $what } terminée
act-find-files-run = Recherche de fichiers
act-find-files-done = Fichiers recherchés
act-detect-run = Vérification des caches, builds et fichiers temporaires
act-detect-done = Caches, builds et fichiers temporaires vérifiés
act-query-run = Calculs sur l’analyse
act-query-done = Calculs sur l’analyse terminés
act-look-run = Examen de la carte de { $path }
act-look-done = Carte de { $path } examinée
act-look-disk-run = Examen de la carte du disque
act-look-disk-done = Carte du disque examinée
act-image-run = Étude de l’image
act-image-done = Image étudiée
act-apps-run = Vérification des programmes installés
act-apps-done = Programmes installés vérifiés
act-web-search-run = Recherche sur le web : « { $query } »
act-web-search-done = Recherche sur le web effectuée : « { $query } »
act-web-read-run = Lecture de { $host }
act-web-read-done = Lecture terminée : { $host }
act-flag-run = Signalement : { $title }
act-flag-done = Signalé : { $title }
act-unflag-run = Retrait du signalement : { $title }
act-unflag-done = Signalement retiré : { $title }
act-highlight-run = Mise en évidence de { $path }
act-highlight-done = Mis en évidence : { $path }
act-summary-run = Rédaction du résumé
act-summary-done = Résumé rédigé
act-tip-run = Rédaction d’un conseil
act-tip-done = Conseil laissé
act-clear-run = Effacement de mes marques
act-clear-done = Marques effacées
act-skill-run = Ouverture du guide d’analyse de disque
act-skill-done = Guide d’analyse de disque ouvert
act-read-run = Lecture d’un fichier
act-read-done = Fichier lu
# $name is a tool's technical name.
act-other-run = Travail en cours…
act-other-done = { $name } exécuté
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Échec : { $action }
act-thinking-run = Réflexion…
act-thinking-done = Réflexion terminée
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } action
    [many] { $n } d’actions
   *[other] { $n } actions
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Fichiers de compilation
detect-build-consequence = recréés à la prochaine compilation du projet ; la première est plus lente
detect-deps-title = Dépendances de projets (node_modules, venv)
detect-deps-consequence = restaurées par npm install ou pip install dans le projet concerné
detect-pkg-cache-title = Caches des gestionnaires de paquets
detect-pkg-cache-consequence = les paquets sont retéléchargés en cas de besoin
detect-app-cache-title = Caches du navigateur et des applications
detect-app-cache-consequence = les applications les recréent ; fermez d’abord l’application
detect-temp-title = Fichiers temporaires
detect-temp-consequence = aucune conséquence ; les fichiers en cours d’utilisation sont ignorés
detect-logs-title = Fichiers journaux
detect-logs-consequence = utiles uniquement pour le dépannage
detect-dumps-title = Vidages sur incident
detect-dumps-consequence = seuls les développeurs qui analysent d’anciens plantages en ont besoin
detect-old-downloads-title = Anciens programmes d’installation et images disque dans Téléchargements
detect-old-downloads-consequence = à retélécharger si vous devez réinstaller
detect-big-old-title = Gros fichiers inutilisés depuis plus d’un an
detect-big-old-consequence = dépend du fichier : vérifiez-les un par un
detect-extra-copies-title = Gros fichiers qui ressemblent à des copies en trop
detect-extra-copies-consequence = une copie de chacun est conservée ; seuls les noms et les tailles ont été comparés, ouvrez donc un fichier avant de le supprimer
detect-last-copies-consequence = pour certains, Heft n’a trouvé aucune copie qui serait conservée ; seuls les noms et les tailles ont été comparés, vérifiez donc que vous avez une autre copie avant de les supprimer
detect-old-archives-title = Anciennes archives dans Téléchargements
detect-old-archives-consequence = peuvent être la seule copie de photos, de sauvegardes ou de travaux : regardez d’abord à l’intérieur
detect-win-update-title = Mises à jour Windows téléchargées
detect-win-update-consequence = Windows télécharge de nouveau les mises à jour dont il a encore besoin
detect-recycle-title = Corbeille
detect-recycle-title-mac = Corbeille
detect-recycle-consequence = les fichiers supprimés ne pourront plus être restaurés
detect-system-files-title = Fichiers d’hibernation et d’échange
detect-system-files-consequence = gérés par le système ; réduisez-les dans les paramètres système, ne les supprimez jamais
detect-models-title = Poids de modèles d’IA
detect-models-consequence = les modèles devront être retéléchargés (souvent plusieurs Go)
detect-vm-title = Machines virtuelles et disques Docker
detect-vm-consequence = tout ce que contient la machine virtuelle ou le conteneur est perdu
detect-games-title = Bibliothèques de jeux
detect-games-consequence = les jeux devront être retéléchargés ; désinstallez-les depuis le lanceur
detect-old-system-title = Ancienne installation de Windows
detect-old-system-consequence = vous ne pourrez plus revenir à la version précédente de Windows ; supprimez-la avec le Nettoyage de disque
detect-backups-title = Sauvegardes d’appareils
detect-backups-consequence = la sauvegarde est perdue ; gardez la plus récente
detect-other-title = Autres

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Fichiers de compilation Rust
demo-rust-reason = Fichiers compilés des projets Rust (dossiers target à côté de Cargo.toml). Cargo les écrit à chaque compilation et peut toujours les recréer ; les caches incrémentaux grossissent sans limite au fil des mois.
demo-rust-consequence = recréés à la prochaine commande cargo build, plus longue la première fois
demo-tools-title = Caches d’outils
demo-tools-reason = Caches de Python, des outils de test et des bundlers web. Chaque outil les remplit de nouveau à sa prochaine exécution.
demo-tools-consequence = la première exécution de chaque outil est un peu plus lente
demo-node-title = Dépendances Node.js
demo-node-reason = Paquets npm installés dans des projets JavaScript. npm install les restaure à partir de package-lock.json, mais un vieux projet peut ne plus s’installer correctement.
demo-node-consequence = lancez npm install dans le projet avant de le rouvrir
demo-venv-title = Environnements virtuels Python
demo-venv-reason = Installations Python séparées avec les paquets d’un projet. Elles sont recréées à partir de requirements ou de pyproject, au prix d’un téléchargement.
demo-venv-consequence = à recréer avec uv sync ou pip install -r requirements.txt
demo-dist-title = Fichiers de build et de livraison
demo-dist-reason = Dossiers qui contiennent généralement des fichiers générés, mais parfois l’unique copie d’une version livrée. Regardez à l’intérieur avant de supprimer.
demo-dist-consequence = recréés par la compilation du projet, si elle fonctionne encore
demo-git-title = Historique Git
demo-git-reason = L’historique complet de chaque dépôt. Le supprimer fait perdre tous les commits qui n’ont été poussés vers aucun dépôt distant.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name } : { $share } de ce dossier
demo-summary-build = { $n ->
    [one] Fichiers de compilation et dépendances de { $n } projet, répartis dans de nombreux dossiers
    [many] Fichiers de compilation et dépendances de { $n } de projets, répartis dans de nombreux dossiers
   *[other] Fichiers de compilation et dépendances de { $n } projets, répartis dans de nombreux dossiers
}
demo-largest-label = plus gros fichier
demo-largest-note = Le plus gros fichier de cette analyse.
# $title is a finding's name, $size a size.
demo-tip-first = { $title } : { $size }. Lancer cargo clean dans chaque projet libère cet espace.
demo-tip-sort = Passez à « Sur disque » pour voir ce qui occupe réellement le disque.
demo-status = vérification des caches dans AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = L’assistant fonctionne via
settings-via-auto = Automatique
settings-via-auto-hint = Une clé enregistrée ici est prioritaire ; sans clé, Claude Code ou Codex s’ils sont installés et connectés.
settings-via-key = Clé d’API
settings-via-detecting = recherche…
settings-via-missing = non installé
settings-via-signed-out = non connecté
settings-agent-model = Modèle
settings-agent-default = celui de l’agent
settings-recommended = recommandé
settings-agent-other = Autre modèle (Entrée pour l’utiliser)
settings-agent-note = Fonctionne avec votre abonnement { $agent } et ses limites. Heft ne lui donne que ses propres outils et la recherche web : pas de commandes, pas de fichiers, rien n’est supprimé.
settings-provider = Fournisseur
settings-provider-custom = Compatible OpenAI
settings-api-base = Adresse (URL de base), Entrée pour enregistrer
settings-api-base-bad = Cette adresse est inutilisable. Elle doit commencer par https://. Une adresse http:// ne fonctionne que pour cet ordinateur et votre réseau local.
settings-api-base-missing = Saisissez d’abord l’adresse du serveur, par exemple http://localhost:11434/v1.
settings-api-model = Modèle, Entrée pour enregistrer
settings-api-key = Clé { $provider }
settings-api-key-store-win = Stockée sous forme chiffrée pour cet utilisateur Windows (DPAPI) ; jamais réaffichée ni envoyée ailleurs qu’à { $provider }.
settings-api-key-store-mac = Stockée dans le Trousseau d’accès macOS ; jamais réaffichée ni envoyée ailleurs qu’à { $provider }.
settings-api-key-store-other = Stockée dans le dossier de données de Heft pour cet utilisateur ; jamais envoyée ailleurs qu’à { $provider }.
settings-api-key-checking = Vérification de la clé auprès de { $provider }…
settings-api-key-rejected = { $provider } n’a pas accepté cette clé. Supprimez-la et collez la bonne.
settings-api-key-offline = Impossible de joindre { $provider } pour vérifier la clé ; elle est enregistrée.
settings-api-key-get = Obtenir une clé { $provider }
err-nokey-agents = Ou installez Claude Code ou Codex et connectez-vous : l’assistant l’utilisera sans clé.
settings-via-unsupported = non pris en charge
agent-unsupported = Cette installation de { $agent } n'est pas prise en charge : Heft ne peut pas la restreindre. Mettez-la à jour ou choisissez une autre option dans les réglages de l'assistant.
settings-models-refresh = Actualiser la liste
settings-models-refreshing = mise à jour de la liste…
settings-models-more = Autres modèles : { $n }. Cherchez ci-dessous (Entrée pour choisir)
settings-model-use = Utiliser « { $name } »
drive-reading = Lecture…
drive-unavailable = Indisponible pour le moment
opening-folder = Ouverture de { $path }…
elev-failed = L’accès administrateur n’a pas démarré. Réessayez
elev-restart = Redémarrez Heft pour terminer la mise à jour, puis réessayez
item-gone = Cet élément n’est plus sur le disque. Il a été retiré de la liste
remove-admin-title = Droits d’administrateur requis
remove-admin-trash = Windows ne permet pas à Heft de supprimer cet élément sans droits d’administrateur. Le mettre à la corbeille en tant qu’administrateur ?
remove-admin-delete = Windows ne permet pas à Heft de supprimer cet élément sans droits d’administrateur. Le supprimer définitivement en tant qu’administrateur ? Cette action est irréversible.
remove-admin-ok = Supprimer en tant qu’administrateur
remove-other-disk = Non supprimé : ce dossier mène vers un autre disque ou un dossier système, et tout ce qu’il contient serait supprimé. Heft n’a pas compté son contenu
refused-bin-name = Windows ne peut pas mettre cet élément à la corbeille à cause de son nom ou du nom d’un dossier qui le contient. Pour le supprimer, faites un clic droit dessus et choisissez « Supprimer définitivement »
refused-shell-name = Windows ne peut pas ouvrir cet élément : son nom, ou le nom d’un dossier qui le contient, se termine par un point ou une espace, ou est réservé par le système
refused-unclear-name = le nom contient des caractères que Windows ne sait pas gérer, ou ne se distingue pas d’un autre élément ici. Rien n’a été modifié
refused-mount = un autre disque est connecté dans ce dossier : { $path }. Déconnectez-le d’abord, sinon tout ce qu’il contient serait supprimé
refused-mac-trash = { $error } Si macOS ne permet pas à Heft de supprimer cet élément, mettez-le à la corbeille dans le Finder
err-setup-title = L’assistant ne peut pas démarrer
err-setup-settings = Ouvrir les réglages
agent-missing = { $agent } est introuvable sur cet ordinateur. Installez-le et connectez-vous, puis réessayez, ou choisissez une autre option dans les réglages.
agent-signed-out = { $agent } n’est pas connecté. Ouvrez { $agent } une fois et connectez-vous, puis réessayez, ou choisissez une autre option dans les réglages.
snapshot-lost = dossier indisponible
snapshot-lost-tip = Impossible de lire le dossier : son disque est peut-être déconnecté. Connectez-le et appuyez sur F5 ; en attendant, la dernière analyse est affichée.
remove-size-folder = { $n ->
    [one] { $size } sur le disque, { $n } fichier
    [many] { $size } sur le disque, { $n } de fichiers
   *[other] { $size } sur le disque, { $n } fichiers
}
remove-warn-system = Le système et vos programmes ont besoin de ce dossier. Sans lui, ils risquent de ne plus fonctionner.
remove-warn-system-file = Le système gère ce fichier lui-même. Ne le supprimez pas à la main.
remove-warn-git = Ce dossier contient l’historique d’un projet. Le travail qui n’a pas été envoyé ailleurs sera perdu.
remove-warn-browser = Les favoris, mots de passe, historique et connexions d’un navigateur sont conservés ici.
remove-warn-installer = Les programmes installés en ont besoin pour être réparés, mis à jour ou désinstallés.
remove-warn-keep = Heft conseille de conserver ce dossier : quelque chose en a encore besoin.
remove-binned = { $size } mis à la corbeille. L’espace sera libéré quand la corbeille sera vidée.
remove-binned-mac = { $size } mis à la corbeille. L’espace sera libéré quand la corbeille sera vidée.
remove-bin-open = Ouvrir la corbeille
remove-bin-open-mac = Ouvrir la corbeille
remove-bin-refuse = Cet élément est déjà dans la corbeille. Videz la corbeille pour libérer l’espace.
remove-bin-refuse-mac = Cet élément est déjà dans la corbeille. Videz la corbeille pour libérer l’espace.
ai-bin-hint = Videz la corbeille pour libérer cet espace.
ai-bin-hint-mac = Videz la corbeille pour libérer cet espace.
remove-failed = Non supprimés : { $n } sur { $total }
remove-partial = certains de ses fichiers sont peut-être déjà supprimés ({ $error }). Relancez l’analyse pour voir ce qui reste.
remove-at-least = au moins { $size }
remove-uncounted-warning = Heft n’a pas tout compté ici : ce qui sera supprimé dépasse ce qui est affiché.
refused-protected = c’est un disque entier, ou un dossier qui contient Windows, les programmes installés ou les profils utilisateur. Heft ne supprime pas cela en tant qu’administrateur. Rien n’a été modifié
remove-admin-needed = Éléments à supprimer avec des droits d’administrateur : { $n }
remove-admin-continue = Continuer…
remove-failed-internal = erreur interne
ai-removing = Suppression de { $n } sur { $total }…
close-removing = { $n ->
    [one] { $n } élément est encore en cours de suppression. Heft se fermera quand ce sera fini. Fermez-le de nouveau pour le fermer tout de suite.
    [many] { $n } d’éléments sont encore en cours de suppression. Heft se fermera quand ce sera fini. Fermez-le de nouveau pour le fermer tout de suite.
   *[other] { $n } éléments sont encore en cours de suppression. Heft se fermera quand ce sera fini. Fermez-le de nouveau pour le fermer tout de suite.
}
restart-removing = { $n ->
    [one] { $n } élément est encore en cours de suppression. Heft redémarrera quand ce sera fini.
    [many] { $n } d’éléments sont encore en cours de suppression. Heft redémarrera quand ce sera fini.
   *[other] { $n } éléments sont encore en cours de suppression. Heft redémarrera quand ce sera fini.
}
