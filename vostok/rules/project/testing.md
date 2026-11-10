# Testes

Define o que é testado, com quais ferramentas e com quais critérios no Synestia.

[project/testing-01]: Toda regra de negócio do domínio tem teste unitário (ex.: agendamento FSRS, data-alvo limitando o intervalo, caderno de erros em 1, 3 e 7 dias, cronômetro do simulado, diagnóstico por área).
[project/testing-02]: Testes de integração rodam contra um PostgreSQL real em container, sem mock de banco.
[project/testing-03]: Componentes e hooks testados com Vitest e Testing Library.
[project/testing-04]: Testes ponta a ponta com Playwright nos fluxos críticos: cadastro e login, importar pacote, estudar lição, responder com as três dicas, revisar cartão, simulado, estudo offline e sincronização.
[project/testing-05]: Testes determinísticos: relógio e geração de ids injetáveis, nada depende da data atual.
[project/testing-06]: Um pacote com um único item inválido é recusado inteiro, sem gravar nada, e o teste confere a lista de erros.
[project/testing-07]: Todo bug corrigido ganha um teste de regressão.
[project/testing-08]: Verificação de acessibilidade com axe nos testes de componente e ponta a ponta, sem violações; Lighthouse com pontuação mínima de 90 nas telas principais.
[project/testing-09]: Cobertura mínima de 80% nas camadas `domain` e `application`.
[project/testing-10]: Animações, transições e elementos temporizados (cronômetro do simulado, contagem regressiva, toasts, progresso de sincronização) ganham teste com gravação em vídeo do Playwright quando o comportamento só se comprova em movimento, e o vídeo vira evidência.
