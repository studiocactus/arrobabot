# Presets e aparência

## Tipografia do aplicativo

A fonte padrão da interface é **Space Grotesk**, incluída no aplicativo para funcionar também sem internet. Títulos, menus, botões e campos usam essa família automaticamente; não é necessário instalar fontes no Windows. As alternativas seguem a ordem Söhne, GT America, Inter, Helvetica Neue, Helvetica, Arial e sans-serif, conforme disponíveis no sistema. Editores de código usam fonte monoespaçada.

## O que um preset guarda

| Tipo | Conteúdo |
|---|---|
| Comandos | Um ou todos os fluxos de gatilho por comando selecionados |
| Fluxo de automação | Uma ou todas as automações selecionadas |
| Personalidade de IA | Provedor, modelo, personalidade e restrições, sem chave; o campo legado de fallback não é usado |
| Perfil completo | Fluxos, IA, restrições, módulos e configurações selecionadas de módulos, tema e cor |
| Tema visual | Modo claro/escuro e cor de destaque do painel |

Um preset de perfil não inclui notas, histórico, saldos, filas, apostas, senhas ou contas vinculadas. Ele também não transporta todas as configurações externas: endpoints de voz/Obsidian e segredos precisam ser configurados no destino.

O tema é global no aplicativo. Aplicar um preset de perfil com tema pode alterar a aparência de todo o painel.

## Criar na biblioteca

1. Selecione o perfil de origem.
2. Abra **Biblioteca de presets → Salvar como preset**.
3. Dê um nome.
4. Escolha o tipo.
5. Para comando/fluxo, selecione uma automação ou todas as desse tipo.
6. Informe tags separadas por vírgula.
7. Clique em **Salvar preset**.

A busca combina nome, tipo e tags. Exemplos de tags: boas-vindas, xadrez, sorteio.

Também há atalhos: ícone de pacote na lista de comandos/fluxos; **Salvar como preset** na tela de IA; **Salvar tema como preset** nas Configurações. O atalho do tema depende de existir um perfil selecionado.

## Exportar

No cartão do preset, clique em **Exportar**, escolha uma pasta e salve a extensão .botlivepreset. O arquivo é JSON versionado, limite de dois megabytes.

A exportação retira campos de contas vinculadas e não lê as chaves do cofre. Há verificações para campos de credenciais e padrões conhecidos de segredo. Endereços de webhook em ações podem impedir a exportação porque podem conter credenciais.

Textos livres podem conter informações pessoais que você tenha escrito. Revise o conteúdo antes de compartilhar. O validador não é um detector universal de todo segredo possível.

## Importar e aplicar

1. Selecione o perfil de destino.
2. Clique em **Importar arquivo** e escolha o arquivo.
3. Confira nome, tipo, destino e quantidade de automações.
4. Se houver conflitos, escolha a política.
5. Clique em **Confirmar aplicação**.
6. Revise os fluxos e ative os que quiser usar.

| Opção de conflito | Efeito |
|---|---|
| Escolha antes de continuar | Não permite aplicar enquanto houver conflito sem decisão |
| Manter configurações atuais | Pula as automações conflitantes |
| Substituir as configurações em conflito | Substitui os fluxos identificados como conflitantes |

A comparação de conflito considera nome e, para comandos importados, padrão do comando. Não trata todos os casos de comandos equivalentes como duplicatas; revise diferenças de capitalização e sobreposição.

A política trata conflitos de automação. Em presets de perfil/personalidade, as configurações daquele tipo são aplicadas mesmo quando você escolhe manter automações atuais. Faça backup ou exporte a configuração anterior se precisar voltar.

Fluxos importados ficam desativados. Conta, Client ID e credenciais existentes no destino são preservados. Salvar uma configuração na biblioteca e aplicá-la ao perfil são etapas diferentes.

## Exemplos fornecidos

- examples/boas-vindas.botlivepreset: comando !ola com resposta e overlay.
- examples/assistente-ia.botlivepreset: personalidade de comunidade em português.

O preset de IA deixa o modelo vazio: selecione um modelo existente antes de testar.

## Personalizar o painel

Em **Configurações → Do seu jeito**, a seção **Aparência** mostra duas amostras com prévia do resultado: **Escuro** e **Claro**. Clique na que quiser; o painel inteiro troca na hora e a escolha fica salva. O botão de sol/lua na barra superior alterna o mesmo modo.

**Cor de destaque** tem uma fila de amostras prontas (coral, âmbar, verde, azul, violeta e rosa) com anel no que está em uso: um clique aplica a cor em todo o painel — botões, ícones ativos, bordas realçadas e recuos seguem a escolha, inclusive os que antes ficavam verdes por padrão. A caixa de cor ao lado escolhe qualquer outra tonalidade. A cor escolhida vale para os dois modos, então as amostras foram escolhidas com luminosidade intermediária, legível no escuro e no claro; cores muito claras perdem leitura no modo claro. O texto dos botões principais ajusta o contraste sozinho.

**Restaurar padrão** remove a cor personalizada e volta à cor do modo atual. Não apaga perfis nem configurações de módulos.

O item ativo do menu, o link do painel de boas-vindas e as tags seguem a cor de destaque nos dois modos: o tom é derivado do acento misturado com o texto do tema, então permanece legível no escuro e no claro. Estados de resultado (sucesso, aviso, erro) e os tipos de tag (roxo, âmbar, azul) têm tom próprio para cada modo. A ilustração do painel de boas-vindas e os detalhes esverdeados dela são arte da marca e não mudam com a cor.

Não há editor completo de CSS ou de todas as cores da interface.

## O que não confundir

- Preset: reutiliza configurações.
- Backup: preserva banco, memórias e estado operacional.
- Exportar: grava um arquivo para guardar ou compartilhar.
- Aplicar: altera o perfil selecionado.
- Tema do painel: aparência do aplicativo; não é o visual completo do overlay OBS.

## Timers e contadores nos presets

Timers são fluxos: exporte como Fluxo de automação ou Perfil completo. O intervalo e a opção de contar usos acompanham a configuração; os totais dos contadores não acompanham. Fluxos importados ficam desativados. Confira destino e intervalos antes de ativar.

## Paleta padrão

O padrão visual usa a paleta oficial: lima `#CCFF00`, grafite `#1D252C`, bege `#CBC2B9`, oliva `#4E4933` e cinza `#C1C6C7`. Restaurar o destaque volta ao lima nos dois temas; texto de destaque adapta o contraste ao fundo. Cores personalizadas salvas continuam disponíveis. A fonte permanece Space Grotesk incorporada localmente.

### Fundos neutros anteriores

Por preferência do responsável pelo projeto, a v0.20.39 restaura os fundos e superfícies anteriores: fundo escuro `#0B0F16`, cartões `#111720`, superfícies `#171E29` e `#1D2632`; no claro, fundo `#F5F7F9`, cartões brancos e superfícies `#F1F4F7` e `#E6EDF2`. O verde oficial, a Space Grotesk, a organização e as cores de destaque personalizadas continuam disponíveis. As amostras em Configurações acompanham estes fundos.

O banner de boas-vindas também retoma o fundo sóbrio anterior, com a ilustração preservada, contraste nos cartões e verde concentrado no botão e nos detalhes. Ele continua condicionado ao estado de desconexão existente.
