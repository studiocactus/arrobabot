# Ferramentas de comunidade

O botão **Respostas** em **Comunidade** abre a tela **Respostas**, que cadastra regras de resposta em texto (TXT) com um som opcional por regra. Os sons por espectador — apelido e áudio personalizado por pessoa, ativar/desativar cada uma, mensagem, entrada silenciosa na Twitch ou ambos, uma vez por sessão ou com intervalo — ficam na tela **Sons de Live**. Consulte o [guia completo](RESPOSTAS-E-SONS.md), incluindo a seleção de saída no OBS. Para receitas de cada módulo, abra [Exemplos práticos](EXEMPLOS-DE-USO.md).

Abra **Comunidade**, confira o perfil e ligue a chave do módulo desejado. Clique no nome do cartão para ver seu painel. Abrir um cartão não ativa o módulo. Desativar conserva os dados; não equivale a cancelar uma operação em andamento.

Os comandos dos participantes funcionam no chat real. A simulação de fluxos não executa jogos, apostas ou concessão de pontos.

## Batimentos da live

O cartão Batimentos da live conecta um sensor Bluetooth pela ponte local em Chrome ou Edge e oferece uma fonte própria para OBS. A publicação dos BPM começa desligada e as leituras antigas desaparecem. Desativar este módulo também revoga os links do sensor. Consulte [o guia do relógio e das automações de batimentos](15-BATIMENTOS.md), incluindo os requisitos do Amazfit Bip 6 e as limitações de validação física.

## Shoutout e ganks

Em **Comunidade → Shoutout e ganks**, ative o módulo para criar uma automação de raid. Escolha se o BotLive faz o destaque nativo do canal de origem e se a mensagem sai como anúncio da Twitch ou fala normal. O texto pode ser fixo, com `{{raider.name}}` e `{{raid.viewers}}`, ou gerado pela IA no momento da raid; nesse caso, configure uma resposta de reserva para quando a IA falhar.

O painel salva um fluxo em **Avançado → Automações**, onde é possível testá-lo e fazer ajustes adicionais. Se você acrescentar passos ou condições no editor avançado, continue editando por lá: o formulário simples bloqueia a gravação para preservar esses ajustes. Desativar o módulo pausa o fluxo criado pelo painel. Se já houver outra automação de raid ativa, confira ambas para evitar duas respostas ao mesmo evento. O destaque nativo requer a permissão `moderator:manage:shoutouts` e que a conta do bot seja moderadora do canal.

O teste no painel simula o fluxo e não publica uma raid real. Confira o resultado em uma transmissão de teste antes de usar ao vivo.

## Pontos e loja

Ao ativar **Pontos & loja**, uma loja vazia recebe três exemplos: Escolher o próximo desafio, Mensagem em destaque e Jogar com o streamer.

Em **Avançado**, configure:

| Campo | Padrão | Intervalo aceito |
|---|---|---|
| Nome da moeda | pontos | Até 30 caracteres na interface |
| Pontos por participação | 5 | 0 a 10000 |
| Intervalo por pessoa | 1 minuto | 0 a 1440 minutos |
| Multiplicador para assinantes | 2 | 1 a 10 |

A concessão acontece quando chega uma mensagem elegível e o intervalo daquela pessoa terminou. Não há contagem de tempo de espectadores silenciosos. O multiplicador usa a hierarquia de papéis: moderadores e streamer também passam pela condição de assinante.

Use **Ajustar saldo** para conceder ou remover pontos. O campo pede **ID do espectador**, não apelido. Saldo negativo é rejeitado. Não há conversão desses pontos em dinheiro no aplicativo.

### Loja

Clique em **Novo item**, informe nome, custo e estoque. !loja mostra as posições e !resgatar 1 compra o primeiro item. Um resgate desconta saldo, reduz estoque e aparece em Resgates recentes.

O resgate registra um pedido; ele não executa automaticamente o benefício descrito no nome. Cabe à equipe cumprir “Jogar com o streamer”, por exemplo. Não há editor completo de itens, reposição ou reembolso de resgate na interface desta versão.

