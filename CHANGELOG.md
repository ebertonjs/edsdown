# Changelog

## 0.5.0 — 2026-12-18

Novidades:
- Baixar só um trecho de um vídeo: marque "Baixar só um trecho" na janela de adicionar e escreva o início e o fim (1:30 ou 1:02:03). Funciona com MP4/WebM diretos, vídeos com áudio separado e HLS (m3u8, só as partes do trecho são baixadas). Corte sem reconverter, no quadro-chave mais perto.
- Checksum: cole o MD5, SHA-1, SHA-256 ou SHA-512 do site e o arquivo é conferido no final; se não bater, o download avisa e começa limpo na próxima tentativa.
- Arquivos ZIP e 7z são conferidos no final contra arquivo cortado ou corrompido.
- Site que recusa por um momento (403/429) é chamado de novo sozinho, respeitando o Retry-After.
- Atalhos de teclado: setas/Page Up/Page Down/Home/End, Espaço (parar/retomar), Alt+Enter, F2, Ctrl+R, Ctrl+P, Ctrl+O, Ctrl+C, Ctrl+V e F1 (lista de atalhos).
- Linha de comando: `EdsDown /d LINK [/p PASTA] [/f NOME] [/a] [/n] [/s] [/q]` (/a só põe na fila, /n sem perguntar, /s inicia a fila, /q fecha ao terminar). Com o programa aberto, o pedido vai para a janela que já está rodando.

Visual novo, "Sinal":
- Tema claro (papel e tinta) com um verde-azulado de fibra óptica, e a versão escura (Opções > Aparência > Tema).
- Fonte IBM Plex Sans; rótulos em frase, sem maiúsculas.
- Topo com a velocidade total em destaque e o traço do último minuto ocupando a largura.
- Filtros, categorias e filas em abas numa linha; progresso como uma linha fina no pé de cada linha da lista.
- Logo e ícones novos em verde-azulado (programa, instalador, bandeja e extensão).
- Extensão no mesmo visual (popup, opções e o botão "Baixar este vídeo"), clara ou escura conforme o sistema.

## 0.4.0 — 2026-11-05

Visual novo, do zero:
- Tema escuro profissional: superfícies em grafite/azul-ardósia, um único acento azul, fonte Inter, sem vidro nem sombras pesadas (leve também no desenho pelo processador).
- Janela principal: barra lateral (Tudo, Em andamento, Concluídos, categorias com contagem, filas e velocidade total com gráfico), barra de ferramentas com nomes que viram só ícones em janelas estreitas, lista única ordenável (nome, tamanho, progresso, velocidade, tempo restante, data) com o progresso em cada linha e barra de status.
- Logo e ícone novos (programa, instalador, bandeja e extensão).
- Ícones de linha revisados e cores por tipo de arquivo ajustadas ao fundo escuro.
- Extensão no mesmo visual: popup, opções e o botão "Baixar este vídeo".
- Removidos o tema claro, a imagem de fundo e o fundo de ondas do visual NetLAB.

## 0.3.2 — 2026-10-31

Novidades:
- Downloads não ficam mais parados em 0 KB/s: se o servidor para de responder, o pedido é refeito sozinho.
- Erro passageiro do servidor (503, conexão cortada): tenta de novo sozinho mais tarde, sem precisar pausar e retomar.
- Link expirado: um link novo é buscado e conferido (mesmo arquivo), e o download continua de onde parou.
- Número de conexões muda na hora, mesmo com o download rodando; uma conexão muito mais lenta que as outras é refeita.
- Janelas desenhadas pelo processador por padrão: bem menos memória e o programa não fecha mais sozinho ao abrir em alguns PCs (Opções > Geral volta a usar a placa de vídeo).
- Janela de download com a barra de título do Windows (botões respondem no lugar certo no Windows 10 e 11); as janelas guardam o tamanho.
- Programa travado: abrir o EdsDown de novo oferece fechar o travado e iniciar limpo. A atualização mostra uma janelinha e não fica fechando o programa em loop.
- Remover downloads pode apagar os arquivos do disco também, e a pergunta pode ser desligada.
- Playlists com 240p e 144p, qualidade do MP3 nas opções e legendas dos vídeos (Opções > Downloads).
- O ffmpeg.exe é baixado de novo sozinho se um antivírus apagar.
- Torrent: arquivos .torrent e links magnet abrem com o EdsDown e dá para arrastar um .torrent para a janela.
- Tudo em português, inclusive a janela "O que há de novo" e as mensagens de erro do download.

Extensão:
- Clique em link de arquivo vai direto para o EdsDown, sem a janela "Salvar como" do navegador. Links .torrent continuam sendo salvos pelo navegador e abertos na janela de torrent.
- Botão de vídeo: estilo pequeno (seta + ✕), transparência ajustável, some em tela cheia (opcional) e continua fechado quando você fecha.
- Acha vídeos no feed do Facebook e as qualidades de transmissões em muito mais sites.

## 0.3.1 — 2026-10-28

Novidades:
- Torrents e links magnet (aria2): pelo menu ⋯, pelo dock ou pela extensão.
- Assistir enquanto baixa: clique direito num vídeo/áudio → Play while downloading.
- FFmpeg próprio e pequeno embutido (juntar vídeo + áudio, MP3, lives em MP4), sem baixar nada à parte.
- Queda de internet: os downloads esperam e continuam sozinhos quando a conexão volta.
- Árabe da direita para a esquerda em todas as janelas.
- Qualidades AV1 quando o vídeo tem.
- Janelas novas: confirmação e "O que há de novo".

