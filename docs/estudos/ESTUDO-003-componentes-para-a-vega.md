---
id: ESTUDO-003
title: "Componentes que faltam na Vega para o Synestia"
status: draft
author: "Victor Batalha"
created_at: 2026-11-10
tags: [vega, componentes, ui, ecossistema]
---

# Componentes que faltam na Vega para o Synestia

## Resumo

Este estudo compara o que a interface do [ESTUDO-002](ESTUDO-002-interface-e-experiencia.md)
precisa com o que a Vega (`@ishtar-sink/vega` 0.1.0, extraída do Atria na SPEC-001 dela)
oferece hoje. A regra do projeto é pedir à Vega todo componente que sirva a mais de um
produto, em vez de criá-lo no Synestia ([project/stack-07]).

O levantamento separa três grupos:

- **8 extensões** de componentes que a Vega já tem.
- **17 componentes novos** que fazem sentido para o ecossistema. 9 deles são da fase 1: 4
  desses 9 já existem no Atria fora da Vega, e 1 existe só em parte.
- **15 grupos de componentes do Synestia**, que ficam em `apps/web` porque só fazem sentido
  para um produto de estudo.

**Recomendação:** pedir agora o **lote 1** (9 componentes novos e 4 extensões, todos da
fase 1) e deixar o **lote 2** para antes da fase 2. O prazo da fase 1 (por volta de 22/11)
é curto. Os 4 componentes cujo padrão já está pronto no Atria são os mais baratos de
incluir. Só o `AppShell` existe lá como peça própria; os outros três estão escritos inline
nas features. O pedido está detalhado no [KT-001](../kt/KT-001-vega-lote-1.md).

## O que a Vega já cobre

| Necessidade no Synestia | Componente da Vega |
|---|---|
| Ações, inclusive com carregamento | `Button`, `IconButton`, `MenuButton` |
| Formulários de cadastro, perfil e administração | `TextField`, `SelectField`, `Checkbox`, `FormGrid`, `FormActions` |
| Data da prova | `DateField`, `Calendar` |
| Escolha curta (tema claro ou escuro, modo prova ou treino) | `SegmentedField` |
| Exemplo do cotidiano, armadilha, cartão de tema | `Card` com `tone` (`accent`, `warning`) |
| Cabeçalho das telas de navegação | `PageHeader` |
| Abas (Revisar: cartões e caderno) | `Tabs` |
| Confirmações (sair com resposta não enviada, entregar o simulado) | `Dialog`, `ConfirmDialog` |
| Avisos passageiros (sincronizado, importado) | `Toast`, `ToastRegion` |
| Estados vazio, carregando e erro | `EmptyState`, `LoadingState`, `Skeleton`, `ErrorState` |
| Progresso da sessão, do download e da importação | `ProgressBar` |
| Selos (fonte e ano, "gerado por IA, não revisado", motivo do erro) | `Badge` |
| Marca da instância e do white label | `BrandLogo` e a API de tema (`defineTheme`, camada de marca) |
| Cor de tema sem imagem própria | `ItemSwatch` |
| Validar o contraste da cor de marca no backoffice | `contrastRatio`, `checkThemeContrast` |

## Extensões de componentes existentes

| Componente | O que falta | Por que é geral | Lote |
|---|---|---|---|
| `Button` | Tamanho grande (48 px) e largura total, para a ação principal no rodapé de telas de celular | Qualquer produto com fluxo no celular | 1 |
| `ProgressBar` | Valor visível opcional ("4 de 9") e modo indeterminado | Uploads, importações e sincronização em qualquer produto | 1 |
| `Card` | Variante interativa (link ou botão) para cartões que levam a outra tela. A seleção entre opções fica no `RadioGroup` com variante `card` | Listas de cartões em qualquer produto | 1 |
| `PageHeader` | Variante compacta de modo foco, com sair, título e posição | Fluxos guiados, como assistentes e checkout | 1 |
| `Toast` | Ação opcional ("Desfazer", "Tentar de novo") | Optimistic UI, que o Atria já usa | 2 |
| `Tabs` | Rolagem horizontal no celular quando as abas não cabem | Telas com muitas abas no celular | 2 |
| `EmptyState` | Ilustração opcional por slot | Primeira execução de qualquer produto | 2 |
| Tokens | Tamanho de texto de leitura ajustável (escala aplicada a uma região) | Leitores longos: diário e notas no Atria | 2 |

