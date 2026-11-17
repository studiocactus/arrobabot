# Registro de validação

## Atualização 0.20.32

Publicação das correções da 0.20.31 (fio usando `event.message_id` e canal de terceiros somente pelo bot/nome) com a validação Windows estabilizada. O Playwright passou a usar 60 s por cenário e uma repetição no CI, porque dois cenários diferentes falharam por timeout de clique no runner, sem relação com as mudanças de produto.

Executado em Linux: `npm run check`, 188 testes Vitest, `npm run build`, 9 testes de scripts, `npm run update:check`, documentação e 474 testes Rust (0 falhas, 3 ignorados). A CI Windows no push repete a suíte e publica o instalador assinado. Não houve teste com canal de terceiros real nem espectador real.

## Atualização 0.20.31

Correção do fio de resposta: o BotLive usava o ID da notificação do EventSub como pai e a Twitch recusava com “Message cannot be replied to”. O fio agora usa `event.message_id`, o ID real da mensagem de chat; o ID da notificação continua na deduplicação.

Também foi adicionado o canal de terceiros por nome: o proprietário autoriza só a conta do bot, digita o login do canal e o ID é resolvido ao conectar. O perfil fica restrito ao proprietário; chat/comandos/overlays locais funcionam, e os eventos que exigem a conta do canal continuam indisponíveis.

Executado em Linux: `npm run check`, 188 testes Vitest, `npm run build`, 9 testes de scripts, `npm run update:check` e a suíte Rust com teste novo de isolamento do perfil de terceiros. A CI Windows compila, roda Rust/Playwright e publica o instalador assinado. Não houve conta real de terceiros nesta validação.

## Atualização 0.20.30

O gatilho passou a casar, mas a Twitch recusava o envio com HTTP 400 e o Histórico não mostrava o motivo. A versão valida antes do envio se o token do bot é da conta registrada, tem `user:write:chat` e o mesmo Client ID, e exibe o corpo do erro e o `drop_reason` da Twitch quando a mensagem é recusada.

Executado em Linux: `npm run check`, 188 testes Vitest, `npm run build`, 9 testes de scripts, `npm run update:check` e 472 testes Rust (0 falhas, 3 ignorados). A CI Windows no push compila a checagem nova, roda Rust e Playwright e publica o instalador assinado. Não houve teste com a conta real; o novo texto deve revelar o motivo exato no próximo envio.

## Atualização 0.20.29

`Windows error 8` no Credential Manager é `ERROR_NOT_ENOUGH_MEMORY` e, na prática, cofre cheio. A versão adiciona um terceiro caminho de gravação: arquivo criptografado com DPAPI na pasta de dados, vinculado ao usuário do Windows, usado quando o cofre normal e o Credential Manager com persistência local falham.

Executado em Linux: `npm run check`, 188 testes Vitest, `npm run build`, 9 testes de scripts, `npm run update:check` e 472 testes Rust (0 falhas, 3 ignorados). O código DPAPI e o teste de gravação/leitura/exclusão são compilados e executados pela CI Windows no push, que também gera o instalador assinado. Não houve homologação com contas reais nem execução em Windows local.

## Atualização 0.20.28

Correção do salvamento de credenciais no Windows. O OAuth concluía, mas o `keyring` usava persistência `ENTERPRISE` e podia ser recusado pelo Credential Manager. A versão mantém o cofre normal como primeira opção e, no Windows, tenta o mesmo Credential Manager com persistência `LOCAL_MACHINE`; a mensagem final passa a mostrar o código do Windows sem expor segredo.

Executado em Linux: `npm run check`, 188 testes Vitest, `npm run build`, 9 testes de scripts, `npm run update:check` e 472 testes Rust (0 falhas, 3 ignorados). O código Windows do fallback e o teste de gravação/leitura/exclusão no Credential Manager são compilados e executados pela CI Windows no push, junto com o instalador assinado. Não houve homologação com contas reais nem execução em uma máquina Windows local.

## Atualização 0.20.27