## Sorteios

1. Ative Sorteios.
2. Clique em **Abrir sorteio**.
3. Use uma palavra sem espaços, em minúsculas, como !sorteio.
4. Defina custo 0 para participação gratuita ou um custo por bilhete.
5. Confirme e anuncie a regra aos participantes.
6. Aguarde entradas e clique em **Sortear vencedor**.
7. Confira o vencedor no painel.

No sorteio gratuito, cada pessoa tem uma entrada. No pago, !ticket 2 compra dois bilhetes. O peso de participantes reconhecidos como assinantes ou acima é dobrado; isso altera a chance, não o preço.

**Cancelar e reembolsar** devolve o custo dos bilhetes de um sorteio aberto. Depois de sortear, não existe cancelamento com devolução pelo mesmo botão. Não há etapa separada de fechar entradas e sortear mais tarde, nem modalidade “primeiro a digitar”.

## Previsões

1. Ative Previsões e abra **Nova previsão**.
2. Informe a pergunta e de duas a seis opções separadas por vírgula.
3. Oriente o chat: !bet 1 25 aposta 25 pontos na primeira opção.
4. Cada pessoa pode registrar uma aposta; não há edição pelo chat.
5. Quando souber o resultado, clique em **Encerrar: número. opção**.
6. Confirme o resultado na janela.

O total apostado é dividido proporcionalmente entre os vencedores, em valores inteiros. Sem vencedores, as apostas são devolvidas. **Cancelar e devolver pontos** cancela uma previsão aberta.

Exemplo: Ana apostou 25 na opção vencedora e foi a única vencedora; outras pessoas apostaram 75 nas demais. Ela recebe os 100 pontos do total. O resultado é final nessa interface, sem desfazer automático.

Desligar o módulo não reembolsa apostas nem bilhetes. Cancele pelo painel antes de desativar quando quiser devolver os pontos.

## Fila para jogar

Ative Fila para jogar. !entrar adiciona a pessoa, ou informa sua posição se ela já estiver na fila. !sair remove a própria entrada. !fila lista os participantes.

No painel, **Chamar próximo** remove a primeira pessoa da fila. Combine com sua comunidade como anunciar a chamada; o botão não inicia uma partida ou integração com jogo.

## Pedidos de música

Ative Pedidos de música. São aceitos links HTTPS dos domínios youtube.com, www.youtube.com, youtu.be e open.spotify.com.

| Comando | Resultado |
|---|---|
| !musica link | Adiciona o pedido |
| !musicas | Mostra até três próximas URLs |
| !minhamusica | Informa a posição do primeiro pedido da pessoa |
| !removermusica | Remove todos os pedidos daquela pessoa |

Em Avançado, o padrão é dois pedidos por pessoa e cinquenta na fila. É possível configurar de 1 a 20 por pessoa e de 1 a 500 no total.

**Abrir** abre o link no serviço original. **Finalizar primeira música** remove a primeira e avança a fila. O BotLive não reproduz áudio, consulta duração nem controla o player. A posição não é uma previsão de minutos de espera.

O [overlay](API-LOCAL.md) mostra a primeira URL como seleção atual e as próximas. Ele não detecta automaticamente quando uma música começou ou terminou.

A moderação desta versão bloqueia links de participantes comuns. Com ela ativada, pedidos por link podem ser interrompidos antes de chegar ao módulo de música; não há lista de domínios permitidos configurável. Considere esse conflito ao escolher os módulos da live.

## Jogos de chat

Ative Jogos de chat e, para os participantes acumularem saldo, Pontos & loja.

### Roleta

!roleta 10 aposta dez pontos. O resultado é aleatório, com chances iguais. Em caso de vitória, o retorno é o dobro da aposta debitada; em caso de derrota, a aposta é perdida. O intervalo por pessoa é trinta segundos.

### Duelo

!duelo ana 20 desafia Ana. O alvo precisa já ter participado do chat. Apenas a pessoa desafiada pode usar !aceitar, em até sessenta segundos.

