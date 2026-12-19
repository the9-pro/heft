### Heft — Português (Brasil). Translation of en.ftl, the source language. Every other file has the same keys.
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
ago-now = agora mesmo
ago-min = há { $n } min
ago-hours = há { $n } h
ago-days = { $n ->
    [one] há { $n } dia
    [many] há { $n } de dias
   *[other] há { $n } dias
}

## Common words

# Button in confirmation dialogs.
cancel = Cancelar
# Tooltip of an × button that closes a panel.
close = Fechar
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Mostrar no Explorador de Arquivos
reveal-finder = Mostrar no Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Unidades
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Escolher pasta…
toolbar-scan-parent = Verificar a pasta superior
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Parar
toolbar-rescan = Verificar de novo
toolbar-show-files = Mostrar arquivos na árvore
toolbar-treemap = Mapa
toolbar-findings-only = Mostrar só os achados do assistente
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Administrador
toolbar-admin-waiting = Aguardando aprovação…
toolbar-admin-tip = Ler pastas protegidas sem reiniciar
search-placeholder = Pesquisar nomes

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Tamanho
# Space the files really take on the disk (clusters), not their length.
mode-allocated = No disco
mode-files = Arquivos
mode-percent = Porcentagem

# Tabs above the table.
tab-tree = Árvore
tab-top-files = Maiores arquivos
tab-extensions = Extensões

## Table columns (narrow: about 12 characters)

col-name = Nome
col-size = Tamanho
col-allocated = No disco
col-files = Arquivos
col-folders = Pastas
# Share of the parent folder, drawn as a bar.
col-percent = % da pasta
col-modified = Modificado
col-path = Caminho
col-extension = Extensão

table-scanning = Verificando…
table-unreadable = Não foi possível ler esta pasta
table-unreadable-hint = Tente novamente como administrador
table-no-match = Nenhum resultado para a pesquisa
table-empty = Esta pasta está vazia
# Next to a row while it is being moved to the trash or deleted.
table-deleting = removendo…
panel-after-scan = Disponível ao fim da verificação
panel-empty = Nada para mostrar aqui

## File types (legend of the map, the Extensions tab)

type-video = Vídeos
type-audio = Áudio
type-images = Imagens
type-archives = Compactados
type-documents = Documentos
type-code = Código e texto
type-programs = Programas
type-data = Bancos de dados e discos
type-models = Modelos de IA
type-system = Sistema
type-other = Outros

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Destaque
map-folder = Pasta
# A block that joins many small files and folders.
map-small-items = Itens pequenos
map-items = { $n ->
    [one] { $n } item
    [many] { $n } de itens
   *[other] { $n } itens
}
# $share is a percentage like "12.5 %".
map-share = { $share } do mapa

## Status bar

status-scanning = Verificando
status-stopped = Interrompido
status-done = Concluído
# Short labels before numbers: "Files 682,904".
status-files = Arquivos
status-folders = Pastas
status-size = Tamanho
status-allocated = No disco
status-time = Tempo
# Scan speed.
status-rate = { $n } arq./s
elev-waiting = Aguardando aprovação do administrador…
elev-queued = As pastas protegidas serão lidas ao fim da verificação
elev-reading = Lendo as pastas protegidas…
elev-done = Pastas protegidas lidas
elev-declined = Acesso de administrador recusado
# Folders the scan was not allowed to read.
denied-count = { $n } sem acesso
denied-hint-mac = Permita o Acesso Total ao Disco em Ajustes do Sistema › Privacidade e Segurança e clique para ler estas pastas de novo
denied-hint-reread = Clique para ler estas pastas de novo
denied-hint-admin = Clique para ler como administrador, sem reiniciar
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } livres de { $total }

## Start screen

start-title = O que está ocupando espaço?
start-subtitle = Escolha um disco, selecione uma pasta ou solte uma aqui
start-volumes = Discos
start-recent = Pastas recentes

## Context menu of a row