Correção (programas que "não podem ser executados neste PC"):
- Cada parte confere o trecho que o servidor realmente mandou (Content-Range). Servidores/CDNs que respondem outro trecho deixavam o arquivo embaralhado sem erro; agora o trecho é ajustado ou o download para com o motivo.
- Se o arquivo mudar no servidor no meio do download, ele para em vez de misturar versões.
- Ao terminar, .exe/.dll é conferido (cabeçalho PE e seções dentro do arquivo, código não vazio) e todo programa é regravado como arquivo normal, do começo ao fim, como o navegador faz.

Extensão:
- Chave liga/desliga, tamanho do botão de 50% a 200% e seis visuais (NetLAB é o padrão).
- Acha mais vídeos: dentro de frames, em players que escondem o vídeo e streams DASH.
- Playlists do YouTube: "Baixar todos" abre a lista inteira no programa.
- Arquivos .torrent baixados no navegador: o navegador salva o arquivo (sites de torrent atrás do Cloudflare recusam outro programa com HTTP 403) e ele abre na janela de torrent do EdsDown.
- Links magnet vão direto para o EdsDown; "Abrir EdsDown" quando o programa está fechado.
- Mantido: cookies só quando o programa pede (login), tradução pt-BR e o visual NetLAB.

## 0.2.1 — 2026-10-27

Correção: programas (.exe/.msi) baixados pelo EdsDown que o Windows recusava executar.
- Ao terminar, o arquivo deixa de ser "sparse" e vira um arquivo normal, igual ao que o navegador salva.
- O arquivo é fechado por completo antes de ser renomeado e marcado como vindo da internet.
- Se o servidor mandar uma página da web no lugar do programa (login, erro), o download falha com o motivo em vez de salvar um .exe inválido.

## 0.2.0 — 2026-10-26

Interface reformulada no layout do NetLAB:
- Coluna lateral: velocidade total em destaque, gráfico do último minuto, downloads ativos, resumo do dia e filas (iniciar/parar).
- Topo: data, pílulas de status (baixando, limitador, navegador conectado, ação ao terminar), busca, alternância de tema e menu ⋯.
- Downloads em andamento como cards de vidro (progresso, velocidade, tempo restante, pausar/retomar); concluídos em linhas compactas.
- Filtros por estado e categoria em chips; clique direito na categoria para propriedades/excluir.
- Dock flutuante com botões redondos: adicionar, lote, retomar, pausar, parar todos, excluir, agendador, limitador, grabber, playlist, opções.
- Barra de menus removida: o restante foi para o menu ⋯ e para o clique direito.
- Ícones novos em linha em todo o app e ícone novo do programa.
- Diálogos (Opções, Adicionar, Progresso, Agendador, Lote, Sobre…) com botões, caixas de seleção e abas novos.
- Só os temas NetLAB escuro e claro; os temas antigos migram automaticamente.
- O quadro "About Slint" saiu do app; a atribuição do Slint fica no README e na página de download.

## 0.1.3 — 2026-10-26

Visual NetLAB (o mesmo do NetNOC):
- Dois temas novos, **NetLAB escuro** (padrão) e **NetLAB claro**: fundo de ondas, painéis de vidro translúcidos com cantos arredondados, fonte Inter embutida e destaque laranja.
- Quem estava no tema padrão antigo (Claro) passa para o NetLAB escuro uma vez; quem escolheu outro tema continua nele.
- Diálogos com o gradiente do NetLAB, menus e botões arredondados.
- Extensão: popup, configurações e botão "Baixar este vídeo" no mesmo visual (vidro, ondas, Inter, laranja), claro e escuro automáticos.

## 0.1.2 — 2026-10-25

Desempenho:
- Cada conexão junta até 2 MB antes de gravar e grava fora do lock, em thread própria: menos chamadas de disco e nenhuma conexão esperando outra.
- Bytes recebidos mas ainda não gravados nunca são salvos como baixados (retomada segura após fechar o app).
- Segmentos terminados vizinhos são juntados ao retomar.
- Junção de vídeo + áudio sem `faststart`: uma regravação completa do arquivo a menos.
- `downloads.json` em JSON compacto, gravado fora do runtime e sem gravações sobrepostas.
- Lista principal só é redesenhada quando algo muda; ordenação, contagens e seleção mais baratas.
- Extensão: o monitor de mídia ignora imagens, scripts, CSS e fontes.

## 0.1.1 — 2026-10-25

Extensão do navegador:
- Português e inglês (segue o idioma do navegador).
- Popup: colar um link e enviar, "Baixar o vídeo desta página" e liga/desliga da captura de downloads.
- Configurações: botão "Testar conexão" com o app.
- Tema escuro automático e cores da nova identidade.
- Cookies do site só são enviados ao app quando o site exige login.
- Removida a permissão `tabs`.
- Correções: vazamento de memória do botão de vídeo, cliques sem tecla não acordam mais a extensão, páginas sem vídeo não fazem trabalho em segundo plano, padrões inválidos na lista de sites não quebram a página.

App:
- `/resolve` informa `needLogin` e aceita `login: true` para usar os cookies direto.
- Avisos de propriedades obsoletas do Slint corrigidos.

## 0.1.0 — 2026-10-25

- Primeira versão do EdsDown.
- Atualização automática assinada (Ed25519) a partir dos releases deste repositório.
- Novo ícone e identidade.
