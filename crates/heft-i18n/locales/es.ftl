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
percent = { $value }{" "}%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }/{ $m }/{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}s
# How long ago something happened.
ago-now = ahora mismo
ago-min = hace { $n } min
ago-hours = hace { $n } h
ago-days = { $n ->
    [one] hace { $n } día
    [many] hace { $n } de días
   *[other] hace { $n } días
}

## Common words

# Button in confirmation dialogs.
cancel = Cancelar
# Tooltip of an × button that closes a panel.
close = Cerrar
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Mostrar en el Explorador de archivos
reveal-finder = Mostrar en el Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Unidades
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Elegir carpeta…
toolbar-scan-parent = Analizar la carpeta superior
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Detener
toolbar-rescan = Volver a analizar
toolbar-show-files = Mostrar los archivos en el árbol
toolbar-treemap = Mapa
toolbar-findings-only = Mostrar solo los hallazgos del asistente
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Administrador
toolbar-admin-waiting = Esperando autorización…
toolbar-admin-tip = Leer las carpetas protegidas sin reiniciar
search-placeholder = Buscar por nombre

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Tamaño
# Space the files really take on the disk (clusters), not their length.
mode-allocated = En disco
mode-files = Archivos

# Tabs above the table.
tab-tree = Árbol
tab-top-files = Más grandes
tab-extensions = Extensiones

## Table columns (narrow: about 12 characters)

col-name = Nombre
col-size = Tamaño
col-allocated = En disco
col-files = Archivos
col-folders = Carpetas
# Share of the parent folder, drawn as a bar.
col-percent = % de carpeta
col-percent-tip-size = Parte de la carpeta que lo contiene, según el tamaño
col-percent-tip-allocated = Parte de la carpeta que lo contiene, según el espacio ocupado en el disco
col-percent-tip-files = Parte de la carpeta que lo contiene, según el número de archivos
col-modified = Modificado
col-path = Ruta
col-extension = Extensión

table-scanning = Analizando…
table-unreadable = No se pudo leer esta carpeta
table-unreadable-hint = Inténtelo de nuevo como administrador
table-unreadable-hint-mac = Permita el acceso total al disco en Ajustes del Sistema › Privacidad y seguridad y vuelva a analizar
table-no-match = No hay coincidencias
table-empty = Esta carpeta está vacía
table-missing = No se encontró esta carpeta
table-missing-hint = Puede que se haya movido o eliminado, o que su disco no esté conectado
table-no-findings = El asistente no ha marcado nada aquí
# Next to a row while it is being moved to the trash or deleted.
table-deleting = eliminando…
table-shared-file = Este archivo aparece en varios lugares del disco, pero se almacena una sola vez. Su tamaño se cuenta solo en uno de ellos.
panel-after-scan = Disponible al terminar el análisis
panel-empty = No hay nada que mostrar

## File types (legend of the map, the Extensions tab)

type-video = Video
type-audio = Audio
type-images = Imágenes
type-archives = Archivos comprimidos
type-documents = Documentos
type-code = Código y texto
type-programs = Programas
type-data = Bases de datos y discos
type-models = Modelos de IA
type-system = Sistema
type-other = Otros

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Resaltar
map-folder = Carpeta
# A block that joins many small files and folders.
map-small-items = Elementos pequeños
map-items = { $n ->
    [one] { $n } elemento
    [many] { $n } de elementos
   *[other] { $n } elementos
}
# $share is a percentage like "12.5 %".
map-share = { $share } del mapa

## Status bar

status-scanning = Analizando
status-stopped = Detenido
status-done = Listo
# Short labels before numbers: "Files 682,904".
status-files = Archivos
status-folders = Carpetas
status-size = Tamaño
status-allocated = En disco
status-system-volumes = macOS utiliza otros { $size } para los archivos de arranque y la memoria. Tampoco se cuenta el espacio que ocupan las instantáneas locales.
status-time = Tiempo
# Scan speed.
status-rate = { $n } archivos/s
elev-waiting = Esperando la autorización del administrador…
elev-queued = Las carpetas protegidas se leerán al terminar el análisis
elev-reading = Leyendo las carpetas protegidas…
elev-done = Carpetas protegidas leídas
elev-partial = Algunas carpetas siguen protegidas
elev-declined = Acceso de administrador denegado
# Folders the scan was not allowed to read.
denied-count = { $n } sin acceso
denied-hint-mac = Permita el acceso total al disco en Ajustes del Sistema › Privacidad y seguridad y haga clic para volver a leer estas carpetas
denied-hint-reread = Haga clic para volver a leer estas carpetas
denied-hint-admin = Haga clic para leerlas como administrador, sin reiniciar
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } libres de { $total }