QA de ponta a ponta do código com correções de portabilidade, política de segurança e reconexão. O build Rust passou a compilar fora do Windows (o TTS continua Windows-only, agora com mensagem explícita); a CSP libera a API local de áudio e os CDNs de emotes/Spotify usados pela prévia; alterar nome/ID do canal desconecta a sessão antiga; e o teste da LivePix não depende mais do cofre real.

Executado: `npm run check` aprovado; 188 testes Vitest (3 novos de CSP); 141 cenários Playwright aprovados (os 12 de voz usaram o Chromium do sistema por limitação ARM/musl do ambiente de QA); 472 testes Rust aprovados, 0 falhas e 3 ignorados, incluindo o novo teste de troca de canal; `npm run build`, `npm run test:updates` (9/9), `npm run update:check` e `npm run docs` (33 capítulos) aprovados.

A compilação Windows assinada, o instalador NSIS/MSI e a publicação do manifesto ficam a cargo da CI do GitHub no push da `main`; o resultado real da CI é registrado na release. Não houve homologação com contas reais de Twitch, YouTube, Kick, Discord, Spotify, LivePix ou Pulsoid, nem com OBS, Voicemod ou Windows reais — essa pendência externa continua na matriz de aceite e não é declarada como concluída por esta validação.

## Atualização 0.20.14

Discord: conexão automática ao abrir para perfis ativados, reconexão por heartbeat, evento de membro corrigido, controles de cargo na tela, regras de moderação separadas e aniversário pelo horário local. Shoutout e ganks: painel de raid com destaque, mensagem fixa ou IA e correção da duplicação do fluxo ao salvar após ativar. O diagnóstico detalhado do Discord está em [Auditoria Discord](AUDITORIA-DISCORD.md).

`npm run check` e `npm test` passaram; Vitest registrou 170 testes. `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib -j 1` registrou 390 aprovados e 2 ignorados. A suíte completa Playwright aprovou 97 telas, inclusive Discord, Shoutout e catálogo de variáveis. Os nove testes dos scripts de atualização passaram; `npm run docs` gerou o manual com 30 capítulos e `npm run update:check` passou. A compilação release local gerou o executável e instaladores MSI/NSIS. A assinatura do atualizador será feita pelo workflow de publicação; a etapa local foi interrompida quando pediu a senha da chave. As integrações reais com Discord e Twitch continuam pendentes de validação nas contas do proprietário.

## Atualização 0.1.18

Compilação TypeScript/Vite, 29 testes Vitest, 22 cenários Playwright, 98 testes Rust e oito testes dos scripts de atualização aprovados. A entrega tem seis partes independentes: uma única resposta quando vários fluxos casam na mesma mensagem, contador `{{commandCount}}` ligado sozinho ao gravar (com migração dos comandos antigos), backup diário em pasta escolhida com retenção de dia/semana/mês e extensão `.botlivebak`, ação **Punir na Twitch** com alvo configurável, aviso de variável local sem origem no editor (corrige o timer Donate) e variações de comando separadas por vírgula.

Verificações desta versão:

- Núcleo Rust: 98 testes aprovados, sendo 12 novos: variações do comando e regras da punição em `model.rs` (`command_trigger_accepts_variations_separated_by_commas`, `command_variations_and_punish_rules_are_validated`), vencedor único e retenção só das ações de resposta em `engine.rs` (`only_the_most_specific_trigger_publishes_when_several_match`, `only_reply_actions_are_held_back_from_the_losing_flow`), ligação e migração do contador em `command_counter.rs`, caminhos relativos, ida e volta do arquivo e retenção com datas fixadas em `backup.rs`, e três de integração para deduplicação, punição e operações de backup do proprietário.
- Interface: 22 cenários Playwright aprovados, sendo 4 novos em `tests/ui/punish-and-backup.spec.ts` (painel da punição com modo, duração, alvo e avisos; variações de comando aceitas com dica nos dois editores; aviso de variável local que some com `|default:`; e o cartão de backup com pasta, retenção, botão bloqueado sem pasta e recusa fora do desktop).
- `npm run check` (TypeScript) e `npm run test`: 29 testes Vitest aprovados, sendo 4 novos de `missingLocals` em `src/variableCatalog.test.ts`.
- Scripts de atualização: 8 testes aprovados e `npm run update:check` aprovado com as notas 0.1.18.
- `npm run build` (tsc + Vite) e `npm run docs` aprovados; manual HTML regerado com os capítulos 03, 04, 07 e 08, além de `docs/VARIAVEIS.md` e `docs/MATRIZ-DE-ACEITE.md`.
- Na primeira execução da suíte completa o cenário antigo `updates.spec.ts` falhou porque o cartão novo de backup tratava a resposta nula da prévia de navegador como lista e derrubava a tela de Configurações. O componente foi endurecido, o cenário passou isolado e a suíte completa voltou a aprovar os 22 cenários, sem alteração de código entre essas duas execuções.
- Em uma das cinco execuções da suíte completa o cenário antigo `app.spec.ts:105` falhou uma vez com texto duplicado na resposta do catálogo de variáveis; ele passou nas outras quatro execuções completas e em três isoladas. O caminho de inserção não foi alterado nesta versão e a falha, intermitente, não foi reproduzida nem corrigida.

