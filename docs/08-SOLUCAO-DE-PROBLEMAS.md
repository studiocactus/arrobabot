# Solução de problemas

## Primeiro diagnóstico

1. Confirme que está no aplicativo desktop.
2. Confira o perfil ativo.
3. Reproduza a falha uma vez e anote o horário.
4. Abra Histórico e procure o primeiro erro relacionado.
5. Siga a orientação correspondente abaixo.

Não precisa apagar o perfil para testar uma configuração. Excluir pode destruir notas, comandos e saldos úteis ao diagnóstico.

## Abertura e instalação

| Sintoma | O que verificar |
|---|---|
| O atalho informa que não encontrou o executável | Confira entrega/BotLive.exe; o atalho deve ficar na raiz do projeto |
| Janela não aparece ou fecha imediatamente | Use o pacote corrigido da entrega; confirme Windows x64 e WebView2; registre a versão e o erro |
| Faixa PRÉVIA NO NAVEGADOR | Abra o executável; a prévia não executa o motor nativo |
| Dados da prévia não aparecem no desktop | São armazenamentos separados, sem migração automática |
| Porta local ocupada | Feche outra instância, ou altere a porta em Configurações e reinicie |

## Contas e conexões

| Mensagem ou sintoma | Próximo passo |
|---|---|
| Informe o Client ID | Use o identificador do aplicativo registrado, não o nome do canal |
| Conta errada vinculada | Refaça a autorização, conferindo a conta no site |
| Autorização pendente | Termine a etapa no navegador e aguarde antes de clicar novamente |
| Porta 43827 ocupada | Termine a outra autorização ou feche a instância duplicada; tente novamente |
| Tempo de autorização terminou | Inicie uma nova autorização e conclua em até três minutos |
| A plataforma recusou a autorização | Confira cliente, segredo, retorno e habilitação da conta de teste |
| Autorização expirou | Reautorize a conta correspondente |
| Não foi possível salvar no cofre do sistema | Se a mensagem trouxer **Windows error 8**, o Credential Manager do Windows está cheio. Na 0.20.29 o BotLive tenta o cofre normal, o mesmo Credential Manager com persistência local e, por fim, um arquivo criptografado com DPAPI na pasta de dados; a autorização funciona mesmo com o cofre cheio. Limpar entradas antigas em **Painel de Controle → Gerenciador de Credenciais → Credenciais do Windows** continua recomendado. Se os três caminhos falharem, a mensagem mostra os códigos; execute o app e o instalador como administrador e abra o Histórico |
| Reconectando repetidamente | Consulte o erro; confira internet, IDs, autorização e permissões |
| Envio recusado: HTTP 400 | Na 0.20.30 o Histórico mostra o motivo da Twitch. Confira se o ID do bot é o da conta nightzoom, se o token do bot foi autorizado com `user:write:chat` no mesmo Client ID e se o ID do canal é numérico. Bot fora do canal ou canal só para seguidores/assinantes também recusa: torne o bot moderador. Mensagem idêntica em menos de 30 s é recusada mesmo com tudo certo |
| Bot responde uma vez e para | Confira o intervalo e o texto: a Twitch recusa mensagem idêntica em menos de 30 s. Para testar outro fluxo, use uma conta que não seja a do bot e confirme o gatilho exato |
| Teste envia, mas !oi não recebe resposta | Conecte a recepção e teste com uma conta diferente da conta do bot |
| YouTube sem chat ativo | Confira vídeo da live atual, chat habilitado e IDs; reconecte |
| Kick exige webhook | A recepção precisa da ponte pública externa; o botão de conectar não a cria |

## Comandos e fluxos