## Start screen

start-title = ¿Qué ocupa el espacio?
start-subtitle = Elija un disco o una carpeta, o arrastre una carpeta aquí
start-volumes = Discos
start-recent = Carpetas recientes

## Context menu of a row

menu-open = Abrir
menu-copy-path = Copiar ruta
menu-scan-folder = Analizar esta carpeta
menu-ask-ai = Preguntar al asistente sobre esta carpeta
menu-trash = Mover a la Papelera de reciclaje
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Mover a la Papelera
menu-delete = Eliminar definitivamente

## Removing files

remove-trash-title = ¿Mover a la Papelera de reciclaje?
remove-trash-title-mac = ¿Mover a la Papelera?
remove-delete-title = ¿Eliminar definitivamente?
# Dialog buttons.
remove-trash-ok = Mover a la Papelera de reciclaje
remove-trash-ok-mac = Mover a la Papelera
remove-delete-ok = Eliminar
remove-cannot-undo = Esta acción no se puede deshacer.
remove-self-warning = Esto incluye al propio Heft, que dejará de funcionar si lo elimina.
remove-shared-note = Algunos de estos archivos también se usan desde otras carpetas, por lo que es posible que se libere menos espacio que su tamaño.
remove-last-copy-warning = Por lo que Heft puede ver, no quedará ninguna copia de los elementos resaltados.
remove-nothing = No hay nada que eliminar: estas rutas ya no están en el análisis
remove-items = { $n ->
    [one] { $n } elemento
    [many] { $n } de elementos
   *[other] { $n } elementos
}
# A notification; $error is the system's message, usually in English.
op-failed = No se pudo completar: { $error }
internal-error = Error interno: { $error }. Heft sigue funcionando; detalles en { $log }
crash-closed = Heft tuvo que cerrarse por un error. Los detalles están en { $log }
crash-no-start = Heft no pudo iniciarse: { $error }. Los detalles están en { $log }
crash-folder-left-out = Heft se cerró por un error al mostrar { $folder }, así que se inició sin esa carpeta. Los detalles están en { $log }
mac-menu-about = Acerca de Heft
mac-menu-hide = Ocultar Heft
mac-menu-hide-others = Ocultar otros
mac-menu-show-all = Mostrar todo
mac-menu-quit = Salir de Heft
mac-menu-edit = Edición
mac-menu-undo = Deshacer
mac-menu-redo = Rehacer
mac-menu-cut = Cortar
mac-menu-copy = Copiar
mac-menu-paste = Pegar
mac-menu-select-all = Seleccionar todo
mac-menu-window = Ventana
mac-menu-minimize = Minimizar
mac-menu-close = Cerrar ventana

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Instantánea · { $age }
snapshot-updating = actualizando…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Se muestra la instantánea del { $when }.
snapshot-refreshing = Un análisis nuevo se ejecuta en segundo plano y la reemplazará al terminar.
snapshot-rescan = Vuelva a analizar para actualizarla.
snapshot-offer = El disco cambió en carpetas ya analizadas. ¿Actualizar el análisis?
# Button.
snapshot-offer-update = Actualizar

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Compilación { $build } · Acerca de y actualizaciones
version-new-tip = Nueva versión disponible: { $version }
# Small button in the title bar.
version-restart = Nueva versión disponible: reiniciar
version-restarting = Reiniciando…
version-restart-waiting = Heft se reiniciará cuando termine la eliminación…
version-restart-failed = La nueva versión no se inició: { $error }. Esta ventana sigue funcionando. Si Heft no se abre la próxima vez, descárguelo de nuevo desde la página de versiones.

## About and updates (the window opened by a click on the version)