Sem contas OAuth nesta validação não houve punição real na Twitch nem envio de chat: o caminho foi comprovado pela recusa de eventos sem conta da Twitch, pela prévia que não pune e pelas validações de entrada, o que não equivale à homologação de um timeout, ban ou aviso em canal ao vivo. O backup foi exercitado em pasta temporária do próprio disco, com verificação de que as chaves não aparecem no arquivo; não houve teste em rede, em disco cheio nem em pasta removida durante a gravação. Os registros abaixo descrevem verificações históricas das versões anteriores.

## Atualização 0.1.17

Compilação TypeScript/Vite, 25 testes Vitest, 18 cenários Playwright, 86 testes Rust e oito testes dos scripts de atualização aprovados. A entrega é composta por quatro funções independentes: a variável `{{random:min,max}}`, a opção **Responder a quem enviou**, o gatilho **Chamada pelo nome do bot** com campo de lista por vírgula e área que cresce com o texto, e os emotes da Twitch nas respostas da IA.

Verificações desta versão:

- Núcleo Rust: 86 testes aprovados, sendo novos os três do módulo de emotes (`keeps_channel_emotes_first_and_never_repeats`, `stops_at_the_prompt_limit` e `cache_roundtrip_reads_back_what_was_stored`), os dois do sorteio em `variables.rs` (`random_stays_inside_the_range_and_writes_decimals_with_a_comma` e `random_explains_a_bad_range_instead_of_sending_a_hole`), os dois do gatilho em `model.rs` (`mention_trigger_waits_for_one_of_the_bot_names` e `mention_preview_calls_the_bot_and_the_flow_needs_a_name`), a regra de emote em `ai.rs`, o fio da resposta em `platforms.rs`, a citação no Discord, e as asserções de `{{random:3,3}}` e `{{random:3.0,3.0}}` em `variable_templates_are_single_pass_bounded_and_typed`.
- Interface: 18 cenários Playwright aprovados, sendo 4 novos em `tests/ui/random-reply-mention.spec.ts`: ficha **Número sorteado** que insere `{{random:1,50}}` e mostra em **Opções** a explicação da faixa no lugar de alternativa e formato; gatilho **Chamada pelo nome do bot** presente na lista, com a dica de lista por vírgula e palavra inteira, e **Responder à pessoa que enviou** que sobrevive a salvar e reabrir; o mesmo interruptor no comando simples, também persistido; e o quadro **Como a IA deve responder** que cresce com o texto e para no teto de 42vh.
- `npm run check` (TypeScript) e `npm run test`: 25 testes Vitest aprovados, incluindo o do catálogo de variáveis para a ficha de sorteio.
- Scripts de atualização: 8 testes aprovados e `npm run update:check` aprovado com as notas 0.1.17.
- `npm run build` (tsc + Vite) e `npm run docs` aprovados; manual HTML regerado com os capítulos 03, 04 e 08 e `docs/VARIAVEIS.md` atualizados.
- Em uma das três execuções da suíte completa o cenário antigo `app.spec.ts` "catálogo de variáveis insere marcador e informa limite da prévia web" falhou por corrida entre o preenchimento do campo **Resposta** e a inserção da ficha; ele passou isolado e nas outras duas execuções completas, sem alteração de código entre elas. O fato está registrado aqui e nas notas da versão.

