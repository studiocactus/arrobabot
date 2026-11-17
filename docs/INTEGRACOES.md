# Perfis, contas e conexões

## O que um perfil separa

Cada perfil tem suas próprias contas, comandos, fluxos, restrições, IA, notas e estado de comunidade. Nome e tema do painel não identificam uma autorização: Client ID, ID do canal e ID do bot têm funções diferentes.

A biblioteca de presets, a aparência e as configurações gerais são compartilhadas no aplicativo. Importar um preset permite reaproveitar configurações entre perfis.

## Criar ou editar

Abra **Perfis de bot → Novo perfil** ou **Configurar** em um cartão existente. Preencha os campos e use **Salvar perfil**. Em telas com **Perfil ativo**, confira o destino antes de alterar dados.

| Campo | O que preencher |
|---|---|
| Nome do perfil | Nome interno, como Canal principal |
| Plataforma | Twitch, YouTube ou Kick |
| Nome do canal | Nome usado na interface e na variável {{channel}} |
| Client ID do aplicativo | Identificador obtido ao registrar um aplicativo na plataforma |
| Client secret | Segredo OAuth, quando exigido; use Salvar segredo no cofre |
| ID do canal | Twitch/Kick: identificador numérico do canal/proprietário |
| ID do vídeo ao vivo | No YouTube, o ID do vídeo da transmissão, não a URL completa |
| ID da conta do bot | Identificador usado para reconhecer o bot; no YouTube é o ID do canal da conta que publica |

O BotLive não registra automaticamente um aplicativo de desenvolvedor para você. Não coloque Client secret no campo Client ID, nem senhas nas descrições do perfil.

## Twitch — passo a passo

1. Registre um aplicativo próprio no portal da Twitch e obtenha o Client ID. O BotLive usa o fluxo de autorização por dispositivo para cliente público.
2. Salve o perfil com esse identificador.
3. Clique em **Autorizar conta do bot**.
4. Clique em **Abrir autorização**. No site da Twitch, confira a conta conectada e informe o código apresentado, se solicitado.
5. Conceda a autorização no site e volte ao BotLive.
6. Clique em **Já autorizei**. Aguarde a confirmação. Se a autorização ainda estiver pendente, aguarde alguns segundos antes de tentar novamente.
7. Repita com **Autorizar conta do canal**, entrando na conta do proprietário do canal.
8. Confira os IDs preenchidos após a vinculação e salve o perfil.
9. Faça o teste de envio e depois clique em **Conectar**.

A autorização de uma conta não autoriza a outra. É possível usar uma conta dedicada para o bot. Se o navegador estiver na conta errada, troque a conta no site antes de conceder o acesso.

O código tem conectores para chat, follow, inscrição, bits, raid e resgates. As permissões concedidas e as condições da plataforma determinam quais assinaturas de eventos são aceitas. Avisos, timeout e banimento usam a autorização da conta do canal.

As autorizações também concedem as permissões usadas por **Anúncio**, **Mensagem fixada** e **Destaque de canal** em comandos, timers e automações. Perfis autorizados antes destas permissões precisam ser autorizados novamente; enquanto isso, o **Histórico** informa a recusa e o que fazer. O bot precisa ser moderador do canal para essas três formas de envio.