upd-stable = Estable
upd-dev-build = Compilación de desarrollo
# $kind is upd-stable or upd-dev-build.
upd-current = Versión actual { $version } · { $kind }
upd-checking = Buscando actualizaciones…
upd-not-checked = Aún no se ha comprobado
# $ago is one of the ago-… texts.
upd-last-checked = Última comprobación: { $ago }
upd-check-now = Comprobar ahora
upd-up-to-date = Heft está actualizado.
# $error explains why, often in English (network messages).
upd-check-failed = No se pudo comprobar si hay actualizaciones: { $error }
upd-check-failing = Última comprobación de actualizaciones correcta: { $ago }. La más reciente falló: { $error }
upd-new-version = Nueva versión disponible: { $version }
# $done and $total are sizes.
upd-downloading = Descargando y comprobando la firma… { $done } / { $total }
upd-installed = Versión { $version } instalada
upd-replaced = Ya hay instalada una versión más reciente
upd-restart-hint = Reinicie Heft para usarla. Se abrirá de nuevo la misma carpeta.
upd-restart = Reiniciar
upd-failed = No se instaló la actualización
upd-release-page = Página de la versión
# Button: download and install the new version.
upd-install = Actualizar
upd-no-install-build = Se inició desde una carpeta de compilación: descargue la versión manualmente.
upd-no-install-readonly = La carpeta del programa es de solo lectura: descargue la versión manualmente.
upd-no-install-bundle = No se inició desde Heft.app: descargue la versión manualmente.
upd-no-install = Descargue la versión manualmente.
upd-download = Descargar
upd-whats-new = Novedades de Heft { $version }
# Small labels above version numbers.
upd-current-label = Versión actual
upd-new-label = Nueva versión
upd-no-notes = Sin notas de la versión.
upd-skip = Omitir esta versión
upd-skipped = Versión omitida: no se volverá a ofrecer
upd-auto = Buscar actualizaciones automáticamente
upd-build = Compilación { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = clave pública no válida: { $error }
upd-err-signature = firma no válida: { $error }
upd-err-signature-text = firma no válida: no es texto
upd-err-verify = la firma no coincide: { $error }
upd-err-manifest = descripción de la versión no válida: { $error }
upd-err-manifest-other = la descripción de la versión está firmada para otro archivo
upd-err-address = dirección de descarga inesperada { $url }
upd-err-file-other = el archivo está firmado como otro archivo
upd-err-too-large = el archivo es mayor de lo que indica la descripción de la versión
upd-err-size = se descargaron { $got } bytes, se esperaban { $want }
upd-err-checksum = la suma de comprobación SHA-256 no coincide
upd-err-no-build = esta versión no tiene compilación para este equipo
upd-err-move-old = no se pudo apartar la copia en ejecución: { $error }
upd-err-move-new = no se pudo colocar la nueva versión: { $error }
upd-err-archive = el archivo descargado no contiene Heft.app
# The interface language picker.
lang-label = Idioma
# First item of the list: follow the system. $name is that language's own name.
lang-system = Sistema ({ $name })
mcp-connect-title = Conectar con su agente de IA
mcp-connect-hint = Permite que Claude Code, Codex y otros agentes lean los análisis de Heft. Copie el texto de configuración y péguelo en su agente.
mcp-connect-copy = Copiar texto de configuración
mcp-connect-copied = Copiado. Péguelo en el chat de su agente: él mismo conectará Heft.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Seguro
verdict-probably-safe = Probablemente seguro
# Needs the person to look before deciding.
verdict-review = Revisar antes
verdict-keep = Conservar
# Heading of the group of findings shown only to explain them.
ai-group-keep = No tocar

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = IA
ai-chip-error = IA · error
ai-chip-freeable = IA · { $size }
ai-offline-tip = El asistente no está disponible. Haga clic para abrir el panel de hallazgos
# Title of the panel with the assistant's findings.
ai-insights = Hallazgos
ai-chat = Chat
ai-thinking = Pensando
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } paso
    [many] { $n } de pasos
   *[other] { $n } pasos
}
ai-stop = Detener
ai-can-free = Se puede liberar
ai-nothing-yet = Aún no hay nada marcado. El asistente examina este análisis y sugiere qué se puede eliminar sin riesgo, pero nunca elimina nada por sí mismo.
# Main button: the standard analysis.
ai-analyze = Analizar este disco
ai-analyze-via = Funciona a través de { $via }. Los nombres de las carpetas y los archivos que lee se envían allí.
# Under the big number of what can be freed.
ai-safe-and-probably = seguro y probablemente seguro
ai-what-takes = Qué ocupa el espacio
ai-selected = { $n ->
    [one] { $n } seleccionado
    [many] { $n } de seleccionados
   *[other] { $n } seleccionados
}
ai-trash-selected = Mover a la Papelera de reciclaje…
ai-trash-selected-mac = Mover a la Papelera…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } carpeta
    [many] { $n } de carpetas
   *[other] { $n } carpetas
}
ai-card-after = al eliminar:
ai-card-more = { $n ->
    [one] + { $n } más pequeño
    [many] + { $n } de más pequeños
   *[other] + { $n } más pequeños
}
ai-card-read-more = Más
ai-card-less = Menos
ai-card-show = Mostrar
ai-card-ask = Preguntar al asistente
ai-card-hide = Ocultar
ai-group-hidden = Ocultas
ai-card-restore = Mostrar de nuevo
# Status texts.
ai-status-offline = el asistente no está disponible
ai-status-starting = iniciando el asistente
ai-status-nokey = agregue una clave de API de DeepSeek en la configuración del asistente
ai-status-nokey-api = agregue una clave de { $provider } en la configuración del asistente
ai-waiting = Se iniciará en cuanto el asistente esté listo
ai-status-failed = no se pudo obtener la respuesta

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = ¿Qué puedo eliminar?
ask-space = ¿Qué ocupa más espacio?
ask-what-folder = ¿Qué es esta carpeta?
ask-folder = ¿Qué es esta carpeta y se puede eliminar algo de ella?
# $title is the name of a finding.
ask-group = Cuéntame más sobre el grupo «{ $title }»: ¿qué contiene y qué pasa si lo elimino?