| Sintoma | O que verificar |
|---|---|
| Não dispara | Perfil, chave Ativo, nome exato, papel do usuário e intervalos |
| Mensagem contém com várias palavras não dispara | Separe as opções com vírgula: basta uma delas aparecer na mensagem. Sem vírgula, o texto precisa aparecer inteiro; a prévia do editor usa a primeira opção |
| Funciona em simulação, mas não publica | Autorização de envio, conexão de entrada e permissões da plataforma |
| Fluxo importado não dispara | Fluxos importados começam desativados; revise e ative |
| Só parte das ações executa | O primeiro erro interrompe as próximas; confira condições opcionais |
| Editor recusa salvar | Conecte todos os blocos em uma única sequência, sem ciclos ou ramificações; o motivo aparece em português no topo do editor e o texto original fica em **Detalhes técnicos** |
| !pontos personalizado não executa | O módulo de pontos trata seu comando pronto antes dos fluxos |
| Espera inválida | O campo é em milissegundos; máximo 30000 |
| Resposta bloqueada | Revise a blocklist; a comparação encontra trechos dentro de palavras maiores |
| O público erra o nome do comando e nada dispara | Cadastre variações separadas por vírgula no campo Comando, como `!whislist, !whishlist, !wishlist`. Cada uma começa com `!`, não tem espaço e vale como palavra inteira |
| Vários fluxos respondem a mesma mensagem | Só um deles publica: vence o tipo do gatilho (comando, depois chamada pelo nome, depois contém, depois toda mensagem) e, entre iguais, o mais específico e o que aparece antes na lista de Automações. Os demais efeitos continuam e o Histórico registra **Outra automação já respondeu esta mensagem; os demais efeitos continuam** |
| A punição não executa | Perfil da Twitch com a conta do canal autorizada, gatilho restrito a Moderadores ou Só o streamer e alvo válido. Prévia e simulação nunca punem; veja o plano no Histórico |
| A punição avisa que o evento não tem conta da Twitch | O evento não trouxe um ID numérico; use um disparo real de chat, não a simulação |
| Anúncio, mensagem fixada ou destaque recusado | Autorize de novo as contas do bot e do canal, marque o bot como moderador do canal e leia o aviso no Histórico, que diz qual permissão falta |
| Criar clipe não executa | Só funciona com a live ligada e com a permissão de clipes: reautorize a conta do bot em Perfis (a autorização nova traz a permissão) |
| A Twitch limitou os pedidos do clipe | Espere alguns segundos e dispare de novo; clipe em sequência rápida é limitado pela Twitch |
| O link do clipe não aparece na mensagem | A etapa que usa `{{local.clipUrl}}` precisa vir depois da etapa de clipe; antes dela, a ação falha com Variável ausente e o editor já avisa |
| O link aparece mais de uma vez na mensagem do !pix | Não deve mais acontecer: o mesmo endereço sai uma vez só (a IA imita as respostas anteriores do bot e repetia o link junto do enfeite). Endereços diferentes continuam todos na mensagem |
| O clipe não cria e o Histórico cita canal offline | O alvo do clipe é o canal do perfil: confira em Perfis se a conta do canal é a sua conta de streamer (a conta do bot não serve de alvo) e se a live está de fato ligada |
| Quero contar quantas vezes alguém clipou | O comando pronto **Clipadores** (Comandos → Modelos) cria o clipe, soma em {{user.clips}} por pessoa e anuncia o número na resposta |
| O comando !pix não respondeu | A etapa de IA falhou e o fluxo parou antes de responder (comportamento documentado); confira a IA em Personalidade de IA e o erro no Histórico |

## IA e memória

