# Central de documentação — BotLive

Esta documentação descreve a versão implementada do BotLive. Os exemplos usam nomes fictícios. A documentação de planejamento está em ../../documentação; para saber o que efetivamente funciona nesta versão, use este manual e a matriz de aceite.

## Escolha pelo que quer fazer

- [Configurar meu assistente](04-IA-E-MEMORIA.md): identidade, personalidade, provedor, voz e microfone em uma central.

- [Receitas e controles do OBS](16-OBS-AUTOMACOES.md): texto pelo chat, imagem e filtro por recompensa, com formulário simples, listas de fontes e teste no próprio painel.

- [Exemplos práticos](EXEMPLOS-DE-USO.md): receitas de todas as áreas do bot, com entrada e resultado esperado.
- [Timers e contadores](TIMERS-E-CONTADORES.md): lembretes periódicos, contagem individual, ajuste e simulação.
- [Respostas TXT e sons](RESPOSTAS-E-SONS.md): regras de resposta em texto com som opcional, biblioteca de sons e sons de pessoas na tela Sons de Live.
- [Alertas da live](11-ALERTAS.md): painéis animados de follow, sub, bits e raid no overlay do OBS.
- [Chat no OBS](12-CHAT-OBS.md): coluna do chat na mesma fonte do overlay, com badges, emotes e moderação sincronizada.
- [Áudio no OBS](13-AUDIO.md): todos os sons do bot numa saída só — a fonte de navegador **Áudio do BotLive**, sem VB-Cable — e como ligá-la no OBS.
- [Música do Spotify](14-SPOTIFY.md): a música que está tocando num cartão próprio do overlay do OBS, ajustável no Estúdio, e nas automações — lida da sua conta com um aplicativo próprio, sem programa extra.
- [Discord](09-DISCORD.md): bot no servidor, moderação em dupla, espelho de chat, sorteios, XP e slash.
- [Variáveis](VARIAVEIS.md): montar respostas usando informações do chat.

## Por onde começar

Abra [MANUAL.html](MANUAL.html) para ler todos os capítulos em uma página, com busca, navegação e impressão. Não precisa iniciar servidor nem instalar ferramentas.

1. [Primeiro uso](GUIA-DE-USO.md) — do aplicativo aberto ao primeiro comando.
2. [Instalação](01-INSTALACAO.md) — escolher pacote, abrir e localizar os dados.
3. [Perfis e integrações](INTEGRACOES.md) — contas, canais e autorização.
4. [Comandos e automações](03-COMANDOS-E-AUTOMACOES.md) — respostas, eventos, editor visual e simulação.
5. [IA e memória](04-IA-E-MEMORIA.md) — provedores, personalidade, notas e Obsidian.
6. [Comunidade](05-COMUNIDADE.md) — pontos, sorteios, músicas, jogos, voz e moderação.
7. [Presets e aparência](06-PRESETS-E-APARENCIA.md) — reutilização e personalização.
8. [Acesso, backup e rotina](07-OPERACAO-E-BACKUP.md) — proteger e manter o espaço.
9. [OBS e API local](API-LOCAL.md) — overlays e integrações externas.
10. [Solução de problemas](08-SOLUCAO-DE-PROBLEMAS.md) — diagnóstico por sintoma.

## Para quem mantém o projeto

- [Arquitetura](ARQUITETURA.md): componentes, dados e fluxo de execução.
- [Desenvolvimento e distribuição](DISTRIBUICAO.md): dependências, testes e builds.
- [Validação realizada](VALIDACAO.md): evidências e limites dos testes.
- [Matriz de aceite](MATRIZ-DE-ACEITE.md): implementações e pendências.
- [Roadmap](ROADMAP.md): o que já está entregue e o que está planejado.

## Vocabulário

| Termo | Significado no BotLive |
|---|---|
| Perfil | Espaço independente de um canal, com contas, comandos, IA, memória e módulos |
| Conta do bot | Conta que publica as mensagens automáticas |
| Conta do canal | Conta do proprietário do canal, usada nas operações que exigem suas permissões |
| Gatilho | Evento ou texto que inicia uma automação |
| Ação | Etapa executada após um gatilho, como responder ou registrar memória |
| Fluxo | Gatilho seguido de uma sequência de ações |
| Timer | Automação periódica que espera o intervalo e executa enquanto o perfil está conectado |
| Contador do comando | Total salvo de usos aceitos daquele comando, independente dos demais |
| Cooldown / intervalo | Tempo mínimo antes de permitir outra execução |
| Vault | Pasta de notas Markdown de um perfil |
| Preset | Configuração reutilizável; não é backup de todos os dados |
| OAuth | Autorização concedida no site da plataforma, sem informar a senha ao BotLive |
| Client ID | Identificação do aplicativo registrado na plataforma; não é o nome do canal |
| Webhook | Requisição enviada de um serviço para outro quando algo acontece |
| Loopback | Endereço deste computador, como 127.0.0.1 |
| Homologação | Teste de funcionamento com contas, serviços e ambiente reais |

## Variáveis avançadas

Consulte [Variáveis do BotLive](VARIAVEIS.md) para catálogo, escopos, contadores, filtros e receitas. No manual HTML, esse conteúdo está no capítulo 16.

## Atualizações e publicação

[Atualizações e commits](ATUALIZACOES.md): procedimento obrigatório por commit, notas de versão, canal GitHub e assinatura dos pacotes.
