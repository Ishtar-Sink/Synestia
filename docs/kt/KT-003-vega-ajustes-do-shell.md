---
id: KT-003
title: "Ajustes do shell da Vega: menu da conta, reset global e FocusHeader"
status: ready
author: "Victor Batalha"
created_at: 2026-11-11
origin: Ishtar-Sink/Synestia
destination: Ishtar-Sink/Vega
sources: [SPEC-001, KT-001]
---

# Ajustes do shell da Vega: menu da conta, reset global e FocusHeader

## Como usar este documento

Este é um documento de transferência de conhecimento (KT) do Synestia para a Vega. Ele foi
gerado no repositório do Synestia e **não alterou nada fora dele**. Para virar trabalho na
Vega:

1. Copie este arquivo para o repositório da Vega ou cole o conteúdo numa sessão aberta lá.
2. Peça a criação de uma spec a partir dele (`create-spec`). É uma correção pequena, do tipo
   `fix` ou `improvement`.
3. As decisões marcadas como **"a Vega decide"** ficam para o refinamento lá.

## Contexto

O Synestia montou a base do app web sobre a Vega 0.3.0 (TASK-05 da SPEC-001). Na conferência
dos prints, o usuário apontou três defeitos visuais, e a TASK-18 achou um quarto (o título do
`FocusHeader` sem cor no tema escuro). Todos vêm de comportamento da Vega e aparecem em
qualquer produto que use o `AppShell` e o `FocusHeader`. Hoje o Synestia contorna dois deles
com CSS próprio e convive com os outros.

| # | Defeito | Onde aparece | Contorno no Synestia hoje |
|---|---|---|---|
| 1 | O menu da conta, com `placement="right-end"` no rodapé da `Sidebar`, começa por cima da borda da barra lateral | Sidebar a partir de 720 px | Nenhum: o menu fica 4 px sobre a borda |
| 2 | O `body` fica com a margem padrão de 8 px do navegador | Todas as telas: a `BottomNav` e o rodapé fixo do modo foco não encostam na borda da tela | `apps/web/src/app/global.css` com `margin: 0` |
| 3 | O `FocusHeader` não tem padding horizontal: o botão de sair, a posição (`3/8`) e a barra de progresso encostam nas bordas | Modo foco, em qualquer largura | `className` com `padding-inline: var(--s4)` |
| 4 | O título do `FocusHeader` não define cor e herda o preto do navegador: no tema escuro, fica quase invisível | Modo foco, tema escuro | Nenhum: os prints escuros tiram o `h1` do axe |

**Prazo desejado:** sem urgência; antes das telas de lição e de simulado do Synestia (ondas 6
e 7 da SPEC-001, por volta de **18/11**), para os prints dessas telas já saírem certos.

## Escopo

1. `MenuButton`: o `right-end` abre fora do contêiner lateral, e o gatilho pode ocupar a
   largura toda.
2. CSS global: reset mínimo no `styles.css`, com a cor do texto no `body` e no título do
   `FocusHeader` (defeitos 2 e 4).
3. `FocusHeader`: padding horizontal próprio.

Fica fora: posições novas do `MenuButton` além do necessário para o item 1. O Synestia
chegou a testar o menu abrindo para cima, dentro da barra, e descartou: o padrão do
ecossistema, como no Atria, é o menu à direita da barra lateral.

## Regras da Vega que este pedido respeita

| Regra da Vega | Efeito neste pedido |
|---|---|
| `code-style-03` | Os componentes continuam repassando `className`, `style`, atributos e `ref`; nada do que o Synestia faz hoje com `className` quebra |
| `architecture-04` | Nenhuma regra de produto entra no componente: a distância do menu e o padding vêm de tokens |
| `accessibility-01` | O menu continua dentro da janela e alcançável por teclado; o alvo de toque do gatilho continua com 44 px |
| `testing-01` a `testing-03` | Cada item ganha teste por papel e nome acessível, e o axe continua sem violações |

## Itens

### 1. `MenuButton` com `right-end` dentro da `Sidebar`