Sem contas OAuth configuradas nesta validação não houve envio real de chat, destaque, anúncio nem leitura de emotes da Twitch: o módulo de emotes foi comprovado pela composição da lista e pela persistência no perfil (testes unitários), o que não equivale à homologação da API da Twitch em canal ao vivo. A resposta direcionada foi verificada na persistência do fluxo; o fio real no chat depende da autorização vigente. Os registros abaixo descrevem verificações históricas das versões anteriores.

## Atualização 0.1.16

Compilação TypeScript/Vite, 24 testes Vitest, 14 cenários Playwright, 77 testes Rust e oito testes dos scripts de atualização aprovados. A entrega corrige a IA das Automações: o caminho da chamada passa a ser montado pelo provedor para não duplicar o endereço, o erro passa a dizer qual é a ação (404 aponta o endereço usado, 401 e 403 a chave, 429 o limite), texto de análise é recusado antes de ir para o chat, o caso de modelo que gasta os tokens raciocinando ganha aviso próprio, o orçamento de tokens aumenta para os modelos que pensam antes de responder, o gatilho Mensagem contém aceita lista separada por vírgula e a marca no topo esquerdo passa a ser BotLive.

Verificações desta versão:

- Núcleo Rust: 77 testes aprovados, sendo 3 novos: composição do caminho por provedor com conversão de `/api/chat` e caminho completo reaproveitado, aberturas de análise em inglês e português barradas sem afetar resposta normal, e lista por vírgula no gatilho contém com a primeira opção na prévia.
- Interface: 14 cenários Playwright aprovados, com as asserções novas da marca `BotLive` na barra lateral e da dica de lista por vírgula em **Texto que dispara** (ausente em Comando, visível em Mensagem contém); `npm run check` e 24 testes Vitest aprovados.
- Sonda HTTP real sem chave: `POST https://ollama.com/api/chat/chat/completions` respondeu 404, que era o endereço montado antes da correção, e `POST https://ollama.com/v1/chat/completions` respondeu 401, confirmando que o caminho corrigido existe e pede chave.
- Scripts de atualização: 8 testes aprovados, `npm run update:check` aprovado com as notas 0.1.16 e `npm run build` aprovado.
- Diagnóstico dos sintomas relatados feito sobre o banco e o log locais do aplicativo, sem alterar dados de usuário.

Sem chave de API nesta validação não houve geração real de um modelo pago: o caminho corrigido foi comprovado pela sonda HTTP e por teste unitário, o que não equivale à homologação de uma resposta do provedor. Modelos com raciocínio muito extenso ainda podem estourar o orçamento de tokens e, nesse caso, viram erro claro no Histórico em vez de resposta publicada. Os registros abaixo descrevem verificações históricas das versões anteriores.

## Atualização 0.1.15

Compilação TypeScript/Vite, 24 testes Vitest, 14 cenários Playwright, 74 testes Rust e oito testes dos scripts de atualização aprovados. A entrega torna a tela de Automações mais amigável sem remover funções: seções recolhíveis no painel do bloco, ajuda longa em resumo recolhível, erros técnicos traduzidos para português com o texto original em "Detalhes técnicos", dica de que a ordem vem das conexões e aviso na troca do modo simples para o editor visual.

Verificações desta versão:

- TypeScript: `npm run check` aprovado após as mudanças no editor de fluxos e no tradutor de erros.
- Tradutor de erros: 7 testes Vitest novos em `src/errors.test.ts` aprovados; mensagens já escritas em português são preservadas e textos técnicos ganham frase em português, mantendo o original no detalhe.
- Interface: 14 cenários Playwright aprovados, incluindo o novo `tests/ui/flow-inspector.spec.ts` (seções abertas e recolhidas, estado recolhido que sobrevive à edição de campos, dica de ordem por conexão, recusa de salvar com mensagem em português sem detalhe técnico, aviso da troca simples → visual e retorno ao modo simples após salvar no visual). Os 13 cenários existentes passaram sem alteração.
- Núcleo Rust: 74 testes aprovados; nesta entrega não houve alteração de backend.
- Scripts de atualização: 8 testes aprovados e `npm run update:check` aprovado com as notas 0.1.15.
- Inspeção visual do editor em 1440 px e 720 px: seções alinhadas, sem texto vazando das caixas e sem rolagem horizontal do documento.