menu-open = Abrir
menu-copy-path = Copiar caminho
menu-scan-folder = Verificar esta pasta
menu-ask-ai = Perguntar ao assistente sobre esta pasta
menu-trash = Mover para a Lixeira
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Mover para a Lixeira
menu-delete = Excluir permanentemente

## Removing files

remove-trash-title = Mover para a Lixeira?
remove-trash-title-mac = Mover para a Lixeira?
remove-delete-title = Excluir permanentemente?
# Dialog buttons.
remove-trash-ok = Mover para a Lixeira
remove-trash-ok-mac = Mover para a Lixeira
remove-delete-ok = Excluir
remove-cannot-undo = Esta ação não pode ser desfeita.
remove-self-warning = Isto contém o próprio Heft. Ele deixará de funcionar após a remoção.
remove-nothing = Nada para remover: estes caminhos não estão mais na verificação
remove-items = { $n ->
    [one] { $n } item
    [many] { $n } de itens
   *[other] { $n } itens
}
# A notification; $error is the system's message, usually in English.
op-failed = Não foi possível concluir: { $error }
internal-error = Erro interno: { $error }. O Heft continua funcionando; detalhes em { $log }

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Cópia salva · { $age }
snapshot-updating = atualizando…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Exibido a partir da cópia salva de { $when }.
snapshot-refreshing = Uma nova verificação roda em segundo plano e a substitui ao terminar.
snapshot-rescan = Verifique de novo para atualizar.
snapshot-offer = Algumas pastas analisadas mudaram no disco. Atualizar a análise?
# Button.
snapshot-offer-update = Atualizar

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Compilação { $build } · Sobre e atualizações
version-new-tip = Nova versão disponível: { $version }
# Small button in the title bar.
version-restart = Nova versão disponível: reiniciar

## About and updates (the window opened by a click on the version)