| Sintoma | O que fazer |
|---|---|
| Ollama indisponível | Inicie o serviço e confira endereço/porta |
| Ollama sem modelos | Instale um modelo no Ollama e repita Detectar modelos locais |
| Escolha um modelo de IA | Preencha o identificador exato do modelo |
| HTTP 401 ou 403 do provedor | Confira chave e permissões da conta; o erro diz quando a chave recusada é o problema |
| HTTP 404 | O caminho do endereço não existe para o provedor escolhido; o erro traz o endereço completo usado na chamada, confira o endereço e não o modelo |
| HTTP 429 | Verifique limites e quota do serviço; aumente os intervalos do fluxo |
| A IA publica uma análise em inglês em vez de resposta | Nada mais é enviado nesse caso: o erro no Histórico diz que veio análise em vez da frase pronta. Troque o modelo ou ajuste a personalidade para português |
| O modelo gastou o limite de tokens raciocinando | Aumente o tamanho da resposta em **Como esta ação responde** ou escolha outro modelo |
| O provedor mudou | Salve a chave novamente para autorizar a nova origem |
| Resposta bloqueada pelo filtro de assuntos | Revise assuntos proibidos; a classificação adicional precisa responder no formato esperado |
| A IA não lembra de uma nota | Confira perfil, salvamento e palavras relacionadas na nota; busca lexical não lê tudo |
| Caminho de nota recusado | Use .md, / e apenas as pastas aceitas do vault |
| Mudança de caminho deixou duas notas | Salvar em outro caminho cria outro arquivo; não é renomeação |
| Copiar para Obsidian está desativado | Selecione uma nota e salve as alterações |
| Importar pasta é recusada | Confira se é pasta existente com arquivos .md em texto UTF-8, fora dos dados do aplicativo, com até 400 arquivos, 200 kB por arquivo e 12 MB no total |
| A base não entra na resposta | Confira **Usar a base nas respostas** e o interruptor do arquivo; depois de mudar, clique em **Salvar personalidade** |
| O nicho escolhido não aparece | O arquivo precisa ficar em `nichos/` com o mesmo nome do campo, sem a extensão .md, por exemplo `fps-competitivo` |
| A resposta não cita a categoria da live | A categoria vem da conexão com o canal; confira o perfil conectado e a linha de categoria registrada no **Histórico** |
| A resposta não usa emote nenhum | A lista chega na conexão e vale 12 horas; confira no **Histórico** a linha "Emotes da Twitch carregados para a IA" (categoria `ai`, informação) e a autorização da conta do bot. Com a busca falhando, há um aviso único por sessão e as respostas seguem sem emote até a nova tentativa, 5 minutos depois |
| Os emotes não parecem na resposta | É esperado: a regra pede no máximo um emote por resposta e deixa a maioria das respostas sem emote; o modelo decide onde cabe, e a escolha muda de uma resposta para outra |
| O contexto da live some | Esse estado fica só em memória e vale por 90 segundos; fechar o aplicativo, trocar de canal ou excluir o perfil zera |
| Obsidian não responde | Confira instância aberta, plugin, endereço local, chave e certificado confiável quando usar HTTPS |
| Variável ausente: local.aiResponse | A mensagem cita uma resposta da IA que nenhuma ação **anterior** do fluxo define (a ordem das etapas importa). Coloque **Gerar resposta da IA** antes de usar o valor, ou escreva `{{local.aiResponse\|default:sem resposta}}` no próprio marcador. O editor já mostra esse aviso sob o quadro da mensagem, e o caso clássico é um timer antigo, como o timer Donate, que citava o valor sem a ação de IA ao lado |

Erros HTTP são indícios, não diagnósticos completos. Verifique também o painel do serviço. Nunca envie a chave da API junto com uma captura de erro.

## Comunidade, áudio e OBS