## Componentes novos para a Vega

**Atria** na coluna "Já existe" quer dizer que o componente está no código do Atria
(`apps/web/src`) e não foi extraído para a Vega.

| Componente | Para que serve no Synestia | Quem mais usaria | Já existe | Lote |
|---|---|---|---|---|
| **Conjunto de ícones** (subconjunto do Lucide) | Ícones de interface (confere, fechar, setas, lâmpada da dica, relógio, offline, sincronizar). A Vega só tem os ícones de visualização | Todos | Não: o Atria tem SVG inline em 28 arquivos, que o Lucide substitui | 1 |
| **`AppShell`, `Sidebar` e `BottomNav`** | Estrutura do app: barra lateral no computador e barra inferior no celular | Atria, Nebula, Translunar | Atria (`app/layout/`: barra lateral, topo e gaveta abaixo de 720 px); a `BottomNav` é nova | 1 |
| **`TextAreaField`** | Redação, campo de resposta aberta, texto de dúvida no fórum | Atria (diário, metas, leitura) | Atria, inline nos formulários, não como componente | 1 |
| **`RadioGroup`** | Alternativas de questão e escolhas de configuração | Atria (formulários) | Atria, inline no diário e em finanças, não como componente | 1 |
| **`Switch`** | "Disponível offline", preferências | Atria (notificações) | Atria, inline em `notification-settings-card.tsx`, não como componente | 1 |
| **`Disclosure` / `Accordion`** | Escada de dicas, "por quê?" de cada linha da resolução, seções de ajuda | Atria (detalhes), Translunar (logs) | Não | 1 |
| **`Callout`** | Aviso inline com ícone, título e texto (armadilha, aviso de envio à IA, backup velho) | Atria, Translunar | Não (hoje é `Card` com `tone`) | 1 |
| **`BottomSheet` / `Drawer`** | Grade de questões do simulado e filtros no celular | Atria (filtros no celular), Nebula (fila) | Não | 1 |
| **`Prose`** | Renderização e sanitização de Markdown, com a tipografia de leitura (`.prose`, 68 caracteres, `line-height` 1,6) | Atria (notas, diário), Translunar | Parcial no Atria | 1 |
| **`FileField` / `Dropzone`** | Importar pacote, foto da redação (fase 2), backup | Atria (PDFs e capas do acervo) | Atria (acervo) | 2 |
| **`Breadcrumbs` / `BackLink`** | Navegação em tema, tópico e lição no computador | Atria | Atria (`shared/navigation/back-link.tsx`, topbar) | 2 |
| **`Avatar` e troca de usuário** | Perfil no topo e trocar de usuário em aparelho compartilhado | Atria (usuários e convites) | Não | 2 |
| **`Tooltip` / `Popover`** | Explicar um termo da matéria e os atalhos de teclado | Todos | Não | 2 |
| **`DataTable`** | Turmas, alunos, notas de provas em papel e auditoria | Atria (relatórios, admin) | Parcial no Atria | 2 |
| **`StatTile`** | Números do diagnóstico e do acompanhamento da turma | Atria (painel e relatórios) | Atria (dashboard) | 2 |
| **`Timer` / `Countdown`** | Cronômetro do simulado e contagem até a prova | Flare (duração), Atria (lembretes) | Não | 2 |
| **`ConnectionStatus`** | Indicador de offline, sincronizando e sincronizado | Qualquer PWA do ecossistema | Não | 2 |

## Componentes que ficam no Synestia

Só fazem sentido num produto de estudo. Ficam em `apps/web`, montados sobre os componentes
da Vega:

| Componente | Montado sobre |
|---|---|
| `FocusLayout`, o modo foco | `PageHeader` (variante foco), `ProgressBar`, `Button` grande |
| `LessonStep`, o bloco da lição com revelação | `Card`, `Prose` |
| `CheckQuestion`, a pergunta intermediária | `RadioGroup`, `TextField` |
| `EverydayExample` e `PitfallNote` | `Callout` |
| `ColumnArithmetic`, a conta armada (divisão na chave, multiplicação, soma) | Grade própria, com tokens da Vega |
| `MathFormula`, o KaTeX carregado sob demanda | Nenhum |
| `QuestionView`, com as alternativas e o selo de fonte | `Card` selecionável, `Badge` |
| `HintLadder`, as três dicas | `Disclosure` |
| `WorkedSolution`, a resolução linha por linha | `Disclosure`, `Prose`, `MathFormula` |
| `MistakeReasonPicker`, onde travou | `RadioGroup` ou `SegmentedField` |
| `Flashcard` e `ReviewRating` | `Card`, `Button` |
| `ExamNavigator`, a grade do simulado | `BottomSheet`, `Button` |
| `AreaDiagnostic`, o resultado por área | `StatTile`, `ProgressBar` |
| `EssayEditor`, com o contador de linhas e o esqueleto | `TextAreaField` |
| `DailyMission`, `TargetCountdown` e `ImportReport` | `Card`, `Countdown`, `Callout` |

Se outro produto do ecossistema precisar de algum deles, ele sobe para a Vega nesse
momento.

## Recomendação de pedido

**Lote 1, pedir agora (fase 1),** pelo [KT-001](../kt/KT-001-vega-lote-1.md):

1. **Padrão já pronto no Atria** (mais barato, mas exige separar do código do Atria): o `AppShell` com a `Sidebar` e a `BottomNav`, o
   `TextAreaField`, o `RadioGroup` e o `Switch`.
2. **Novos:**
   - o conjunto de ícones (subconjunto do Lucide);
   - `Disclosure`, `Callout`, `BottomSheet` e `Prose`;
   - as extensões de `Button`, `ProgressBar`, `Card` e `PageHeader`.

**Lote 2, antes da fase 2:**

- `FileField`, `Breadcrumbs`, `Avatar`, `Tooltip`, `DataTable`, `StatTile`, `Timer`,
  `ConnectionStatus`;
- as extensões de `Toast`, `Tabs`, `EmptyState` e a escala de leitura.

**Se o lote 1 não ficar pronto a tempo da fase 1:** o `Timer` e o `ConnectionStatus` são
simples o bastante para nascer no Synestia e subir para a Vega depois. Isso fere
[project/stack-07] e precisa de uma decisão registrada. A alternativa é usar só `Card`,
`Button` e `ProgressBar` na fase 1 e aceitar uma interface mais crua até a Vega receber os
componentes.

## Decisões tomadas

Decididas com o Victor em 2026-11-10:

| Tema | Decisão |
|---|---|
| Ícones | Um subconjunto do Lucide (licença ISC, compatível com AGPL), empacotado na Vega, sem CDN |
| `AppShell` | A Vega entrega as peças separadas (`Sidebar`, `BottomNav` e `Topbar`) e também um `AppShell` padrão que as compõe com o comportamento responsivo. O produto pode usar só as peças |
| `Prose` | Além de estilizar, renderiza Markdown e sanitiza o resultado, igual em todos os produtos. A Vega passa a ter uma dependência de parser e de sanitização, escolhida na própria Vega |
| Forma do pedido | Um documento de transferência de conhecimento (KT) gerado neste repositório, sem alterar nada fora dele. Quem mantém a Vega leva o documento para lá |

## Fontes

- Vega, `src/index.ts` e o README, no estado da 0.1.0: <https://github.com/Ishtar-Sink/Vega>
- SPEC-001 da Vega, "Extrair os componentes do Atria para a Vega" (fora do escopo:
  componentes novos que não existem no Atria).
- Atria, `apps/web/src/app/layout/`, `apps/web/src/shared/` e formulários das features, no
  clone local de 2026-11-10.
- [ESTUDO-002](ESTUDO-002-interface-e-experiencia.md), telas e componentes da interface.