## The assistant: chat

chat-placeholder = Pregunte al asistente…
chat-placeholder-queue = Escriba: se enviará al terminar la respuesta…
chat-untitled = Chat sin título
chat-new = Nuevo chat
chat-settings = Configuración del asistente
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Configuración del asistente · memoria { $pct }%
chat-jump-latest = Ir al final
chat-opening = Abriendo el chat…
chat-intro-title = ¿En qué puedo ayudarle?
chat-intro-body = El asistente ve este análisis: tamaños de carpetas, tipos y antigüedad de los archivos. Solo recomienda; la decisión de eliminar siempre es suya.
chat-queue-held = En cola, sin enviar: se detuvo la respuesta
chat-queue-unsent = En cola, aún sin enviar
chat-queue-waiting = En cola: se enviará al terminar la respuesta
chat-send = Enviar
# Small button: put the queued message into the running answer.
chat-queue-now = Ahora
chat-queue-now-tip = Agregarlo a la respuesta en curso
chat-send-tip = Enviar (Enter); Mayús+Enter: nueva línea
chat-copied = Copiado
chat-stopped = Detenido
chat-compacting = Resumiendo la memoria de la conversación…
chat-compacted = Memoria de la conversación resumida
chat-compact-failed = No se pudo resumir la memoria de la conversación
chat-not-saved = Aún no se ha guardado ({ $error }). Heft sigue intentándolo. Si lo cierra ahora, esta conversación o una clave nueva podrían perderse.
chat-open-failed = No se pudo abrir esta conversación: { $error }
chat-open-elsewhere = Esta conversación está abierta en otra ventana de Heft. Continúela allí.
chat-changed-elsewhere = Esta conversación continuó en otra ventana de Heft. Reinicie Heft para abrirla aquí.
# Labels in the developer details of a tool call.
chat-tool = Herramienta
chat-request = Solicitud
chat-result = Resultado
chat-no-result = (sin resultado)
chat-running = en curso…
# Error cards in the chat.
err-nokey-title = El asistente necesita una clave de DeepSeek
err-nokey-body = Pegue su clave en la configuración del asistente; se guarda cifrada para este usuario.
err-nokey-action = Agregar la clave
err-network-title = Sin conexión con DeepSeek
err-network-body = No se pudo enviar la solicitud. Compruebe la conexión e inténtelo de nuevo.
err-other-title = Algo salió mal
err-other-body = El asistente no pudo terminar esta respuesta.
err-retry = Reintentar
err-details = Detalles para desarrolladores
err-hide-details = Ocultar detalles
err-provider-any = proveedor de IA
err-nokey-title-api = El asistente necesita una clave de { $provider }
err-key-refused-title = { $provider } no aceptó la clave
err-key-refused-body = Pegue la clave correcta en la configuración del asistente.
err-balance-title = { $provider }: no queda saldo en la cuenta
err-balance-body = Recargue la cuenta en el sitio web del proveedor y vuelva a intentarlo.
err-balance-action = Recargar
err-limit-title = { $who } no puede responder ahora
err-limit-body = Se agotó el límite o el servicio está ocupado. Espere un poco y vuelva a intentarlo.
err-network-title-api = Sin conexión con { $provider }
err-signin-title = { $agent } necesita que vuelva a iniciar sesión
err-signin-body = Abra { $agent }, inicie sesión y vuelva a intentarlo.
err-agent-title = { $agent } no pudo responder

## The assistant: list of chats and settings