upd-stable = Estável
upd-dev-build = Versão de desenvolvimento
# $kind is upd-stable or upd-dev-build.
upd-current = Versão atual { $version } · { $kind }
upd-checking = Verificando atualizações…
upd-not-checked = Ainda não verificado
# $ago is one of the ago-… texts.
upd-last-checked = Última verificação: { $ago }
upd-check-now = Verificar agora
upd-up-to-date = O Heft está atualizado.
# $error explains why, often in English (network messages).
upd-check-failed = Não foi possível verificar se há atualizações: { $error }
upd-new-version = Nova versão disponível: { $version }
# $done and $total are sizes.
upd-downloading = Baixando e verificando a assinatura… { $done } / { $total }
upd-installed = Versão { $version } instalada
upd-restart-hint = Reinicie o Heft para usá-la. A mesma pasta será aberta de novo.
upd-restart = Reiniciar
upd-failed = A atualização não foi instalada
upd-release-page = Página da versão
# Button: download and install the new version.
upd-install = Atualizar
upd-no-install-build = Iniciado a partir de uma pasta de compilação: baixe a versão manualmente.
upd-no-install-readonly = Não é possível gravar na pasta do programa: baixe a versão manualmente.
upd-no-install-bundle = Não foi iniciado a partir do Heft.app: baixe a versão manualmente.
upd-no-install = Baixe a versão manualmente.
upd-download = Baixar
upd-whats-new = Novidades do Heft { $version }
# Small labels above version numbers.
upd-current-label = Versão atual
upd-new-label = Nova versão
upd-no-notes = Sem notas da versão.
upd-skip = Ignorar esta versão
upd-skipped = Versão ignorada: o aviso não aparecerá para ela
upd-auto = Verificar atualizações automaticamente
upd-build = Compilação { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = chave pública inválida: { $error }
upd-err-signature = assinatura inválida: { $error }
upd-err-signature-text = assinatura inválida: não é texto
upd-err-verify = a assinatura não confere: { $error }
upd-err-manifest = descrição da versão inválida: { $error }
upd-err-manifest-other = a descrição da versão está assinada para outro arquivo
upd-err-address = endereço de download inesperado { $url }
upd-err-file-other = o arquivo está assinado como outro arquivo
upd-err-too-large = o arquivo é maior do que diz a descrição da versão
upd-err-size = foram baixados { $got } bytes, mas eram esperados { $want }
upd-err-checksum = a soma de verificação SHA-256 não confere
upd-err-no-build = esta versão não tem compilação para este computador
upd-err-move-old = não foi possível mover a cópia em uso para outro lugar: { $error }
upd-err-move-new = não foi possível colocar a nova versão no lugar: { $error }
upd-err-archive = o arquivo compactado baixado não contém o Heft.app
# The interface language picker.
lang-label = Idioma
# First item of the list: follow the system. $name is that language's own name.
lang-system = Sistema ({ $name })
mcp-connect-title = Conectar ao seu agente de IA
mcp-connect-hint = Permite que o Claude Code, o Codex e outros agentes leiam as varreduras do Heft. Copie o texto de configuração e cole no seu agente.
mcp-connect-copy = Copiar texto de configuração
mcp-connect-copied = Copiado. Cole no chat do seu agente: ele mesmo vai conectar o Heft.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Seguro
verdict-probably-safe = Provavelmente seguro
# Needs the person to look before deciding.
verdict-review = Verifique antes
verdict-keep = Manter
# Heading of the group of findings shown only to explain them.
ai-group-keep = Deixar como está

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = IA
ai-chip-error = IA · erro
ai-chip-freeable = IA · { $size }
ai-offline-tip = O assistente não está disponível. Clique para abrir o painel de achados
# Title of the panel with the assistant's findings.
ai-insights = Achados
ai-chat = Conversa
ai-thinking = Pensando
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } etapa
    [many] { $n } de etapas
   *[other] { $n } etapas
}
ai-stop = Parar
ai-can-free = Pode ser liberado
ai-nothing-yet = Nada foi sinalizado ainda. O assistente analisa esta verificação e sugere o que pode ser removido com segurança; ele nunca exclui nada por conta própria.
# Main button: the standard analysis.
ai-analyze = Analisar este disco
# Under the big number of what can be freed.
ai-safe-and-probably = seguro e provavelmente seguro
ai-what-takes = O que ocupa espaço
ai-selected = { $n ->
    [one] { $n } selecionado
    [many] { $n } de selecionados
   *[other] { $n } selecionados
}
ai-trash-selected = Mover para a Lixeira…
ai-trash-selected-mac = Mover para a Lixeira…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } pasta
    [many] { $n } de pastas
   *[other] { $n } pastas
}
ai-card-after = após a remoção:
ai-card-more = { $n ->
    [one] + { $n } menor
    [many] + { $n } de menores
   *[other] + { $n } menores
}
ai-card-show = Mostrar
ai-card-ask = Perguntar ao assistente
ai-card-hide = Ocultar
# Status texts.
ai-status-offline = o assistente não está disponível
ai-status-starting = iniciando o assistente
ai-status-nokey = adicione uma chave de API da DeepSeek nas configurações do assistente
ai-status-failed = a resposta falhou

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = O que posso excluir?
ask-space = O que ocupa mais espaço?
ask-what-folder = O que é esta pasta?
ask-folder = O que é esta pasta e posso remover alguma coisa dela?
# $title is the name of a finding.
ask-group = Conte-me mais sobre o grupo “{ $title }”: o que há nele e o que acontece se eu removê-lo?

## The assistant: chat

