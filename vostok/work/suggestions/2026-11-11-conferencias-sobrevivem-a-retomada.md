---
type: improvement
issue: 12
title: "[harness-improvement] Manter as conferências de evidência com o mesmo hash na retomada e não bloquear a tarefa por uma rejeição"
created_at: 2026-11-11T12:09:56Z
---

<!-- Sugestão de melhoria de algo que o harness Vostok já faz (CLI, skills, regras, templates e
     configuração distribuídos), não do projeto do usuário. Use só dados do harness: troque
     caminhos, nomes, trechos de código e saídas do projeto por exemplos neutros e mascare
     segredos. Valide com `vostok suggest check <arquivo>`. Comentários como este não vão para
     a issue. -->

## Versão

- vostok 0.5.3
- Linux 6.18 (WSL2)
- Ferramenta do agente: Claude Code

## Situação atual

Na conferência das evidências de uma tarefa com interface (ex.: `TASK-05`, com 13 evidências, 9 delas prints), o usuário rejeita um print por vez, conforme olha:

1. `vostok task evidence SPEC-001 TASK-05 --rejected tela-a.png --motivo "..."` devolve a tarefa para `in_progress`.
2. Uma segunda rejeição na mesma rodada (`--rejected tela-b.png`) bloqueia a tarefa: `a tarefa TASK-05 ficou bloqueada ... PARE: responda com o template blocker ... a retomada é por vostok task resume`. A terceira rejeição é recusada, porque a tarefa já está bloqueada.
3. A única saída é `vostok task resume SPEC-001 TASK-05 "<decisão>"`, que leva a tarefa a `validating` com `tentativas e resultados zerados`.
4. Depois da correção, `vostok task evidence SPEC-001 TASK-05` gera todas as evidências de novo e todas voltam a pedir conferência humana, inclusive as que o usuário já tinha aceitado e cuja saída não mudou (ex.: `ci-passos.txt`, que só lista os passos de um YAML que a correção não tocou).

Isso é o que a skill `finish-task` documenta ("Depois de um ajuste ou de uma retomada, todas as evidências são geradas e conferidas de novo"), então não é defeito. O efeito na prática:

- Cada nova rodada de ajuste visual (o usuário olha os prints refeitos e pede outro detalhe) faz o usuário conferir de novo as 13 evidências, não só as que mudaram. Numa sessão real, isso aconteceu duas vezes seguidas na mesma tarefa.
- A rejeição de um único print, que pede uma correção pontual, bloqueia a tarefa inteira e exige um `resume`, que por sua vez derruba as conferências.

## Melhoria proposta

1. **Manter a conferência quando o hash não mudou, também depois de `resume` e de ajuste.** O `vostok task evidence` já mantém a conferência com hash igual ("Conferidas mantidas sem gerar de novo"), mas só se não houve ajuste nem retomada depois dela. A proposta é manter sempre que o hash da evidência (calculado sem o cabeçalho com data e commit) for igual ao da evidência conferida. Uma evidência que mudou continua pedindo nova conferência.
2. **A rejeição de uma evidência não bloqueia a tarefa.** `--rejected` devolve a tarefa para `in_progress` e marca só aquela evidência como rejeitada, com o motivo. Várias rejeições na mesma rodada se acumulam numa lista de pendências da tarefa, sem contar como falhas para o limite de tentativas. O bloqueio fica para falhas de teste e regressão, que já têm o limite próprio.
3. **Mostrar na saída o que caiu e por quê**, ex.: `Conferências mantidas (hash igual): ci-passos.txt, e2e.txt; a conferir de novo (mudou): tela-a.png, tela-b.png`.

## Benefício

- Quem confere as evidências (o usuário) revê só o que mudou. Numa tarefa de tela com 10 a 15 evidências e duas ou três rodadas de ajuste fino, isso corta a maior parte das conferências repetidas.
- A conferência visual fica iterativa, como ela é na prática: olhar, pedir um ajuste, olhar de novo só o print refeito.
- O agente não precisa escolher entre rejeitar em lote (para evitar o bloqueio) e rejeitar conforme o usuário fala, o que hoje muda o resultado.
- A rastreabilidade se mantém: cada conferência continua amarrada ao hash da saída que o usuário viu.

## Alternativas consideradas

- **Contorno usado hoje:** o agente junta todas as rejeições da rodada antes de rodar `--rejected` e faz uma única retomada. Isso reduz, mas não evita, a perda das conferências já feitas, e depende de o agente adivinhar quando o usuário terminou de olhar.
- **Conferência por pasta ou por tipo** (aceitar todos os prints de uma vez): diminui o trabalho, mas perde a precisão de saber qual saída foi vista.
- **Manter o comportamento e só avisar** que a retomada derruba as conferências: deixa o usuário escolher melhor, mas não reduz o retrabalho.