O saldo de ambos é verificado no aceite. O vencedor aleatório recebe as duas apostas. Há apenas um desafio aberto por perfil; desafio expirado é descartado quando o chat volta a ser processado. Não há votação do vencedor.

### Bingo

Clique em **Abrir bingo de emotes**. !bingo gera uma cartela com três emotes do conjunto inicial. Os termos são marcados quando aparecem como palavras no chat. A primeira cartela completa detectada recebe cinquenta pontos.

A correspondência é textual; representações especiais de emotes de cada plataforma podem não coincidir com o nome da cartela. O painel usa o conjunto predefinido e não oferece editor de emotes.

### Trivia manual

Clique em **Criar pergunta de trivia**, informe pergunta, resposta e recompensa. A pergunta fica aberta no painel. Anuncie-a na transmissão ou no chat; a criação manual não publica a pergunta automaticamente.

A primeira mensagem igual à resposta, ignorando maiúsculas/minúsculas e espaços nas pontas, ganha a recompensa. A comparação não aceita automaticamente sinônimos ou respostas aproximadas. Criar outra pergunta substitui a atual.

### Trivia automática

1. Em Jogos de chat, abra **Avançado**.
2. Escolha **Publicar durante baixa atividade**.
3. Configure silêncio mínimo e intervalo entre perguntas.
4. Cadastre uma pergunta por linha, separada da resposta pelo caractere de barra vertical.
5. Salve a configuração.

Exemplo: Quanto é 2 + 2? | 4

Padrões: cinco minutos sem novas mensagens e quinze minutos entre perguntas. O verificador roda a cada trinta segundos, exige canal conectado e pelo menos uma atividade anterior registrada. Ele não inicia outra pergunta enquanto houver uma aberta.

A pergunta automática é publicada no chat, vale cinquenta pontos e tem prazo de cinco minutos, verificado pelo agendador enquanto o recurso permanece ativo e conectado.

## Match do chat

Ative **Match do chat** para a comunidade brincar de casal sem aprender comando: quem escreve uma palavra do tipo — `amor`, `paixão`, `crush`, `casal`, `beijo` ou `namorar` — leva um par sorteado entre quem falou no chat nos últimos dez minutos, com uma porcentagem de compatibilidade e a mensagem da faixa correspondente.

A detecção é por **palavra inteira**: `amor` dispara em "você é meu amor!", mas `amortecedor` não. Mensagens que começam com `!` são comandos e não disparam. Se a pessoa marcar alguém com `@` na mesma mensagem e a pessoa marcada tiver falado no chat nos últimos dez minutos, ela vira o par; sem menção (ou com a pessoa ausente), o par é sorteado. Sem uma segunda pessoa no chat, não há match a anunciar.

Em **Avançado**, configure:

| Campo | Padrão | Intervalo aceito |
|---|---|---|
| Palavras-gatilho | amor, paixão, crush, casal, beijo, namorar | Até 300 caracteres, termos separados por vírgula |
| Comando do par | !match | Até 30 caracteres, começa com ! e não tem espaço |
| Intervalo entre matches | 2 minutos | 0 a 1440 minutos |
| Intervalo por pessoa | 5 minutos | 0 a 1440 minutos |
| A live como par | Fora do sorteio | Fora do sorteio ou pode ser sorteada |
| Mensagens por faixa | Cinco textos prontos | Uma linha por faixa, até 500 caracteres cada |

A **porcentagem vem de um hash dos dois nomes**, não de um sorteio: o mesmo casal dá sempre o mesmo resultado, em qualquer dia e para qualquer pessoa que perguntar. Por isso o chat pode discutir "o bot é injusto, a gente deu 12% de novo" — e é por isso que a frase segue a faixa certa sempre. `!match nome1 nome2` usa a mesma conta para comparar dois nomes quaisquer, mesmo quem não está no chat; a ordem dos nomes não muda o resultado.

