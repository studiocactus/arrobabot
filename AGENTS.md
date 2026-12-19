# Manutenção do BotLive

- Todo commit precisa de uma versão superior à anterior e de notas detalhadas em `updates/<versão>.md`.
- Use `npm run update:prepare -- X.Y.Z caminho/das-notas.md`; não altere versões isoladamente.
- As notas devem explicar o que mudou, como usar, validação realmente executada e limitações. Atualize também o capítulo de uso afetado.
- Execute `npm run repo:setup` após clonar. O hook verifica o conteúdo staged; a CI verifica cada commit recebido.
- Nunca versione `.private`, `.tools`, dados de usuários, credenciais, instaladores ou artefatos de teste. Binários são publicados em Releases.

## Padrão de versões

- Publicada uma versão minor (ex.: **v0.20.0**), as atualizações seguintes somam **um patch cada** — **v0.20.1**, **v0.20.2** e assim por diante — até o próximo salto minor (**v0.21.0**), quando o ciclo recomeça (v0.21.1, v0.21.2…).
- Sem saltos e sem repetir versão já publicada. No `npm run update:prepare` e nos arquivos, a versão vai **sem** o "v" (`0.20.1`); nas releases, tags e conversa, **com** o "v" (`v0.20.1`).

## Regras de tela (qualidade visual)

- Siga a referência em `docs/IDENTIDADE-VISUAL.md`: Space Grotesk como fonte padrão e as fontes secundárias na ordem registrada. Use os códigos exatos da paleta oficial extraída de `cores.png`; valide contraste e legibilidade ao aplicá-los nas telas.
- Nunca esprema texto em coluna estreita: `.form-grid` usa colunas que só aparecem quando há largura para cada uma (mínimo de 240px) e dentro do inspetor de fluxos é sempre uma coluna.
- Rodapé de formulário (`.form-footer`) com texto de apoio em largura própria; o texto nunca divide a linha com botões nem causa rolagem horizontal.
- Ao mexer em tela, valide no navegador (`npm run dev`) com janela estreita (~1100px) e larga; screenshot é parte da entrega quando o assunto é layout.
- Toda tela com prévia + ajustes (Estúdio) segue o padrão `.lp-studio`: coluna da prévia à esquerda com `position: sticky` (a prévia acompanha a rolagem dos ajustes) e os controles em cards à direita; abaixo de 960px vira coluna única com a prévia em cima. Meta, Alertas e Chat no OBS já seguem o padrão — não crie variações, e cubra a tela nova com as capturas de 1100px e larga.
- Um push em `main` inicia validação e publicação Windows assinada. Não reutilize uma versão já publicada nem reescreva uma release existente.
- Toda entrega do aplicativo deve concluir a publicação para atualização pelo próprio BotLive. Antes de declarar disponível, confirme a CI, a release publicada e o manifesto público com a versão e assinaturas; um PR ou push isolado não conclui a entrega.
- Preserve a chave de assinatura atual. Nunca imprima, copie para o código ou faça commit da chave privada e sua senha.
- Antes do push, execute os testes pertinentes e `npm run update:check`. Registre falhas e limitações sem afirmar uma homologação que não ocorreu.