chat-placeholder = Pergunte ao assistente…
chat-placeholder-queue = Digite: será enviado depois da resposta…
chat-untitled = Conversa sem título
chat-new = Nova conversa
chat-settings = Configurações do assistente
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Configurações do assistente · memória { $pct }%
chat-jump-latest = Ir para o fim
chat-opening = Abrindo a conversa…
chat-intro-title = Como posso ajudar?
chat-intro-body = O assistente enxerga esta verificação: tamanhos de pastas, tipos e idades dos arquivos. Ele só recomenda; excluir é sempre um clique seu.
chat-queue-held = Na fila, não enviada: a resposta foi interrompida
chat-queue-waiting = Na fila: será enviada depois da resposta
chat-send = Enviar
# Small button: put the queued message into the running answer.
chat-queue-now = Agora
chat-queue-now-tip = Incluir na resposta em andamento
chat-send-tip = Enviar (Enter); Shift+Enter: nova linha
chat-copied = Copiado
chat-stopped = Interrompido
chat-compacting = Resumindo a memória da conversa…
chat-compacted = Memória da conversa resumida
chat-compact-failed = Não foi possível resumir a memória da conversa
# Labels in the developer details of a tool call.
chat-tool = Ferramenta
chat-request = Solicitação
chat-result = Resultado
chat-no-result = (sem resultado)
chat-running = executando…
# Error cards in the chat.
err-nokey-title = O assistente precisa de uma chave da DeepSeek
err-nokey-body = Cole sua chave nas configurações do assistente; ela é armazenada criptografada para este usuário.
err-nokey-action = Adicionar a chave
err-network-title = Sem conexão com a DeepSeek
err-network-body = A solicitação não foi concluída. Verifique a conexão e tente novamente.
err-other-title = Algo deu errado
err-other-body = O assistente não conseguiu concluir esta resposta.
err-retry = Tentar novamente
err-details = Detalhes para desenvolvedores
err-hide-details = Ocultar detalhes

## The assistant: list of chats and settings