Os erros técnicos foram exercitados por teste unitário do tradutor; não houve falha real de rede, de disco ou de permissão observada na tela. Sem contas OAuth configuradas não houve envio real de chat nem homologação de eventos nas plataformas. Os registros abaixo descrevem verificações históricas das versões anteriores.

## Atualização 0.1.14

Compilação TypeScript/Vite, 17 testes Vitest, 13 cenários Playwright, 74 testes Rust e oito testes dos scripts de atualização aprovados. Regressões cobrem silêncio em erros HTTP 401/429/500, isolamento e limites de memórias, seleção do corpus de knowledge, limpeza de texto e separação de timers. Os erros de API foram simulados localmente; não representam homologação de um provedor pago ou do servidor Discord do usuário. Não houve medição de latência em produção. As restrições locais de subprocessos exigiram nova execução autorizada de parte dos comandos. Os registros abaixo descrevem verificações históricas das versões anteriores.

## Verificações realizadas

- TypeScript: `npm run check` aprovado após as alterações de comunidade e onboarding.
- Editor de fluxos: 4 testes Vitest aprovados.
- Interface: 3 cenários Playwright aprovados (navegação/CRUD/persistência, janela estreita e personalização/restauração da cor).
- Build Vite de produção aprovado com os módulos e temas atualizados.
- Núcleo Rust: 17 testes aprovados (16 da suíte funcional e 1 de regressão da configuração do atualizador). A suíte inclui execução ordenada, cooldown, isolamento, presets, reembolsos, transações, reabertura SQLite, autenticação WebSocket, permissões e filtro de IA. Inclui também limites de músicas, emissão de overlay e transporte de configurações de pontos e tema em presets.
- Compilação Windows concluída: executável, instalador NSIS e MSI gerados. Abertura nativa verificada: painel renderizado, sem o banner de prévia. Corrigidos o manifesto Common Controls e a configuração de inicialização do atualizador. A instalação em máquina limpa não foi testada.

## Ambiente

Windows x64, Node.js 25, Rust MSVC 1.98.1 e Visual Studio Build Tools 2022. A compilação usa um job e não gera símbolos de depuração para reduzir consumo de memória. O ambiente apresentou limitação de paginação em builds paralelos.

## Limite de verificação

Sem contas OAuth do usuário, não houve envio real de chat nem homologação de eventos nas plataformas. A prévia de navegador não valida IPC, cofre, OAuth ou módulos nativos. Os screenshots em artifacts documentam somente a interface testada.

Houve falha temporária da revisão automática de aprovação. A revisão voltou a funcionar e os testes de interface foram executados normalmente.

## Manual de uso

Manual HTML offline verificado em 22/09/2026 no Microsoft Edge: 15 capítulos, destinos dos links internos, busca por conteúdo e sem acentos, limpeza da busca, estado sem resultados, impressão com todos os capítulos, imagem incorporada e leitura em janela de 390 px sem rolagem horizontal. Nenhum erro JavaScript ou requisição de rede ocorreu durante a leitura. Os links externos não fazem parte dessa validação.

## Sistema de variáveis — 23/09/2026

- 21 testes Rust aprovados: inclui quatro novos cenários para expansão sem recursão, filtros, erros, persistência, isolamento por perfil/plataforma/pessoa, sessão temporária, 400 incrementos concorrentes, simulação sem gravação, prévia e autorização. A execução real de uma sequência foi verificada por overlay local, sem enviar chat externo.
- 4 testes Vitest aprovados; TypeScript e build Vite aprovados.
- 4 cenários de interface aprovados no Edge (3 existentes e o novo catálogo/gerenciador). O novo cenário passou após corrigir um seletor do teste; a inserção de marcadores já estava funcionando. A prévia nativa é coberta pelo teste de RPC Rust; o navegador verifica a indicação de que essa execução exige o desktop.
- O manual passou a ter 16 capítulos, incluindo a referência de variáveis.