| Sintoma | O que verificar |
|---|---|
| Pontos não aumentam a cada mensagem | Existe intervalo por pessoa; mensagens rejeitadas não são participação elegível |
| Ajustar saldo não altera a pessoa esperada | O campo exige ID do espectador, não o nome de exibição |
| Saldo insuficiente | Confira saldo, preço/bilhetes/aposta e débitos anteriores |
| Sorteio ou previsão não abre | Finalize ou cancele a operação aberta |
| Pedido de música com link é ignorado | Verifique o módulo de moderação, que bloqueia links de participantes comuns |
| Música não toca | BotLive gerencia a fila; abra/reproduza no serviço original |
| Trivia automática não publica | Módulo e opção ativos, perguntas válidas, canal conectado, atividade anterior, intervalo cumprido e nenhuma pergunta aberta |
| Bingo não reconhece um emote | A detecção compara termos textuais; representação da plataforma pode ser diferente |
| TTS sem som | Teste a voz local, confira áudio do app, voz instalada, limite e filtro |
| Áudio do disparo não toca | Som escolhido em **Tocar áudio ao disparar**, arquivo ainda presente em **Sons de Live**, volume acima de zero, fonte **Áudio do BotLive** conectada no OBS (a tela Áudio no OBS mostra o estado real) e aviso no Histórico; a simulação nunca toca som |
| Voz não reconhece (captura por botão) | Confira microfone autorizado, servidor Whisper local e rota /inference |
| Escuta contínua não liga | Abra o aplicativo desktop (a prévia do navegador não captura microfone); confira se o RealtimeSTT responde HTTP 200 em `/health`; no painel veja a linha "Escuta interrompida" e o botão **Salvar configuração** |
| Escuta contínua para sozinha | O servidor RealtimeSTT pode ter ficado sem memória GPU (use `--compute-type int8` ou modelo menor); confira se o processo `stt-server-production` ainda roda e reinicie se necessário |
| Transcrição errada ou vazia | Ruído de fundo alto — aumente **Sensibilidade do microfone** no painel; fala muito curta — aumente **Silêncio que encerra a frase**; idioma diferente do configurado — use `auto` ou troque o idioma; modelo `small` tem precisão limitada — troque por `medium` ou `large-v3` no servidor |
| Voicemod não conecta | Tela Voicemod: aplicativo Voicemod aberto e logado nesta máquina; chave da Control API salva (no cofre, nunca nos logs); licença que libera a Control API; botão **Conectar** |
| Resgate ou comando não troca a voz | Tela Voicemod: regra **Ativada** e trocas de voz ligadas; Voicemod conectado; a voz da regra ainda existe na lista do Voicemod; em comandos, confira permissão e intervalo em **Avançado** |
| O resgate de voz é cancelado quando chega outro | Não acontece mais: um efeito por vez cumpre o seu tempo e o próximo espera na fila (a exceção é duração 0, “até a próxima troca”, substituída por definição). Se preferir outro comportamento, mude a política da regra em **Avançado** |
| Voz não volta ao fim do efeito | Use **Encerrar efeitos e restaurar minha voz** (seção Durante a live); se a conexão caiu no meio, **Recuperar restauração** — nada é reaplicado sozinho |
| Minha voz não chega ao OBS | Na cena, a fonte de áudio da sua voz aponta para **Voicemod Microphone**; sem captura duplicada do mesmo microfone; na Etapa 2, fale durante o teste e ouça a gravação |
| Legenda não aparece no overlay | Confira se a opção **Legenda no overlay** está ligada no painel e se o overlay usa o `examples/overlay.html` atualizado com o parâmetro `view` omitido |
| Palavra de ativação não dispara | A palavra deve aparecer **exata** (sem pontuação) na transcrição; confira **Histórico** para ver o texto reconhecido; sem palavra cadastrada, toda fala dispara (pode gerar muitos gatilhos) |
| Overlay aguarda BotLive | Confira instância aberta, porta e token da sessão atual |
| Overlay de outro perfil | Preencha o UUID correto no parâmetro profile |
| Meta da LivePix parada, com aviso de acesso recusado | Salve as credenciais na tela Meta (Client ID e o Client Secret novo — deixar o campo vazio mantém o segredo antigo) e use **Conferir agora**: salvar já limpa o aviso antigo e renova o token; se o acesso ainda falhar, o aviso volta com o motivo |
| Discord falha (webhook) | Confira webhook salvo, módulo ativo, permissões do canal e erro HTTP |
| Convite !discord inválido | Use convite HTTPS de discord.gg ou discord.com |
| Bot do Discord não conecta | Token de bot (não de aplicativo), servidor escolhido, **Ativar o bot do Discord** ligado e o motivo no Histórico |
| Bot do Discord não lê as mensagens | Ative **Message Content Intent** na página do aplicativo do Discord |
| Contador de membros não muda | Canal do contador preenchido, **Server Members Intent** ativa e rótulo só com letras, números e hífen |
| Comando slash não aparece no servidor | Conecte e clique em **Registrar comandos slash**; a publicação usa o servidor escolhido |

Motivos de conexão, intents e permissões do bot aparecem no **Histórico** com a categoria `discord`. O passo a passo e as limitações desta versão estão no capítulo [Discord](09-DISCORD.md).

## Acesso e backups

**SESSION_LOCKED:** entre com o acesso local. owner é o nome do proprietário, não o nome da conta de streaming.