As **mensagens por faixa** aceitam `{{user1}}` (quem falou), `{{user2}}` (o par) e `{{pct}}` (a porcentagem). Uma linha vazia usa o texto padrão daquela faixa. O intervalo entre matches vale para a palavra e para o comando; dentro do intervalo, o chat não recebe resposta.

Limitações desta versão:

- Comando com erro (faltando nomes, ou os dois nomes iguais) é registrado no Histórico do app, sem resposta no chat — o mesmo comportamento dos demais comandos do módulo.
- Bots de terceiros (alertas de doação e afins) não são identificados como bots: se a mensagem de um deles contiver a palavra inteira e houver gente no chat, o match pode disparar. Combine com a Moderação se isso incomodar.
- A janela de "quem está no chat" é de dez minutos e começa a contar da primeira mensagem do próprio BotLive aberto; quem só assiste sem falar não entra no sorteio.
- O mesmo casal pode ser sorteado repetidas vezes; não há memória de casais já anunciados.

## Texto para voz

1. Abra **Texto para voz** para ir a **Assistente → Voz que responde**.
2. Escolha uma voz disponível no sistema.
3. Ajuste velocidade e limite de caracteres.
4. Clique em **Testar voz local** e confira o áudio.
5. Clique em **Salvar configuração**.
6. Em uma automação, use a ação **Ler em voz alta**.

O fluxo pode ser disparado por chat ou por um evento de resgate suportado pela plataforma. A leitura usa a interface aberta e a saída de áudio do sistema. Limite: 1 a 500 caracteres; padrão: 300. A velocidade oferecida vai de 0,5 a 2.

A lista depende das vozes instaladas. Não há download automático de voz nem provedor TTS remoto configurável nesta versão. O teste de voz só toca no computador; configure a captura de áudio do OBS separadamente, se quiser transmiti-lo.

## Controle por voz

O módulo tem dois caminhos: a escuta contínua e a captura por botão. Os dois usam um servidor de reconhecimento instalado à parte, e o áudio nunca sai do seu computador.

### Escuta contínua

1. Instale e rode o RealtimeSTT na mesma máquina, na porta 8010 (o passo a passo está em [Instalação](01-INSTALACAO.md)).
2. Clique em **Abrir Controle por voz** e habilite **Ativar comandos pelo microfone** em **Assistente → Comandos e microfone**.
3. Confirme o campo **Servidor de transcrição (RealtimeSTT)**: o padrão é `http://127.0.0.1:8010/transcribe-pcm16`.
4. Escolha o **Idioma falado**. Para disparar automações só quando você chamar o bot, configure o nome e os apelidos em **Assistente → Identidade** e salve com **Salvar identidade e voz**, por exemplo nome `arroba` e apelido `botlive`.
5. Ligue o interruptor **Escuta contínua** e autorize o microfone quando o navegador pedir.

Com a escuta ligada, o BotLive mantém o microfone aberto enquanto a janela está aberta: separa fala de silêncio no próprio computador, manda lotes de 100 milissegundos em PCM16 de 16 kHz para o servidor local e publica cada frase reconhecida. A fala entra no **Histórico**, alimenta a IA e as variáveis `{{lastSpeech}}` e `{{liveSpeech}}`, aparece como legenda no overlay e dispara as automações de **Comando de voz** cujo trecho casar com o texto.

Sem nome ou apelidos de ativação, toda fala reconhecida pode disparar os fluxos; com nomes de ativação preenchidos, só as falas que contêm alguma palavra chegam aos fluxos. Mesmo quando nenhuma automação dispara, a fala continua indo para o Histórico, para a IA e para a legenda. As mesmas palavras liberam no chat os comandos por extenso de categoria e título para streamer e moderadores.

**Ajuste fino do microfone**, dentro do painel:

- **Silêncio que encerra a frase**: de 200 a 3000 ms, padrão 600. Aumente se o bot corta sua frase no meio.
- **Sensibilidade do microfone**: de 0,002 a 0,5, padrão 0,02. Aumente se o bot não escuta; diminua se ele considera ruído de fundo como fala.