chats-title = Chats
chats-removed = Chat quitado de la lista
chats-undo = Deshacer
chats-empty = Aún no hay chats
chats-busy = Los demás chats se abrirán al terminar la respuesta
settings-key = Clave de DeepSeek
settings-key-store-win = Se guarda cifrada para este usuario de Windows (DPAPI); no se vuelve a mostrar ni se envía a ningún sitio salvo a DeepSeek.
settings-key-store-mac = Se guarda en el llavero de macOS; no se vuelve a mostrar ni se envía a ningún sitio salvo a DeepSeek.
settings-key-store-other = Se guarda en la carpeta de datos de Heft para este usuario; no se envía a ningún sitio salvo a DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Clave guardada
settings-key-remove = Quitar clave
settings-key-save = Guardar
settings-starting = El asistente se está iniciando…
settings-key-checking = Comprobando la clave con DeepSeek…
settings-key-ok = La clave funciona.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = La clave funciona. Saldo: { $balance }
settings-key-rejected = DeepSeek no aceptó esta clave. Quítela y pegue la correcta.
settings-key-offline = No se pudo conectar con DeepSeek para comprobar la clave; quedó guardada.
settings-key-no-balance = La clave funciona, pero no queda saldo en la cuenta ({ $balance }). Recárguela o las preguntas fallarán.
settings-key-not-stored = No se pudo guardar la clave: { $error }
settings-key-unreadable = No se pudo leer la clave guardada antes. Péguela de nuevo.
settings-key-change-lost = El último cambio de su clave de API no se guardó ({ $error }) y se perderá al cerrar Heft. Abra la configuración del asistente, elimine la clave y escríbala de nuevo. Si macOS pide acceso al llavero, permítalo.
settings-key-none = Funciona sin clave
settings-key-optional = Deje este campo vacío si el servidor no necesita clave.
settings-engine-failed = Esta parte del asistente no pudo iniciarse, por lo que ahora no se puede usar ninguna clave. Reinicie Heft para volver a intentarlo. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Obtener una clave en platform.deepseek.com
settings-model = Modelo
# How long the model thinks before answering.
settings-reasoning = Razonamiento
effort-default = Predeterminado
effort-off = Desactivado
effort-low = Bajo
effort-high = Alto
effort-max = Máximo
settings-actions = Acciones
settings-details = Mostrar siempre los detalles (solicitudes y resultados)
settings-memory = Memoria
# $pct is a whole number of percent.
settings-memory-used = Este chat usa el { $pct }%
settings-memory-hint = Cuando se llena, el asistente resume la conversación por sí mismo.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Mirando el disco en conjunto
act-overview-done = Miró el disco en conjunto
act-list-run = Mirando dentro de { $path }
act-list-done = Miró dentro de { $path }
act-describe-run = Estudiando { $path }
act-describe-done = Estudió { $path }
act-find-run = Buscando { $what }
act-find-done = Buscó { $what }
act-find-files-run = Buscando archivos
act-find-files-done = Buscó archivos
act-detect-run = Revisando cachés, compilaciones y archivos temporales
act-detect-done = Revisó cachés, compilaciones y archivos temporales
act-query-run = Calculando sobre el análisis
act-query-done = Calculó sobre el análisis
act-look-run = Mirando el mapa de { $path }
act-look-done = Miró el mapa de { $path }
act-look-disk-run = Mirando el mapa del disco
act-look-disk-done = Miró el mapa del disco
act-image-run = Estudiando la imagen
act-image-done = Estudió la imagen
act-apps-run = Revisando los programas instalados
act-apps-done = Revisó los programas instalados
act-web-search-run = Buscando en la web: «{ $query }»
act-web-search-done = Buscó en la web: «{ $query }»
act-web-read-run = Leyendo { $host }
act-web-read-done = Leyó { $host }
act-flag-run = Marcando: { $title }
act-flag-done = Marcó: { $title }
act-unflag-run = Quitando la marca: { $title }
act-unflag-done = Quitó la marca: { $title }
act-highlight-run = Resaltando { $path }
act-highlight-done = Resaltó { $path }
act-summary-run = Redactando el resumen
act-summary-done = Redactó el resumen
act-tip-run = Redactando un consejo
act-tip-done = Dejó un consejo
act-clear-run = Borrando las marcas
act-clear-done = Borró las marcas
act-skill-run = Abriendo la guía de análisis de disco
act-skill-done = Abrió la guía de análisis de disco
act-read-run = Leyendo un archivo
act-read-done = Leyó un archivo
# $name is a tool's technical name.
act-other-run = Trabajando…
act-other-done = Ejecutó { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Error: { $action }
act-thinking-run = Pensando…
act-thinking-done = Reflexionó
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } acción
    [many] { $n } de acciones
   *[other] { $n } acciones
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Resultados de compilación
detect-build-consequence = se regeneran en la siguiente compilación del proyecto; la primera será más lenta
detect-deps-title = Dependencias de proyectos (node_modules, venv)
detect-deps-consequence = se restauran con npm install o pip install en ese proyecto
detect-pkg-cache-title = Cachés de gestores de paquetes
detect-pkg-cache-consequence = los paquetes se vuelven a descargar cuando hacen falta
detect-app-cache-title = Cachés del navegador y de aplicaciones
detect-app-cache-consequence = las aplicaciones las vuelven a crear; cierre antes la aplicación
detect-temp-title = Archivos temporales
detect-temp-consequence = no se pierde nada; se omiten los archivos en uso
detect-logs-title = Archivos de registro
detect-logs-consequence = solo sirven para diagnosticar problemas
detect-dumps-title = Volcados de memoria por fallos
detect-dumps-consequence = solo los necesitan los desarrolladores que analizan fallos antiguos
detect-old-downloads-title = Instaladores e imágenes de disco antiguos en Descargas
detect-old-downloads-consequence = vuelva a descargarlos si necesita reinstalar
detect-big-old-title = Archivos grandes sin usar desde hace más de un año
detect-big-old-consequence = depende del archivo: revise cada uno
detect-extra-copies-title = Archivos grandes que parecen copias de más
detect-extra-copies-consequence = se conserva una copia de cada uno; solo se compararon nombres y tamaños, así que abra un archivo antes de eliminarlo
detect-last-copies-consequence = para algunos, Heft no encontró ninguna copia que se conserve; solo se compararon nombres y tamaños, así que compruebe que tiene otra copia antes de eliminarlos
detect-old-archives-title = Archivos comprimidos antiguos en Descargas
detect-old-archives-consequence = pueden ser la única copia de fotos, copias de seguridad o trabajo: mire primero qué contienen
detect-win-update-title = Actualizaciones de Windows descargadas
detect-win-update-consequence = Windows vuelve a descargar las actualizaciones que aún necesita
detect-recycle-title = Papelera de reciclaje
detect-recycle-title-mac = Papelera
detect-recycle-consequence = los archivos eliminados ya no se podrán restaurar
detect-system-files-title = Archivos de hibernación y de paginación
detect-system-files-consequence = los administra el sistema; redúzcalos en la configuración del sistema, nunca los elimine
detect-models-title = Pesos de modelos de IA
detect-models-consequence = habrá que volver a descargar los modelos (a menudo muchos GB)
detect-vm-title = Máquinas virtuales y discos de Docker
detect-vm-consequence = se pierde todo lo que hay dentro de la máquina virtual o del contenedor
detect-games-title = Bibliotecas de juegos
detect-games-consequence = habrá que volver a descargar los juegos; desinstálelos desde el launcher
detect-old-system-title = Instalación anterior de Windows
detect-old-system-consequence = ya no podrá volver a la versión anterior de Windows; elimínela con el Liberador de espacio en disco
detect-backups-title = Copias de seguridad de dispositivos
detect-backups-consequence = se pierde la copia de seguridad; conserve la más reciente
detect-other-title = Otros

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Resultados de compilación de Rust
demo-rust-reason = Archivos compilados de proyectos de Rust (carpetas target junto a Cargo.toml). Cargo los escribe en cada compilación y siempre puede volver a crearlos; las cachés incrementales crecen sin límite con los meses.
demo-rust-consequence = se regeneran en el siguiente cargo build, que tardará más una vez
demo-tools-title = Cachés de herramientas
demo-tools-reason = Cachés de Python, de ejecutores de pruebas y de empaquetadores web. Cada herramienta las vuelve a llenar en su siguiente ejecución.
demo-tools-consequence = la primera ejecución de cada herramienta será algo más lenta
demo-node-title = Dependencias de Node.js
demo-node-reason = Paquetes de npm instalados en proyectos de JavaScript. npm install los restaura a partir de package-lock.json, pero puede que un proyecto antiguo ya no se instale sin errores.
demo-node-consequence = ejecute npm install en el proyecto antes de volver a trabajar en él
demo-venv-title = Entornos virtuales de Python
demo-venv-reason = Instalaciones de Python independientes con los paquetes de un proyecto. Se vuelven a crear a partir de requirements o pyproject, a costa de una descarga.
demo-venv-consequence = vuelva a crearlos con uv sync o pip install -r requirements.txt
demo-dist-title = Resultados de compilación y de publicación
demo-dist-reason = Carpetas que suelen contener archivos generados, pero a veces guardan la única copia de una compilación publicada. Mire qué hay dentro antes de eliminarlas.
demo-dist-consequence = se regeneran con la compilación del proyecto, si todavía compila
demo-git-title = Historial de Git
demo-git-reason = El historial completo de cada repositorio. Si lo elimina, pierde todas las confirmaciones que no se hayan enviado a otro sitio.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } de esta carpeta
demo-summary-build = { $n ->
    [one] Resultados de compilación y dependencias de { $n } proyecto, repartidos en muchas carpetas
    [many] Resultados de compilación y dependencias de { $n } de proyectos, repartidos en muchas carpetas
   *[other] Resultados de compilación y dependencias de { $n } proyectos, repartidos en muchas carpetas
}
demo-largest-label = archivo más grande
demo-largest-note = El archivo individual más grande de este análisis.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Ejecutar cargo clean en cada proyecto lo libera.
demo-tip-sort = Cambie a «En disco» para ver qué ocupa realmente el disco.
demo-status = revisando cachés en AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = El asistente funciona a través de
settings-via-auto = Automático
settings-via-auto-hint = Si hay una clave guardada aquí, se usa; sin clave, Claude Code o Codex si están instalados y con sesión iniciada.
settings-via-key = Clave de API
settings-via-detecting = buscando…
settings-via-missing = no instalado
settings-via-signed-out = sin sesión iniciada
settings-agent-model = Modelo
settings-agent-default = el del agente
settings-recommended = recomendado
settings-agent-other = Otro modelo (Enter para usarlo)
settings-agent-note = Funciona con su suscripción de { $agent } y sus límites. Heft solo le da sus propias herramientas y la búsqueda web: sin comandos, sin archivos, no borra nada.
settings-provider = Proveedor
settings-provider-custom = Compatible con OpenAI
settings-api-base = Dirección (URL base), Enter para guardar
settings-api-base-bad = No se puede usar esta dirección. Debe empezar por https://. Una dirección http:// solo funciona para este equipo y su red local.
settings-api-base-missing = Escriba primero la dirección del servidor, por ejemplo http://localhost:11434/v1.
settings-api-model = Modelo, Enter para guardar
settings-api-key = Clave de { $provider }
settings-api-key-store-win = Se guarda cifrada para este usuario de Windows (DPAPI); no se vuelve a mostrar ni se envía a ningún sitio salvo a { $provider }.
settings-api-key-store-mac = Se guarda en el llavero de macOS; no se vuelve a mostrar ni se envía a ningún sitio salvo a { $provider }.
settings-api-key-store-other = Se guarda en la carpeta de datos de Heft para este usuario; no se envía a ningún sitio salvo a { $provider }.
settings-api-key-checking = Comprobando la clave con { $provider }…
settings-api-key-rejected = { $provider } no aceptó esta clave. Quítela y pegue la correcta.
settings-api-key-offline = No se pudo conectar con { $provider } para comprobar la clave; quedó guardada.
settings-api-key-get = Obtener una clave de { $provider }
err-nokey-agents = O instale Claude Code o Codex e inicie sesión: el asistente lo usará sin clave.
settings-via-unsupported = no compatible
agent-unsupported = Esta instalación de { $agent } no es compatible: Heft no puede restringirla. Actualízala o elige otra opción en los ajustes del asistente.
settings-models-refresh = Actualizar la lista
settings-models-refreshing = actualizando la lista…
settings-models-more = Más modelos: { $n }. Búscalo abajo (Intro para elegir)
settings-model-use = Usar «{ $name }»
drive-reading = Leyendo…
drive-unavailable = No disponible ahora
opening-folder = Abriendo { $path }…
elev-failed = No se inició el acceso de administrador. Vuelva a intentarlo
elev-restart = Reinicie Heft para terminar la actualización y vuelva a intentarlo
item-gone = Este elemento ya no está en el disco. Se quitó de la lista
remove-admin-title = Se necesitan permisos de administrador
remove-admin-trash = Windows no permite a Heft eliminar esto sin permisos de administrador. ¿Moverlo a la Papelera de reciclaje como administrador?
remove-admin-delete = Windows no permite a Heft eliminar esto sin permisos de administrador. ¿Eliminarlo definitivamente como administrador? Esta acción no se puede deshacer.
remove-admin-ok = Eliminar como administrador
remove-other-disk = No se eliminó: esta carpeta lleva a otro disco o a una carpeta del sistema, y se borraría todo lo que hay allí. Heft no contó su contenido
refused-bin-name = Windows no puede mover esto a la Papelera de reciclaje por su nombre o por el nombre de una carpeta que lo contiene. Para eliminarlo, haga clic derecho sobre él y elija «Eliminar definitivamente»
refused-shell-name = Windows no puede abrir esto: su nombre, o el de una carpeta que lo contiene, termina en punto o en espacio, o está reservado por el sistema
refused-unclear-name = el nombre contiene caracteres que Windows no puede manejar o no se distingue del de otro elemento de aquí. No se cambió nada
refused-mount = hay otro disco conectado dentro de esta carpeta: { $path }. Desconéctelo primero; de lo contrario se borraría todo lo que contiene
refused-mac-trash = { $error } Si macOS no permite que Heft elimine este elemento, muévalo a la Papelera desde el Finder
err-setup-title = El asistente no puede iniciarse
err-setup-settings = Abrir configuración
agent-missing = No se encontró { $agent } en este equipo. Instálelo e inicie sesión, y vuelva a intentarlo, o elija otra opción en la configuración.
agent-signed-out = No ha iniciado sesión en { $agent }. Abra { $agent } una vez e inicie sesión, y vuelva a intentarlo, o elija otra opción en la configuración.
snapshot-lost = carpeta no disponible
snapshot-lost-tip = No se pudo leer la carpeta: puede que su disco esté desconectado. Conéctelo y pulse F5; mientras tanto se muestra el último análisis.
remove-size-folder = { $n ->
    [one] { $size } en el disco, { $n } archivo
    [many] { $size } en el disco, { $n } de archivos
   *[other] { $size } en el disco, { $n } archivos
}
remove-warn-system = El sistema y sus programas necesitan esta carpeta. Sin ella, podrían dejar de funcionar.
remove-warn-system-file = El sistema gestiona este archivo por sí mismo. No lo elimine a mano.
remove-warn-git = Aquí está el historial de un proyecto. El trabajo que no se haya subido a otro lugar se perderá.
remove-warn-browser = Aquí se guardan los marcadores, las contraseñas, el historial y las sesiones de un navegador.
remove-warn-installer = Los programas instalados lo necesitan para repararse, actualizarse o desinstalarse.
remove-warn-keep = Heft aconseja conservar esta carpeta: algo todavía la necesita.
remove-binned = { $size } movidos a la Papelera de reciclaje. El espacio se libera al vaciar la papelera.
remove-binned-mac = { $size } movidos a la Papelera. El espacio se libera al vaciar la Papelera.
remove-bin-open = Abrir la Papelera de reciclaje
remove-bin-open-mac = Abrir la Papelera
remove-bin-refuse = Esto ya está en la Papelera de reciclaje. Vacíela para liberar el espacio.
remove-bin-refuse-mac = Esto ya está en la Papelera. Vacíela para liberar el espacio.
ai-bin-hint = Vacíe la Papelera de reciclaje para liberar este espacio.
ai-bin-hint-mac = Vacíe la Papelera para liberar este espacio.
remove-failed = No se eliminaron: { $n } de { $total }
remove-partial = es posible que algunos de sus archivos ya se hayan eliminado ({ $error }). Vuelva a analizar para ver qué queda.
remove-at-least = al menos { $size }
remove-uncounted-warning = Heft no ha contado todo lo que hay aquí: se eliminará más de lo que se muestra.
refused-protected = es una unidad completa o contiene Windows, los programas instalados o los perfiles de usuario. Heft no elimina eso como administrador. No se ha cambiado nada
remove-admin-needed = Elementos que requieren permisos de administrador para eliminarse: { $n }
remove-admin-continue = Continuar…
remove-failed-internal = error interno
ai-removing = Eliminando { $n } de { $total }…
close-removing = { $n ->
    [one] Aún se está eliminando { $n } elemento. Heft se cerrará cuando termine. Ciérrelo de nuevo para cerrarlo ahora mismo.
    [many] Aún se están eliminando { $n } de elementos. Heft se cerrará cuando terminen. Ciérrelo de nuevo para cerrarlo ahora mismo.
   *[other] Aún se están eliminando { $n } elementos. Heft se cerrará cuando terminen. Ciérrelo de nuevo para cerrarlo ahora mismo.
}
restart-removing = { $n ->
    [one] Aún se está eliminando { $n } elemento. Heft se reiniciará cuando termine.
    [many] Aún se están eliminando { $n } de elementos. Heft se reiniciará cuando terminen.
   *[other] Aún se están eliminando { $n } elementos. Heft se reiniciará cuando terminen.
}