**O que acontece hoje.** O `right-end` posiciona o menu com `left: calc(100% + var(--space) * 2)`,
medido a partir da raiz do `MenuButton`. No rodapé da `Sidebar`, essa raiz fica dentro do
padding de `var(--s3)` (12 px). O menu abre a 8 px do gatilho e, por isso, começa 4 px antes
da borda direita da barra, por cima dela. Com a raiz `inline-flex` padrão, o menu começa no
meio da barra lateral.

Medidas a 1280 px, no Synestia: a borda da `Sidebar` fica em x = 240, e o menu começa em
x = 236.

**O que se espera.** No rodapé da `Sidebar`, o menu abre inteiro à direita da barra lateral,
com um respiro a partir da borda (ex.: `var(--s2)`), alinhado pela base ao gatilho. Fora da
`Sidebar`, o `right-end` continua como hoje.

**Proposta:**

- O `right-end` mede a distância a partir da borda do contêiner lateral mais próximo, e não
  da raiz do `MenuButton`. Uma forma simples: a `Sidebar` expõe uma variável CSS com o próprio
  padding horizontal (ex.: `--sidebar-inset`), e o `right-end` soma essa variável ao respiro.
- Uma prop `block` (ou `fullWidth`) no `MenuButton`, que deixa a raiz e o gatilho na largura
  do contêiner. O Synestia faz isso hoje com `className` na raiz.

**Uso no Synestia:** o `AccountMenu` no rodapé da `Sidebar`, com avatar, nome e chevron à
direita, como no protótipo (`docs/prototipo/index.html`, fn `accountMenu`).

### 2. Reset global mínimo no `styles.css`

**O que acontece hoje.** O `@ishtar-sink/vega/styles.css` traz só os estilos dos componentes.
Sem reset, o `body` mantém a margem de 8 px do navegador. A `BottomNav` e qualquer rodapé
fixo ficam a 8 px da borda inferior, e aparece uma moldura branca em volta do app no tema
escuro.

Sem `color` no `body`, todo texto que não define cor própria herda o preto do navegador. O
título do `FocusHeader` é um caso: a regra dele define fonte e tamanho, mas não a cor, e no
tema escuro ele fica quase invisível, preto sobre `var(--bg)` (prints do modo foco a 1280 px no
tema escuro, no Synestia). O axe acusa contraste insuficiente nesse título.

**Proposta:** o `styles.css` (ou um `base.css` exportado à parte) com o reset mínimo:
`html, body { margin: 0 }`, mais o que a Vega já pressupõe (`box-sizing`, o fundo
`var(--bg)` e a cor `var(--text)` no `body`). Independentemente do reset, o título do
`FocusHeader` define `color: var(--text)`, como os títulos dos outros componentes.

### 3. `FocusHeader` com padding horizontal

**O que acontece hoje.** O `.root` do `FocusHeader` tem `padding: calc(var(--space) * 2) 0`.
Sem padding horizontal, o botão de sair, a posição e a barra de progresso encostam nas bordas
da tela.

**Proposta:** `padding-inline: var(--s4)` no próprio `FocusHeader`, com a área segura
(`env(safe-area-inset-left/right)`), como o modo foco do protótipo do Synestia.

## Como o Synestia vai usar

| Item | O que o Synestia remove depois da nova versão |
|---|---|
| 1 | O `className` de largura na raiz do `MenuButton`, trocado pela prop nova |
| 2 | O `apps/web/src/app/global.css` e a exclusão do `h1` do axe nos prints escuros do modo foco |
| 3 | O `className` com `padding-inline` no `FocusHeader` do `FocusLayout` |

## A Vega decide

1. **Item 1:** variável da `Sidebar`, contexto React ou outra forma de o `MenuButton` saber
   que está no rodapé lateral; e o nome da prop de largura (`block`, `fullWidth`).
2. **Item 2:** reset dentro do `styles.css` ou num `base.css` à parte, para quem não quer
   CSS global.
3. **Versão:** os quatro numa 0.3.1.