chats-title = Conversas
chats-removed = Conversa removida da lista
chats-undo = Desfazer
chats-empty = Nenhuma conversa ainda
chats-busy = As outras conversas abrem quando a resposta terminar
settings-key = Chave da DeepSeek
settings-key-store-win = Armazenada criptografada para este usuário do Windows (DPAPI); nunca é exibida de novo nem enviada a ninguém além da DeepSeek.
settings-key-store-mac = Armazenada no Acesso às Chaves do macOS; nunca é exibida de novo nem enviada a ninguém além da DeepSeek.
settings-key-store-other = Armazenada na pasta de dados do Heft para este usuário; nunca é enviada a ninguém além da DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Chave salva
settings-key-remove = Remover chave
settings-key-save = Salvar
settings-starting = O assistente está iniciando…
settings-key-checking = Verificando a chave na DeepSeek…
settings-key-ok = A chave funciona.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = A chave funciona. Saldo: { $balance }
settings-key-rejected = A DeepSeek não aceitou esta chave. Remova-a e cole a correta.
settings-key-offline = Não foi possível acessar a DeepSeek para verificar a chave; ela foi salva.
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Obtenha uma chave em platform.deepseek.com
settings-model = Modelo
# How long the model thinks before answering.
settings-reasoning = Raciocínio
effort-default = Padrão
effort-off = Desativado
effort-low = Baixo
effort-high = Alto
effort-max = Máximo
settings-actions = Ações
settings-details = Sempre mostrar detalhes (solicitações e resultados)
settings-memory = Memória
# $pct is a whole number of percent.
settings-memory-used = Esta conversa usa { $pct }%
settings-memory-hint = Quando a memória enche, o assistente resume a conversa sozinho.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Observando o disco como um todo
act-overview-done = Observou o disco como um todo
act-list-run = Olhando dentro de { $path }
act-list-done = Olhou dentro de { $path }
act-describe-run = Examinando { $path }
act-describe-done = Examinou { $path }
act-find-run = Procurando { $what }
act-find-done = Procurou { $what }
act-find-files-run = Procurando arquivos
act-find-files-done = Procurou arquivos
act-detect-run = Verificando caches, compilações e arquivos temporários
act-detect-done = Verificou caches, compilações e arquivos temporários
act-query-run = Fazendo cálculos sobre a verificação
act-query-done = Fez cálculos sobre a verificação
act-look-run = Olhando o mapa de { $path }
act-look-done = Olhou o mapa de { $path }
act-look-disk-run = Olhando o mapa do disco
act-look-disk-done = Olhou o mapa do disco
act-image-run = Examinando a imagem
act-image-done = Examinou a imagem
act-apps-run = Verificando os programas instalados
act-apps-done = Verificou os programas instalados
act-web-search-run = Pesquisando na web: “{ $query }”
act-web-search-done = Pesquisou na web: “{ $query }”
act-web-read-run = Lendo { $host }
act-web-read-done = Leu { $host }
act-flag-run = Sinalizando: { $title }
act-flag-done = Sinalizou: { $title }
act-unflag-run = Removendo a sinalização: { $title }
act-unflag-done = Removeu a sinalização: { $title }
act-highlight-run = Destacando { $path }
act-highlight-done = Destacou { $path }
act-summary-run = Escrevendo o resumo
act-summary-done = Escreveu o resumo
act-tip-run = Escrevendo uma dica
act-tip-done = Deixou uma dica
act-clear-run = Limpando as marcações
act-clear-done = Limpou as marcações
act-skill-run = Abrindo o guia de análise de disco
act-skill-done = Abriu o guia de análise de disco
act-read-run = Lendo um arquivo
act-read-done = Leu um arquivo
# $name is a tool's technical name.
act-other-run = Trabalhando…
act-other-done = Executou { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Falhou: { $action }
act-thinking-run = Pensando…
act-thinking-done = Refletiu
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } ação
    [many] { $n } de ações
   *[other] { $n } ações
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Arquivos de compilação
detect-build-consequence = recriados na próxima compilação do projeto; a primeira será mais lenta
detect-deps-title = Dependências de projetos (node_modules, venv)
detect-deps-consequence = restauradas com npm install ou pip install no projeto
detect-pkg-cache-title = Caches de gerenciadores de pacotes
detect-pkg-cache-consequence = os pacotes são baixados de novo quando necessários
detect-app-cache-title = Caches de navegadores e aplicativos
detect-app-cache-consequence = os aplicativos os recriam; feche o aplicativo antes
detect-temp-title = Arquivos temporários
detect-temp-consequence = nada; arquivos em uso são ignorados
detect-logs-title = Arquivos de log
detect-logs-consequence = só são úteis para diagnosticar problemas
detect-dumps-title = Despejos de memória de falhas
detect-dumps-consequence = só quem analisa falhas antigas precisa deles
detect-old-downloads-title = Instaladores e imagens de disco antigos em Downloads
detect-old-downloads-consequence = baixe de novo se precisar reinstalar
detect-big-old-title = Arquivos grandes sem uso há mais de um ano
detect-big-old-consequence = depende do arquivo: verifique um por um
detect-duplicates-title = Arquivos grandes que parecem duplicados
detect-duplicates-consequence = mesmo nome e tamanho em pastas diferentes; mantenha uma cópia (o conteúdo não foi comparado)
detect-recycle-title = Lixeira
detect-recycle-title-mac = Lixeira
detect-recycle-consequence = os arquivos excluídos não poderão mais ser restaurados
detect-system-files-title = Arquivos de hibernação e de paginação
detect-system-files-consequence = gerenciados pelo sistema; reduza-os nas configurações do sistema, nunca os exclua
detect-models-title = Pesos de modelos de IA
detect-models-consequence = os modelos precisarão ser baixados de novo (muitas vezes vários GB)
detect-vm-title = Máquinas virtuais e discos do Docker
detect-vm-consequence = tudo o que está dentro da máquina virtual ou do contêiner é perdido
detect-games-title = Bibliotecas de jogos
detect-games-consequence = os jogos precisarão ser baixados de novo; desinstale-os no próprio launcher
detect-old-system-title = Instalação anterior do Windows
detect-old-system-consequence = não será mais possível voltar ao Windows anterior; remova-a com a Limpeza de Disco
detect-backups-title = Backups de dispositivos
detect-backups-consequence = o backup é perdido; mantenha o mais recente
detect-other-title = Outros

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Arquivos de compilação do Rust
demo-rust-reason = Arquivos compilados de projetos Rust (pastas target ao lado do Cargo.toml). O Cargo os grava a cada compilação e sempre pode recriá-los; os caches incrementais crescem sem limite ao longo dos meses.
demo-rust-consequence = recriados no próximo cargo build, que será mais demorado na primeira vez
demo-tools-title = Caches de ferramentas
demo-tools-reason = Caches do Python, de executores de testes e de empacotadores web. Cada ferramenta os preenche de novo na próxima execução.
demo-tools-consequence = a primeira execução de cada ferramenta fica um pouco mais lenta
demo-node-title = Dependências do Node.js
demo-node-reason = Pacotes npm instalados de projetos JavaScript. O npm install os restaura a partir do package-lock.json, mas um projeto antigo pode não instalar mais sem erros.
demo-node-consequence = execute npm install no projeto antes de voltar a trabalhar nele
demo-venv-title = Ambientes virtuais do Python
demo-venv-reason = Instalações isoladas do Python com os pacotes de um projeto. São recriadas a partir de requirements ou pyproject, ao custo de um download.
demo-venv-consequence = recrie com uv sync ou pip install -r requirements.txt
demo-dist-title = Arquivos de compilação e de versões
demo-dist-reason = Pastas que normalmente guardam arquivos gerados, mas às vezes guardam a única cópia de uma versão compilada. Veja o conteúdo antes de remover.
demo-dist-consequence = recriados pela compilação do projeto, se ele ainda compilar
demo-git-title = Histórico do Git
demo-git-reason = O histórico completo de cada repositório. Ao removê-lo, você perde todos os commits que não foram enviados a outro lugar.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } desta pasta
demo-summary-build = { $n ->
    [one] Arquivos de compilação e dependências de { $n } projeto, espalhados por muitas pastas
    [many] Arquivos de compilação e dependências de { $n } de projetos, espalhados por muitas pastas
   *[other] Arquivos de compilação e dependências de { $n } projetos, espalhados por muitas pastas
}
demo-largest-label = maior arquivo
demo-largest-note = O maior arquivo individual desta verificação.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Executar cargo clean em cada projeto libera esse espaço.
demo-tip-sort = Mude para “No disco” para ver o que realmente ocupa o disco.
demo-status = verificando caches em AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = O assistente funciona por meio de
settings-via-auto = Automático
settings-via-auto-hint = Uma chave salva aqui tem prioridade; sem chave, Claude Code ou Codex, se instalados e com login feito.
settings-via-key = Chave de API
settings-via-detecting = procurando…
settings-via-missing = não instalado
settings-via-signed-out = sem login
settings-agent-model = Modelo
settings-agent-default = padrão do agente
settings-recommended = recomendado
settings-agent-other = Outro modelo (Enter para usar)
settings-agent-note = Funciona com a sua assinatura do { $agent } e os limites dela. O Heft dá a ele só as próprias ferramentas e a busca na web: sem comandos, sem arquivos, nada é apagado.
settings-provider = Provedor
settings-provider-custom = Compatível com OpenAI
settings-api-base = Endereço (URL base), Enter para salvar
settings-api-model = Modelo, Enter para salvar
settings-api-key = Chave da { $provider }
settings-api-key-store-win = Armazenada criptografada para este usuário do Windows (DPAPI); nunca é exibida de novo nem enviada a ninguém além da { $provider }.
settings-api-key-store-mac = Armazenada no Acesso às Chaves do macOS; nunca é exibida de novo nem enviada a ninguém além da { $provider }.
settings-api-key-store-other = Armazenada na pasta de dados do Heft para este usuário; nunca é enviada a ninguém além da { $provider }.
settings-api-key-checking = Verificando a chave na { $provider }…
settings-api-key-rejected = A { $provider } não aceitou esta chave. Remova-a e cole a correta.
settings-api-key-offline = Não foi possível acessar a { $provider } para verificar a chave; ela foi salva.
settings-api-key-get = Obter uma chave da { $provider }
err-nokey-agents = Ou instale o Claude Code ou o Codex e faça login: o assistente vai usá-lo sem chave.
settings-via-unsupported = sem suporte
agent-unsupported = Esta instalação do { $agent } não é suportada: o Heft não consegue restringi-la. Atualize-a ou escolha outra opção nas configurações do assistente.
settings-models-refresh = Atualizar a lista
settings-models-refreshing = atualizando a lista…
settings-models-more = Mais modelos: { $n }. Busque abaixo (Enter para escolher)
settings-model-use = Usar “{ $name }”
