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
mode-percent = En %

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
col-modified = Modifié le
col-path = Chemin
col-extension = Extension

table-scanning = Analyse en cours…
table-unreadable = Impossible de lire ce dossier
table-unreadable-hint = Réessayez en tant qu’administrateur
table-no-match = Aucun résultat pour cette recherche
table-empty = Ce dossier est vide
# Next to a row while it is being moved to the trash or deleted.
table-deleting = suppression…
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
status-time = Durée
# Scan speed.
status-rate = { $n } fichiers/s
elev-waiting = En attente de la validation administrateur…
elev-queued = Les dossiers protégés seront lus à la fin de l’analyse
elev-reading = Lecture des dossiers protégés…
elev-done = Dossiers protégés lus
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
remove-nothing = Rien à supprimer : ces chemins ne figurent plus dans l’analyse
remove-items = { $n ->
    [one] { $n } élément
    [many] { $n } d’éléments
   *[other] { $n } éléments
}
# A notification; $error is the system's message, usually in English.
op-failed = Échec de l’opération : { $error }
internal-error = Erreur interne : { $error }. Heft continue de fonctionner ; détails dans { $log }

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
upd-new-version = Nouvelle version disponible : { $version }
# $done and $total are sizes.
upd-downloading = Téléchargement et vérification de la signature… { $done } / { $total }
upd-installed = Version { $version } installée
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
ai-card-show = Afficher
ai-card-ask = Demander à l’assistant
ai-card-hide = Masquer
# Status texts.
ai-status-offline = l’assistant n’est pas disponible
ai-status-starting = démarrage de l’assistant
ai-status-nokey = ajoutez une clé API DeepSeek dans les réglages de l’assistant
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
detect-duplicates-title = Gros fichiers qui semblent en double
detect-duplicates-consequence = même nom et même taille dans des dossiers différents ; gardez une seule copie (le contenu n’est pas comparé)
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
