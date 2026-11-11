# Interação

Define como o agente conversa com o usuário quando há uma decisão ou um próximo passo.

[project/interaction-01]: Sempre que houver próximos passos ou uma decisão a tomar, o agente pergunta por um prompt interativo, com a opção recomendada primeiro, em vez de deixar a pergunta só no texto; o tipo do prompt segue as opções ([project/interaction-03] a [project/interaction-05]).
[project/interaction-02]: Quando uma skill pede o template `question`, o texto segue o template e as mesmas opções também vão pelo prompt interativo do tipo certo ([project/interaction-03] a [project/interaction-05]).
[project/interaction-03]: Decisão binária (sim ou não, seguir ou parar, aceitar ou rejeitar) vai pelos botões do próximo passo do app (`wrap_up` no Claude Code desktop), com a recomendada primeiro.
[project/interaction-04]: Com 3 ou mais opções, ou quando o usuário pode querer uma saída diferente das listadas, a pergunta vai pelo prompt de múltipla escolha (AskUserQuestion no Claude Code), que aceita resposta livre; acima de 4 perguntas, elas vão em vários prompts.
[project/interaction-05]: Quando as opções não se excluem (ex.: quais tarefas aprovar, quais evidências aceitar), o prompt de múltipla escolha permite marcar várias (`multiSelect`).
[project/interaction-06]: O agente lê a saída do `vostok context load` e nunca a descarta (`>/dev/null`); depois de uma compactação da conversa, roda `vostok context load` de novo para recuperar o contexto obrigatório.