**Somente o proprietário:** use owner para gerenciar contas, credenciais, exclusão de perfil e configurações gerais.

**Você não tem permissão para editar este perfil:** o proprietário precisa incluir o nome local na lista de editores desse perfil.

**Backup restaurado pede senha desconhecida:** o banco guarda a ativação do login; as senhas ficam no cofre do sistema original. Preserve a cópia e busque manutenção técnica. Não há recuperação automática por e-mail.

**Backup automático não grava nada:** confira se você está no aplicativo desktop (a prévia de navegador não grava arquivos), se a pasta foi escolhida e se ela ainda existe, e se **Backup automático diário** está ligado. O resultado de cada tentativa aparece no **Histórico** com a categoria `backup`; quando falha, a nova tentativa acontece em uma hora. O automático grava no máximo um arquivo por dia e só enquanto o aplicativo está aberto.

**Há um arquivo grande demais para o backup:** um arquivo de `knowledge`, `media` ou `vaults` maior que 64 MB impede a gravação inteira. Mova o arquivo para fora da pasta de dados ou divida-o; o mesmo limite vale para o arquivo completo, de 256 MB.

**Importar recusa o arquivo:** só entram arquivos `.botlivebak` feitos pelo BotLive, e um backup de outra versão do programa é recusado para você importar com a versão que o criou. Confirme também se a pasta de destino continua acessível.

**Importação não carregou os dados esperados:** a importação substitui todas as áreas pelas do arquivo, sem mesclar. Os perfis ficam desconectados e as tarefas do Discord são encerradas; reconecte em seguida. A cópia `backup-antes-da-importacao-...botlivebak` fica na pasta de dados para voltar atrás.

## Ao solicitar ajuda técnica

Informe versão, sistema operacional, tela/ação, perfil/plataforma afetados, horário, mensagem de erro e se aconteceu no desktop ou na prévia. Descreva o resultado esperado e os passos para reproduzir.

Retire tokens, chaves, webhooks privados e informações pessoais de qualquer material compartilhado. Não envie o banco inteiro quando uma descrição ou trecho do erro for suficiente.

## Timer ou contador não funcionou

- Timer: confirme perfil conectado, timer ativo, intervalo salvo e espera do período completo. Conexão online não exige transmissão ao vivo; pause ao terminar. Não há envios retroativos. No Kick com ponte externa, timers nativos não iniciam.
- Contador: confirme Contar usos deste comando, papel autorizado e intervalos liberados. Moderação, respostas TXT e comandos de comunidade podem consumir a mensagem antes. Simular não muda o total real.
- Contador sempre em zero com `{{commandCount}}` na resposta: escrever o marcador já liga **Contar usos deste comando** ao salvar, e comandos antigos tiveram o interruptor ligado na primeira abertura da nova versão. Se ainda ficar zerado, abra o comando e confira o interruptor.
- Punição num timer não executa: a ação **Punir na Twitch** depende de uma pessoa na mensagem; num timer não há quem enviar. Use a punição em gatilhos de chat.
- Contador aumentou, mas não respondeu: a contagem ocorre antes das ações; confira falha de envio no Histórico. Ajuste o total pela lista se necessário.
- Exemplos completos: [Timers e contadores](TIMERS-E-CONTADORES.md) e [Receitas por função](EXEMPLOS-DE-USO.md).


## Investigar uma execução

Em **Histórico → Execuções**, escolha um registro para conferir o resultado de cada etapa e o erro informado pelo motor. Busque pelo nome ou identificador e use os filtros de falhas, andamento ou testes. Parada por condição é um resultado da regra, não uma falha técnica.

A consulta se atualiza a cada dois segundos e não repete ações. Se a atualização falhar, a tela avisa que os dados anteriores podem estar desatualizados e oferece nova tentativa. **Eventos gerais** preserva a busca anterior de mensagens, conexões e demais serviços.

