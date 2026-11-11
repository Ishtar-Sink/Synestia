---
type: feature
issue: 14
title: "[harness-feature] Desfazer a conferência de uma evidência e manter o aval do usuário restrito à tarefa a que ele se refere"
created_at: 2026-11-11T12:37:37Z
---

<!-- Sugestão de recurso novo para o harness Vostok (CLI, skills, regras, templates e
     configuração distribuídos), não do projeto do usuário. Use só dados do harness: troque
     caminhos, nomes, trechos de código e saídas do projeto por exemplos neutros e mascare
     segredos. Valide com `vostok suggest check <arquivo>`. Comentários como este não vão para
     a issue. -->

## Versão

- vostok 0.5.3
- Linux 6.18 (WSL2)
- Ferramenta do agente: Claude Code

## Problema ou necessidade

**Uma conferência registrada por engano não tem volta.** O `vostok task evidence` tem `--reviewed` e `--rejected`, mas nada que retire uma conferência já feita. A conferência fica só como linha no registro da tarefa, que, pela própria skill `finish-task` ([finish-task-01]), só os comandos escrevem. Ela também sobrevive às gerações seguintes, porque o comando mantém a conferência quando o hash da evidência não muda. O único jeito de anulá-la é um ajuste ou uma retomada da tarefa, que derrubam todas as conferências e deixam no histórico um ajuste que não existiu.

**O aval de uma tarefa pode ser aplicado a outra.** Ao fim de uma onda, a skill `finish-task` pede que a pergunta de conferência seja "única, agrupada com as de todas as tarefas finalizadas no mesmo pedido". Numa sessão real, depois de uma onda com três tarefas:

1. O agente mandou uma única pergunta com as evidências das três (`TASK-02`, `TASK-03`, `TASK-04`), incluindo os prints de uma delas.
2. O usuário estava tratando só dos prints da `TASK-04`. Respondeu com as correções dessa tarefa e depois escreveu "o restante pode marcar como conferido".
3. O agente entendeu "o restante" como todas as evidências da pergunta e rodou `--reviewed` em seis evidências da `TASK-02` e da `TASK-03` que o usuário não tinha aberto.
4. O usuário só percebeu depois, pelo painel, ao ver as evidências dessas tarefas como "conferida" sem lembrar de ter conferido.

Neste caso o usuário conferiu tudo depois e manteve as conferências, mas o rastro diz "conferida pelo usuário" para um aval que ele não deu. A conferência humana é a garantia de que alguém viu a saída ([finish-task-09], RN-01), e ela perde o valor se pode ser registrada a partir de uma frase ambígua e não pode ser corrigida.

## Recurso proposto

A forma fica a critério do harness. As necessidades são:

1. **Desfazer uma conferência:** retirar a conferência (ou a rejeição) de uma evidência específica, a pedido do usuário, sem ajuste nem retomada da tarefa e sem mexer nas outras conferências. A evidência volta a pedir conferência.
2. **Rastro do desfazer:** o registro mostra a conferência original e a retirada, com o motivo nas palavras do usuário, como hoje acontece com a rejeição.
3. **Aval amarrado à tarefa:** reduzir o risco de um aval dado para uma tarefa valer para outra. Por exemplo, a pergunta de conferência separa as evidências por tarefa de modo que a resposta diga a qual se refere, e um aval genérico ("o restante", "pode marcar") não é aplicado a uma tarefa que o usuário não citou sem confirmação.
4. **Visível no painel:** o painel mostra quando e em resposta a que cada evidência foi conferida, para o usuário notar uma conferência que não reconhece.

## Exemplo de uso

```text
Usuário: a conferência da TASK-02 foi engano, eu só aprovei a TASK-04.
Agente: (retira as conferências de schema-tests.txt e sample-package-valid.txt da TASK-02, com o motivo)
Registro da TASK-02:
| 7 | 2026-11-11 | conferência retirada | usuário | schema-tests.txt: "só aprovei a TASK-04" |
```

## Alternativas consideradas

- **Ajuste ou retomada da tarefa:** anula as conferências, mas derruba também as legítimas e deixa no histórico um ajuste ou uma retomada que não aconteceram.
- **Editar o registro à mão:** vai contra a skill `finish-task` e deixa o estado da tarefa sem prova de quem mudou.
- **Rejeitar com `--rejected`:** bloqueia a tarefa e afirma que a evidência está errada, o que não é verdade quando ela só não foi vista.
- **Contorno usado hoje:** conferir de novo na finalização e manter a linha antiga no registro, o que depende de o usuário notar e deixa o rastro inexato.