- Entrega Windows atualizada em 23/09/2026: executável, NSIS e MSI compilados. Inicialização da release e RPC snapshot verificados. O Windows não aceitou isolar a pasta de dados via APPDATA, então a edição pela janela nativa foi omitida para preservar os perfis existentes; a gravação e a prévia foram verificadas por RPC em banco temporário nos testes Rust.
- Manual de 16 capítulos verificado: busca, links internos, tabelas de variáveis, impressão, tela de 390 px e ausência de requisições de rede. Hashes da entrega conferidos após a cópia.

## Usabilidade das variáveis — 23/09/2026

Editor com inserção na posição do cursor e substituição da seleção; atalhos por nome; leitura visual por etiquetas; catálogo por categorias; alternativa e formato por seletores. Gerenciador com tipos Texto, Número, Sim/Não e JSON avançado. Sete testes Vitest aprovados (incluem seleção, Unicode, filtros e preservação dos marcadores), verificação TypeScript aprovada e quatro cenários Playwright aprovados no Edge. A comparação com funções do Streamer.bot foi registrada na matriz, separando funções implementadas e pendências.

A versão com o editor simplificado foi empacotada em executável, NSIS e MSI. Inicialização nativa e RPC snapshot aprovados; hashes da pasta entrega atualizados e conferidos. O cálculo de variáveis não mudou nesta revisão: os 21 testes Rust registrados acima continuam como evidência do motor; os testes desta revisão cobrem a interface e os auxiliares de edição. A última correção descarta prévias antigas quando o conteúdo é editado durante o cálculo.

## Canal GitHub e versão 0.1.1

Configuração do atualizador com endpoint oficial e chave pública embutidos, assinatura em secrets, script de versão e hook de commit. Validação local: 22 testes Rust, 7 Vitest, 4 Playwright e 3 testes Node do script de atualização aprovados; TypeScript e build Vite aprovados. O primeiro ensaio de interface esgotou o tempo no servidor de desenvolvimento; a suíte passou com a configuração final, que inicia uma prévia de produção isolada na porta 1421. O stage foi revisado sem chaves privadas, binários ou dados locais. A primeira release remota será validada pelo workflow após o push; não confundir configuração pronta com publicação já concluída.
# Verificação de timers, contadores e manual — 0.1.6

Executados: 36 testes Rust, dez Vitest, nove Playwright e sete testes de scripts de atualização. Compilação TypeScript/Vite aprovada. Após ajustes finais de navegação e editor, os dois testes Playwright de timers e manual foram repetidos e passaram; os 36 testes Rust foram repetidos após a proteção contra disparo de configuração antiga e passaram.

Os novos testes verificam: contagem atômica com eventos concorrentes, persistência, remoção com comando, isolamento entre perfis, permissões, cooldown, simulação sem gravação, timer direcionado, bloqueio offline e de eventos externos reais, descarte após edição, intervalos independentes e ausência de recuperação acumulada. A interface verifica criação/reabertura de timer e contador. O manual verifica vinte capítulos, grupos, links e âncoras antigas, busca, tabelas, impressão e largura de 390 pixels. Captura desktop do manual inspecionada visualmente.

Uma verificação inicial detectou rolagem horizontal de três pixels na barra com novos botões em 720 pixels; o layout foi corrigido e a suíte passou. Uma compilação inicialmente esbarrou na restrição de criação de processos do sandbox; a execução autorizada passou. Não houve teste de envio periódico com conta real de Twitch/YouTube nem migração sobre o aplicativo do usuário em execução.

## Verificação da reorganização de telas — 0.1.7

Executados após a separação em Comandos, Timers, Respostas e sons e Contadores: `npm run check` (TypeScript), dez testes Vitest, sete testes dos scripts de atualização (`npm run test:updates`) e nove cenários Playwright no Edge, todos aprovados. O manual offline foi regerado pelo gerador, que validou os vinte capítulos e os links internos.

Os testes de interface foram ajustados à nova navegação: a configuração de respostas é aberta pela entrada do menu lateral, o timer é criado a partir da tela Timers e o comando com contador é criado em Comandos. O cenário de timers passou também a abrir Contadores, confirmar que o comando aparece listado e gerar a captura correspondente.