O acompanhamento conserva até 30 execuções finalizadas por perfil no banco local, além das que estiverem em andamento. Reiniciar não apaga esses registros. O início, o tempo total e o tempo de cada etapa são informados pelo motor; etapas não iniciadas não têm duração registrada. A medição inclui esperas e fica congelada ao terminar. A origem exibe tipo de evento, modo (live, teste, ensaio ou simulação) e uma referência reduzida que permite relacionar execuções do mesmo evento dentro do perfil. A busca aceita essa referência e o tipo do evento. O contexto inclui somente esses metadados: não copia mensagens, nomes, identificadores de pessoas, payloads ou credenciais. A referência é derivada do identificador e do perfil, sem expor o identificador original; não é uma garantia de anonimização. Eventos sem identificador mostram referência indisponível. Registros anteriores sem contexto são indicados como origem não registrada. Se o aplicativo encerrar sem confirmar o resultado final, o registro aparece como **Interrompida** na próxima abertura. Isso não significa falha nem sucesso da ação externa: ela pode ter ocorrido. Os tempos são os do último registro salvo, sem incluir o período fechado. Etapas que ainda não tinham começado aparecem como Não iniciada. Não há retomada nem repetição automática. O filtro Falhas e interrupções reúne os casos para investigação.

Esse histórico de diagnóstico fica no banco local e não entra nos pacotes de backup do bot; os Eventos gerais continuam incluídos nos backups. Restaurar um backup substitui os dados anteriores e limpa o acompanhamento em memória para não misturar execuções das duas bases. Excluir um perfil também remove seus registros. Falha ao consultar ou gravar o histórico é exibida pela central, com nova tentativa; não é tratada como lista vazia.

Para uma execução em andamento, use **Cancelar execução** e confira o nome antes de confirmar. O pedido não desfaz efeitos já concluídos. A tela aguarda o estado final do motor; a ação atual pode continuar até concluir ou atingir seu limite. O cancelamento impede as próximas etapas e vale somente para o perfil ativo. Se a ação final já estiver concluindo, o resultado pode ser Concluída, não Cancelada. Falha ao enviar o pedido aparece no diálogo e permite nova tentativa. Falhas de dispositivos de áudio exigem diagnóstico no equipamento real.


## OBS: fila, recurso ocupado e restauração pendente

- **Fila cheia / dez segundos de espera:** o pedido não foi enviado. Confira a conexão do OBS antes de repetir manualmente; não há replay automático desse pedido.
- **Recurso ocupado:** aguarde o temporário terminar. Um pedido conflitante, mesmo imediato, não substitui silenciosamente a origem.
- **Restauração não confirmada:** leia no Histórico o alvo e o estado anterior. Confira o OBS e devolva esse estado manualmente. A próxima tentativa confere a correção antes de aceitar outro efeito no recurso.
- **Alterado fora do efeito:** a alteração foi preservada; a restauração antiga não é aplicada por cima dela.
- **Troca de OBS nas configurações:** um temporário em andamento continua associado ao destino original; não é enviado ao novo endereço para restaurar outro OBS.

Essas verificações usam o estado informado pelo OBS. Não substituem gravação e audição para validar áudio real.


## Dashboard sem audiência ou com dados antigos

“—” significa ausência de medição válida, não zero espectadores. Confira a plataforma (a coleta atual é Twitch), o perfil selecionado e a autorização da conta do canal. Falha HTTP, limite de consultas e timeout conservam a leitura anterior identificada como desatualizada. Não reconecte o bot repetidamente para forçar a audiência: há cache e espaçamento de tentativas. Bot conectado não comprova transmissão ativa; OBS transmitindo também não comprova que a Twitch já confirmou a live.

Uma lista vazia de pessoas no chat não equivale a zero espectadores. Falhas de presença agora são informadas em vez de retornar uma contagem zerada. Se faltar permissão, confira a conta do bot moderadora e sua autorização. A lista detalhada mostra até 1000 nomes; o total pode ser maior.

Totais da sessão são observados pelo BotLive e não incluem eventos que ocorreram com o aplicativo fechado ou sem confirmação de live. O gráfico fica interrompido em lacunas de coleta. A média/pico observados podem divergir da análise oficial da plataforma. FPS, taxa de envio e quadros do OBS são leituras locais, não um teste de qualidade de áudio ou da recepção no público.
