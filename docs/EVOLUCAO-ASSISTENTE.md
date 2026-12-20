# Evolução do assistente do BotLive

## Direção aprovada

Um moderador assistente com quem o streamer conversa por voz ou texto, capaz de responder ao chat e administrar a live com ferramentas existentes. Interface intuitiva, recursos visíveis, identidade oficial e nenhuma configuração duplicada.

## Entregas em sequência

1. Continuidade de pedidos incompletos de título e categoria: pergunta, complemento chamado explicitamente, prazo e isolamento por perfil, pessoa e origem. Publicado na v0.20.33.
2. Responder a uma pessoa: escolher mensagem real e destinatário, esclarecer ambiguidades e acompanhar publicação. Primeira implementação publicada pela v0.20.35 (a v0.20.34 ficou sem release por falha no dado de um teste): texto exato ou IA com conhecimento, esclarecimento por login/trecho e limites de mensagens recentes da Twitch. Homologação real continua necessária.
3. Interpretação ampliada: saída estruturada da IA validada pelo backend, catálogo permitido de ferramentas e funcionamento básico sem IA. Texto do chat e documentos são dados, não autorização administrativa. Primeira etapa publicada pela v0.20.37 (a v0.20.36 ficou na validação antes do ajuste de compatibilidade): interpretação opcional de título, categoria e resposta, com catálogo limitado, validação e confirmação explícita antes de executar. Moderação e OBS não entram no catálogo da IA.
4. Configuração central: implementada na entrega consolidada v0.20.38, com identidade, personalidade, voz, ativação, captura e orientação de permissões no mesmo destino. Reaproveita ajustes atuais e preserva as regras administrativas existentes. O dashboard prioriza pedidos presentes e usa a identidade visual oficial. A confirmação de funcionamento real de Twitch, provedor e áudio continua dependendo de testes no ambiente de live.
5. Voz: testar saída OBS, escolher provedor, custo e alternativa local, controlar interrupções e impedir que o áudio do próprio bot dispare pedidos.
6. Automação conversacional: chamar receitas existentes; criar rascunhos editáveis antes de ativar novas regras. Evoluir OBS e participação contextual configurável.

Cada etapa exige regressão, manual atualizado e versão própria quando houver commit. Este roteiro não declara as etapas futuras implementadas.

## Critérios de aceite

- Separar pedido entendido, ação executada, mensagem publicada e áudio reproduzido.
- Falha na confirmação não deve repetir a ação; ambiguidades exigem esclarecimento.
- Espectadores e textos citados não adquirem permissão administrativa.
- Preservar confirmação de banimento, isolamento de perfis, resgates e restauração do Voicemod.
- Testar desconexões, duplicações, expiração e concorrência; homologar Twitch e OBS reais separadamente dos testes simulados.
- Alterações visuais exigem capturas em 1100 px e janela larga conforme AGENTS.md.

## Primeira etapa de ações encadeadas e rascunhos — v0.20.40

Implementação de formatos locais para categoria + título com confirmação e resultados separados, além de criação pelo streamer de comandos de resposta fixa desativados para revisão no editor atual. Não exige IA e não amplia o catálogo de ferramentas do modelo. Cancelamento interrompe etapas não iniciadas; falha de resposta não repete ações. A criação verifica conflitos sem substituir dados existentes. Automações arbitrárias geradas por conversa, OBS conversacional e participação contextual continuam etapas futuras.