Verificado em execução pontual da interface que apenas um item da barra lateral permanece em estado ativo por vez e que a navegação com quatro entradas a mais não produz rolagem na barra lateral nem rolagem horizontal em janela estreita. Nenhum arquivo Rust foi alterado nesta revisão, então a suíte de 36 testes Rust não foi reexecutada; a compilação do pacote Windows, a instalação sobre a versão anterior e a homologação com contas reais também não foram realizadas aqui.

## Geometria, listas do painel, ícone da barra lateral e atualização por instalador — 0.1.9

Executados após o Sprint A de geometria, a correção do logo espremido, a correção da barra de tarefas e a conversão das duas listas do painel em accordion: `npm run check` (TypeScript), dez testes Vitest, sete testes dos scripts de atualização (`npm run test:updates`), dez cenários Playwright no Edge e 52 testes Rust (`cargo test --locked --lib -j 1`), todos aprovados. O manual foi regerado pelo gerador com vinte e um capítulos e o Playwright foi reexecutado logo em seguida, ainda com dez cenários aprovados.

Medições na prévia de produção na porta 1421: ações de botão todas em 40 px (antes 37, 38, 39, 40 e 52), campos `input` e `select` todos em 40 px (antes `select` em 40 e 42 e `input` em 27, 37 e 40), diferença de altura entre `select` e `input` na mesma linha igual a zero em todos os pares medidos, `.icon-button` em 32 px, logo em 35×35 em 1440, 1280 e 1100 px e 34×34 em 900 e 760 px, e overflow horizontal de 0 px a 390 px nas telas de Visão geral, Discord, Comandos, Comunidade e Configurações, contra 147 px no Discord antes da correção do `flex-wrap`.

As listas de Respostas por TXT e Sons por espectador deixaram de renderizar `<section class="card">` dentro de um `<Card>`, que custava 510 px por regra e 719 px por pessoa, sempre expandidos. Medições na mesma prévia com três regras e três pessoas: custo por item fechado de 56 px, espaço entre itens de 0 px (antes 24 px de margem mais 48 px de padding), 1.715 px → 425 px na lista de regras e 2.751 px → 834 px na de pessoas com tudo recolhido, e altura do documento de 5.082 px → 3.282 px. A mesma tela em 1440 px e 390 px: overflow horizontal 0, nenhum elemento para fora da janela, nenhum botão sem nome acessível e nenhum alvo abaixo de 30 px (só os controles de ativar em 33×19 px, achado P1 anterior); nas linhas fechadas `aria-expanded="false"` e `inert` presentes, e o foco na linha mede 953×40 px em 1440 px e 197×40 px em 390 px. O teste do painel foi ampliado para cobrir recolher (linha abaixo de 120 px, `inert` e `aria-expanded="false"`), expandir (linha acima de 300 px, `inert` removido e campo visível de novo) e remover pessoa.

A correção do ícone sumindo da barra de tarefas foi verificada por leitura do script NSIS e do instalador gerado, não por uma atualização executada: o template `src-tauri/installer.nsi` derivado da tauri-bundler 2.11.5 marca a opção "Não desinstalar" como padrão durante a atualização, o arquivo `src-tauri/installer-hooks.nsh` é incluído na linha 52 do instalador gerado e o patch aparece na linha 309. O caminho silencioso/automático (`/P`) continua idêntico ao da Tauri. Nenhuma instalação ou atualização real foi executada nesta máquina: a instalação em máquina limpa não foi testada e a instalação sobre a versão anterior, que é a causa original do problema, também não foi executada e conferida.

Abertura nativa verificada em 25/09/2026: `botlive.exe` da release renderizou o painel com a janela intitulada "BotLive", respondeu ao fechamento normal e a instância de teste foi encerrada sem afetar o aplicativo do usuário em execução em outro caminho. A entrega foi regerada no mesmo dia com `npm run package` para incluir as listas em accordion — executável, NSIS, MSI e as duas assinaturas do atualizador — e reaberta para conferir a inicialização; os três hashes foram conferidos individualmente por `certutil` contra `entrega/SHA256SUMS.txt`. Os binários 0.1.0 anteriores permanecem preservados em `entrega/0.1.0/`.