**Legenda no overlay**: mantenha a opção ligada e use o exemplo `examples/overlay.html`; a fala finalizada aparece em uma linha própria, abaixo do texto, e some depois de alguns segundos.

A captura depende da janela do aplicativo aberta: fechar o BotLive encerra a escuta, e ao abrir de novo o interruptor ligado no perfil volta a ouvir sozinho. O endereço precisa ser local — o painel aceita apenas `127.0.0.1`, `localhost` ou `[::1]` em HTTP.

### Gravar comando (captura por botão)

Habilite comandos pelo microfone em **Assistente → Comandos e microfone** e informe um endpoint local compatível com whisper-server, inicialmente http://127.0.0.1:8080/inference.

Clique em **Gravar comando**, autorize o microfone quando solicitado e fale. A captura dura até oito segundos; **Parar e reconhecer** encerra antes. O servidor local recebe o áudio e devolve texto, que dispara os fluxos de Comando de voz.

Exemplo: configure um gatilho de voz com Texto que dispara igual a boas-vindas e uma ação de chat. A detecção usa um trecho do texto reconhecido; não exige transcrição idêntica da frase toda.

O servidor de reconhecimento é externo ao instalador e o destino do reconhecimento deve ser local. A captura por botão continua independente da escuta contínua: usar uma não desliga a outra.

## Discord

Ative Discord, informe o webhook do canal e clique em **Guardar webhook**. Crie uma automação com **Enviar ao Discord**. O webhook é guardado no cofre e menções em massa são desativadas no envio.

Em Avançado, informe um convite HTTPS oficial de discord.gg ou discord.com para o comando !discord. Convite e webhook são diferentes: o convite permite entrar no servidor; o webhook publica mensagens.

Essa tela usa um webhook e continua independente. Para administrar um servidor inteiro com um bot próprio — entrada e saída, auto-moderação, espelho de chat, sorteios, XP e comandos slash — abra **Discord** em **SEU ESPAÇO** e leia o capítulo [Discord](09-DISCORD.md).

## Moderação

Ative Moderação, escolha a ação e salve:

| Ação | Comportamento |
|---|---|
| Só ignorar e registrar | Interrompe o processamento da mensagem e registra a ocorrência |
| Enviar aviso nativo | Envia aviso Twitch |
| Aplicar timeout | Timeout Twitch, com duração configurada |
| Banir | Banimento Twitch |

São detectadas expressões proibidas, links com http://, https:// ou www. e repetição idêntica em quinze segundos. Streamer e moderadores ficam isentos da detecção automática. Avisos e sanções nativas estão implementados apenas para Twitch e exigem a autorização apropriada do canal.

“Só ignorar” significa que o bot ignora a mensagem; não significa apagar a mensagem na plataforma. A blocklist de saída continua sendo aplicada às respostas do bot, independentemente da sanção escolhida.

## Referência rápida de comandos

| Comando | Módulo |
|---|---|
| !pontos, !ranking | Pontos |
| !transferir nome valor | Pontos; o destinatário precisa ter participado |
| !loja, !resgatar número | Pontos e loja |
| Palavra do sorteio, !ticket quantidade | Sorteios |
| !bet opção valor | Previsões |
| !entrar, !sair, !fila | Fila para jogar |
| !musica link, !musicas, !minhamusica, !removermusica | Música |
| !roleta valor, !duelo nome valor, !aceitar, !bingo | Jogos |
| !match nome1 nome2 (ou o comando configurado) | Match do chat |
| !discord | Discord |

Esses comandos dependem da ativação dos módulos. Valores de aposta, transferência e quantidades interpretadas pelos comandos devem ser inteiros positivos, até 1.000.000, sujeitos a saldo, estoque e demais limites.

Em **Assistente → Voz que responde**, **Texto para voz nas automações** preserva o interruptor do módulo TTS: habilite-o para executar etapas de leitura em comandos e fluxos. **Responder por voz aos pedidos** controla as confirmações administrativas separadamente. Um controle não substitui o outro. Salve em **Salvar identidade e voz**.
