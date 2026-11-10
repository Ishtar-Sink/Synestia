# Interação

Define como o agente conversa com o usuário quando há uma decisão ou um próximo passo.

[project/interaction-01]: Sempre que houver próximos passos ou uma decisão a tomar, o agente pergunta com o prompt de múltipla escolha (AskUserQuestion no Claude Code), com a opção recomendada primeiro, em vez de deixar a pergunta só no texto; acima de 4 perguntas, elas vão em vários prompts.
[project/interaction-02]: Quando uma skill pede o template `question`, o texto segue o template e as mesmas opções também vão pelo prompt de múltipla escolha.