Para conferir o recolhimento das listas não serve o `toBeHidden` do Playwright: ele mede a caixa do próprio elemento e ignora o corte por `overflow` do ancestral. A transição de `grid-template-rows` leva 220 ms enquanto os atributos já mudam no primeiro render, então a asserção usa `expect.poll` sobre a altura da linha.

## Prévia fiel ao gatilho e nome sorteado de espectador — 0.1.10

Executados após a correção da prévia de variáveis para o gatilho de timer e a criação de `{{randomViewer}}`: `npm run check` (TypeScript), onze testes Vitest, sete testes dos scripts de atualização (`npm run test:updates`), dez cenários Playwright no Edge, 54 testes Rust (`cargo test --locked --lib -j 1`), `npm run build` e o gerador do manual com vinte e um capítulos, com o Playwright reexecutado logo em seguida, e `npm run update:check` aprovando versões e registros.

A causa do erro relatado foi confirmada no código: `Variables.tsx` enviava sempre `kind:'chat'`, `user:'Ana'` e `userId:'test-user'`, e `lib.rs` usava esse evento sem consultar o gatilho, enquanto `timers.rs` monta o disparo real com `user:"BotLive"` e `user_id` vazio. A prévia de um timer, portanto, mostrava um nome que a produção nunca entrega. `model::preview_event` passou a entregar o evento do gatilho antes de construir o contexto: o timer usa o mesmo construtor de `timers.rs`, incluindo `timerId` e `timerRevision`, a voz entrega a voz local do streamer, comando e mensagem contém reescrevem a mensagem de teste para começar pelo texto que dispara, e os demais gatilhos recebem o tipo de evento escolhido. O botão **Simular timer**, que refez o evento à mão e ficava sem `timerRevision`, passou a usar a mesma construção. O diálogo de comando, o de timer e o editor visual passaram a mandar o fluxo aberto para o editor de mensagem, de modo que a prévia do editor simples calcula ações na ordem, condições e variáveis locais como o editor visual já fazia; em gatilho de timer, os campos de teste deixam de aparecer e a explicação do evento real ocupa o lugar deles.

`{{randomViewer}}` lê `community.names`, cadastro que `modules::chat` preenche a cada mensagem recebida e que é apagado em cascata junto com o perfil. O sorteio acontece em `Context::new`, portanto uma vez por execução. Com o cadastro vazio o marcador é ausente e a renderização devolve o erro documentado de variável ausente; com `|default:` devolve a alternativa.

Três testes novos cobrem a correção: `model::tests::preview_event_follows_the_trigger`, para o evento de timer (BotLive, sem ID, mensagem vazia e `simulated` preservado), de comando (`!minecraft` no lugar do `!oi` de teste), de contém, de voz e de seguidor; `integration_tests::timer_preview_delivers_the_real_event_and_sorts_a_chatter`, que verifica cadastro vazio → `{{randomViewer}}` ausente e `{{randomViewer|default:alguém}}` → "alguém", depois de uma mensagem recebida → "Ana", e prévia com dados de teste de chat → `BotLive||timer`; e a asserção de rótulo de catálogo em `variableCatalog.test.ts`. No Playwright, `tests/ui/timers.spec.ts` passou a abrir a prévia de um timer e conferir que a explicação do evento real está visível, que os campos de teste não existem e que **Conferir variáveis** segue desabilitado fora do aplicativo desktop, com o resultado em `artifacts/timer-preview-note.png`.

Limites registrados: o cadastro só tem quem escreveu no chat; o sorteio não pondera por frequência nem por tempo e não garante não repetir a mesma pessoa em disparos consecutivos; `{{userId}}` vazio num timer continua não interrompendo a ação, porque a variável existe no contexto e só chega como string vazia — o que mudou foi a prévia deixar de esconder isso. Nenhuma mensagem foi publicada em chat durante a validação e o cálculo da prévia não envia nada. O cálculo foi conferido pelo teste de integração, que chama o mesmo endpoint usado pelo aplicativo desktop; uma conferência manual dentro do aplicativo desktop não foi executada nesta máquina.
