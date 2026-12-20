# Identidade visual do BotLive

Diretrizes registradas pelo responsável pelo projeto em 3 de novembro de 2026. Esta referência orienta a evolução visual do aplicativo.

## Tipografia

- Fonte padrão: **Space Grotesk**.
- Fontes secundárias, na ordem indicada: **Söhne**, **GT America**, **Inter**, **Helvetica Neue**, **Helvetica**, **Arial**, **sans-serif**.

Pilha de fontes de referência:

```css
font-family: "Space Grotesk", "Söhne", "GT America", "Inter", "Helvetica Neue", Helvetica, Arial, sans-serif;
```

A Space Grotesk é incorporada ao aplicativo como fonte variável local, com pesos de 300 a 700 e suporte aos acentos do português. Não depende de instalação da fonte no Windows nem de acesso à internet. A distribuição usa o pacote `@fontsource-variable/space-grotesk`, com licença SIL Open Font License incluída em `public/licenses/space-grotesk-OFL.txt`.

As fontes secundárias são alternativas, usadas na ordem indicada se estiverem disponíveis no sistema. Seus arquivos não são incorporados nesta atualização.

## Cores

Paleta oficial extraída da imagem `cores.png`, enviada pelo responsável pelo projeto em 3 de novembro de 2026 (1670 × 439 pixels). Os códigos foram lidos diretamente em áreas internas uniformes da imagem, evitando bordas e legendas.

| Cor | HEX | RGB |
| --- | --- | --- |
| Verde lima | `#CCFF00` | 204, 255, 0 |
| Grafite | `#1D252C` | 29, 37, 44 |
| Bege acinzentado | `#CBC2B9` | 203, 194, 185 |
| Oliva escuro | `#4E4933` | 78, 73, 51 |
| Cinza claro | `#C1C6C7` | 193, 198, 199 |

Os nomes são descritivos; a referência exata são os códigos HEX. Este registro não define quais combinações devem ser usadas em fundos, textos, botões ou estados. A aplicação nas telas deve preservar legibilidade e validar o contraste de cada combinação.

## Aplicação

A pilha tipográfica é aplicada à interface do BotLive e herdada por títulos, navegação, textos e campos de formulário. Editores de código conservam tipografia monoespaçada para legibilidade. A aplicação nas telas segue as regras de legibilidade, responsividade e validação visual do projeto.

## Aplicação na central do Assistente

A partir da v0.20.39, os fundos, superfícies e divisórias retomam os neutros anteriores por preferência expressa do responsável pelo projeto: fundo escuro `#0B0F16` e claro `#F5F7F9`, com cartões e níveis descritos no capítulo Aparência. Esta preferência substitui a aplicação de grafite e cinza da paleta como fundos da v0.20.38. A paleta oficial permanece nos destaques e textos; o lima destaca ações com texto grafite. No tema claro, o texto de destaque usa oliva para manter leitura. Cores semânticas de erro e atenção continuam distintas.

Preferências de destaque já salvas são preservadas. O texto que usa a cor personalizada recebe uma alternativa legível quando o contraste calculado fica abaixo de 4,5:1 no fundo de referência. Isso não substitui a inspeção visual de cada componente.