Referências oficiais: [registro e aplicativos](https://dev.twitch.tv/docs/authentication/register-app/), [fluxos OAuth](https://dev.twitch.tv/docs/authentication/getting-tokens-oauth/) e [EventSub WebSocket](https://dev.twitch.tv/docs/eventsub/handling-websocket-events/).

## Duas lives ao mesmo tempo

Cada perfil é uma live independente: conexão, comandos, memórias, rótulos e Discord próprios. Para rodar em dois canais juntos:

1. Crie o segundo perfil com o nome do outro canal. No campo **Client ID**, copie o do primeiro perfil pelo seletor **Copiar Client ID de outro perfil**: o aplicativo é o mesmo, só as contas mudam. Os botões de autorização liberam após preencher nome e Client ID.
2. Em **Autorizar conta do bot**, entre com a conta do bot (pode ser a mesma nos dois, mas ela precisa ser moderadora nos dois canais).
3. Em **Autorizar conta do canal**, entre com a conta dona do outro canal, no navegador, antes de clicar em **Já autorizei**.
4. Clique em **Conectar** nos dois cartões. Cada um mantém sua sessão EventSub, seus intervalos e seus arquivos.
5. Se usar **Rótulos OBS**, escolha uma pasta diferente por perfil: os nomes dos `.txt` são iguais e a mesma pasta misturaria as lives. O BotLive recusa a pasta repetida.
6. Comandos de voz e escuta valem para o perfil selecionado no momento; o resto roda sozinho em cada live.

## Canal de terceiros pelo nome

Para usar o bot em um canal que não é seu, crie um perfil Twitch, informe o **Client ID** e o **nome do canal**, marque **Canal de terceiros (somente proprietário)** e autorize **apenas a conta do bot**. Ao clicar em **Conectar**, o BotLive resolve o nome para o ID numérico usando a conta do bot; não é necessário autorizar a conta do canal.

O perfil fica visível e utilizável **somente pelo proprietário** do acesso local. Moderadores/editores não conseguem abrir, editar nem conectar esse perfil, mesmo que o nome deles esteja na lista de editores.

Funcionam no canal de terceiros: chat (envio e recebimento), comandos, respostas, timers, automações que não dependem da conta do canal, IA, memórias, pontos, economia local, Discord e as camadas de overlay que não consultam a conta do canal.

Dependem da conta do canal e ficam indisponíveis nesse modo: alertas de follow/sub/raid/resgate, rótulos OBS, leitura de inscrições/resgates, anúncios, mensagem fixada, destaque de canal e dados de audiência da plataforma. O bot precisa ter permissão para ler e enviar no chat; se o canal estiver em modo só seguidores/assinantes ou o bot não for moderador, a Twitch recusa e o Histórico mostra o motivo. Torne a conta do bot moderadora do canal quando o streamer permitir.

## YouTube — preparação e autorização

1. Prepare um projeto com YouTube Data API habilitada e uma configuração OAuth compatível com aplicativo local.
2. Configure os usuários de teste ou a disponibilização do aplicativo conforme as regras da sua conta.
3. No BotLive, selecione YouTube e informe Client ID.
4. Quando seu cliente exigir segredo, preencha Client secret e clique em **Salvar segredo no cofre**.
5. O retorno usado pelo BotLive é exatamente http://127.0.0.1:43827/callback. A configuração OAuth precisa aceitar esse retorno.
6. Clique em **Autorizar conta do bot** e conclua a autorização no navegador. Não execute duas autorizações ao mesmo tempo.
7. Preencha **ID do vídeo ao vivo** e **ID da conta do bot** manualmente.
8. Salve, teste o envio e conecte.

Exemplo: em uma URL de vídeo com watch?v=ABC123, o campo do vídeo recebe apenas ABC123. Use um vídeo da transmissão atual com chat disponível. Ao iniciar uma transmissão com outro ID, atualize o perfil e reconecte.

A leitura é por consultas periódicas e respeita o intervalo retornado pelo serviço. Não há promessa de sincronização instantânea. O primeiro lote existente é ignorado para não executar novamente comandos antigos.

Referências oficiais: [OAuth para aplicativos nativos](https://developers.google.com/identity/protocols/oauth2/native-app) e [mensagens do chat ao vivo](https://developers.google.com/youtube/v3/live/docs/liveChatMessages/list). A compatibilidade do cadastro OAuth e as quotas precisam ser testadas com seu projeto real.

## Kick — disponibilidade nesta versão

A autorização pelo navegador e o envio usam a API oficial. Informe Client ID, segredo quando exigido, retorno http://127.0.0.1:43827/callback e os IDs numéricos correspondentes. Depois de autorizar, o teste de envio pode ser usado para verificar a publicação.

Receber eventos exige uma ponte de webhook com endereço público. O BotLive não hospeda essa ponte e o botão Conectar informa essa dependência; ele não mantém uma conexão de entrada pronta com a Kick. Não interprete o envio de uma mensagem como prova de recebimento.

Uma implementação de ponte deve validar as assinaturas oficiais antes de encaminhar eventos à [API local](API-LOCAL.md). Eventos dessa API entram com papel público, sem conceder permissões de moderador. A configuração não é uma etapa de um clique para iniciantes.

Referências oficiais: [documentação Kick](https://docs.kick.com/) e [segurança de webhooks](https://github.com/KickEngineering/KickDevDocs/blob/main/events/webhook-security.md).

## Discord — bot no servidor

O Discord não usa OAuth de perfil: ele é conectado com o token de um bot criado no portal do desenvolvedor. Salve o token em **Discord → Token do bot**, informe o servidor e ative **Ativar o bot do Discord**. O token fica no cofre do sistema e não é exportado com as configurações.

Ative **Server Members Intent** e **Message Content Intent** na página do aplicativo antes de conectar; sem elas o bot não conta entradas nem lê o texto. Depois de conectar, use **Descobrir servidor e canais** para preencher as listas de canais e cargos.

A tela **Discord** cobre entrada e saída, contador de membros, espelho de chat, notificações, auto-moderação, auditoria, sorteios, XP, aniversários, vínculo de identidade e comandos slash. O passo a passo completo está no capítulo [Discord](09-DISCORD.md).

## LivePix — meta de doações no overlay

A partir da versão 0.1.97, o BotLive lê as doações da [LivePix](https://livepix.gg) e mostra uma meta no OBS. Em **Integrações → LivePix**, informe o **Client ID** e o **Client Secret** da aplicação criada no painel da LivePix e use **Salvar no cofre**: as credenciais ficam no cofre do sistema, nunca em código, logs ou presets.

**Metas.** Cada meta tem título e valor-alvo em reais (aceita vírgula ou ponto: 500,00 ou 500). A meta ativa é a que aparece no OBS e é consultada a cada 15 segundos. O que entra na conta é o que recebeu **desde o marco atual da contagem** (a data aparece no cartão **Metas**); doações anteriores não somam, e **Reiniciar contador** move o marco. Não há data de término: a meta segue até o valor-alvo ser batido. Metas acrescentadas depois, pelo botão **Nova meta**, entram sem trocar a meta ativa e sem zerar a contagem. O botão **Editar** muda título e valor-alvo de uma meta existente. **Reiniciar contador** zera o valor acumulado da meta ativa, com confirmação. Excluir uma meta pede confirmação e o progresso dela não é recuperável. **Desligar e religar a integração não apaga o progresso**: o contador só muda com dinheiro entrando ou com o botão Reiniciar contador. Quando a integração encontra um problema, ele aparece como aviso no topo da tela (cartão "Problema na integração"), com o motivo, e some quando o próximo retorno der certo.

**No OBS.** A seção **No OBS** mostra o endereço da camada da meta no formato `http://127.0.0.1:9876/overlay#token=…&profile=…&mode=goal`, gerado pelo próprio aplicativo: copie, adicione uma **Fonte Navegador** com Largura 1920 e Altura 1080 e posicione onde quiser. O parâmetro `mode=goal` deixa só a meta naquela fonte, sem mexer nos alertas nem no chat (veja [Camadas do overlay](API-LOCAL.md)). O endereço não depende de arquivo local, a chave é por perfil e continua a mesma depois de reabrir o BotLive; o trecho depois do `#` não é enviado a servidores externos. Para quem prefere arquivo local, `examples/goal-overlay.html` no repositório aceita o mesmo overlay com o fragmento `#token=…&profile=…&port=9876`.

**Estúdio do overlay.** A tela de Meta virou um estúdio visual: seis modelos prontos (Clean, Aurora, Neon, Sunset, Retro e Royal) e quatro formatos (barra, linha, painel e anel) com controle de cores de gradiente, trilho, texto e painel, cantos arredondados ou retos, espessura da borda, opacidade do fundo, família/peso/tamanho da fonte, brilho, sombra, gradiente animado, pulso ao receber e celebração ao completar 100%. No grupo **Efeitos** também ficam os **sons da Meta**: **Som de doação** toca a cada pagamento que sobe a barra e **Som de celebração** toca no lugar do anterior quando a meta chega a 100% — escolha qualquer arquivo da biblioteca [Sons de Live](RESPOSTAS-E-SONS.md) ou deixe **Sem som**. O mesmo grupo tem o interruptor **Explosão de emotes ao completar**: ligado, quando a barra chega a 100% os seus emotes da Twitch explodem na camada de meta, como um confete (os quatro eventos da explosão ficam escolhidos um a um — aí e na tela [Alertas](11-ALERTAS.md)). Os sons saem pela **saída única do BotLive** (tela [Áudio no OBS](13-AUDIO.md), a fonte de áudio dedicada no OBS), nunca pela camada visual do overlay, e os botões **Simular doação** e **Celebração** já ouvem a escolha na hora na mesma saída. Os dois seguem o caminho real da live: o pulso da meta e o som chegam ao OBS como numa doação de verdade, a prévia acende o selo **Ensaio** e o total acumulado não muda — com a integração desligada ou sem meta configurada, eles avisam que, em live, nada dispararia. A prévia mostra o quadro de 1920×1080 do OBS em miniatura com fundo transparente, escuro ou claro. As alterações são salvas sozinhas e chegam ao OBS na hora, sem recarregar a fonte. Trocar de modelo preserva os sons escolhidos.

Fontes do Google Fonts (como Orbitron, Bebas Neue e Press Start 2P) exigem internet no computador que roda o OBS; sem internet a barra cai para a fonte do sistema. Fontes do sistema (Segoe UI, Arial) funcionam offline. O overlay desenha enquanto o BotLive está aberto nesta máquina, e uma doação leva até 15 segundos para aparecer pelo intervalo de consulta.

O módulo soma apenas pagamentos da LivePix em BRL; bits e subs da Twitch não entram nesta meta.

## Voicemod — a sua voz na live

O Voicemod é o caminho principal de troca de voz desde a 0.12.0, na tela **Voicemod**: o BotLive recebe a recompensa ou o comando e pede ao Voicemod para trocar sua voz; o OBS recebe sua voz pelo microfone virtual do Voicemod. A conexão usa a [Control API](https://control-api.voicemod.net/) local por WebSocket, com a chave guardada no cofre — sem nuvem e sem sair desta máquina. Os sons do bot **não passam pelo Voicemod** (eles têm a fonte “Áudio do BotLive”). A integração existiu na 0.1.93, saiu em 0.1.95 e voltou na 0.9.0; os detalhes de uso estão em [Áudio no OBS](13-AUDIO.md).

Quem ainda usa os efeitos internos antigos (fina, grossa, robô, engraçada, eco) continua com tudo como estava: o BotLive captura o microfone, aplica o efeito e envia a voz para o [VB-Cable](https://vb-audio.com/Cable/), que o OBS usa como microfone. Quem já está no caminho do Voicemod não tem mais etapa de migração: as regras de voz e a etapa **Mudar minha voz** usam vozes do Voicemod diretamente (mapeamentos salvos em versões anteriores continuam valendo).

## Estados e reconexão

| Estado | Interpretação |
|---|---|
| Desconectado | Sem recepção ativa |
| Conectando | Inicialização da conexão |
| Conectado | Adaptador conectado; ainda confira o recebimento de uma mensagem |
| Reconectando | A conexão caiu ou falhou; o aplicativo tentará novamente |

Se o estado não estabilizar, consulte Histórico antes de repetir a autorização. Alterar o Client ID ou a plataforma desconecta o perfil e remove suas autorizações anteriores. Alterar o **nome do canal** ou o **ID do canal** também desconecta a sessão atual, para o bot não continuar no canal antigo: salve e clique em **Conectar** novamente. Mudar só o **nome do perfil** não derruba a conexão.

## Restrições e exclusão

Em **Restrições de conteúdo**, coloque uma expressão por linha. A busca de palavras é por ocorrência no texto, sem diferenciar maiúsculas e minúsculas; uma expressão curta pode bloquear palavras maiores que a contenham. Os assuntos proibidos são usados pela IA.

Apagar um perfil remove comandos, notas, economia e credenciais desse perfil. Não há lixeira. Faça backup antes. Os demais perfis têm dados separados.

Nenhuma plataforma foi homologada com contas reais do usuário nesta entrega: os procedimentos descrevem o fluxo implementado; mensagens de recusa de autorização, quota, escopo e versão devem ser verificadas no Histórico.

## Permissão para sons na entrada silenciosa

A partir de 0.1.5, a autorização da conta do bot Twitch também solicita chat:read para o monitor opcional de entradas por IRC. Contas já autorizadas precisam de nova autorização para esse monitor; o chat por EventSub continua independente. Configure e salve os gatilhos no capítulo [Respostas TXT e sons](RESPOSTAS-E-SONS.md).
