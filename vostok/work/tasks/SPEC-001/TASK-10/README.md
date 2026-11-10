# TASK-10: Contexto de estudo

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 5
- **Dependências:** TASK-06, TASK-08

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Contexto de estudo
- **Tipo:** historia
- **Descrição:** Progresso das lições, respostas, caderno de erros com 1, 3 e 7 dias, domínio em faixas e missão do dia.
- **Critérios de aceite:**
  - [ ] O progresso da lição é salvo a cada passo, nunca volta para trás e é retomado exatamente no passo salvo, com a lição em andamento oferecida para continuar (RF-20).
  - [ ] A missão do dia junta as revisões pendentes, o próximo passo de estudo e questões do tópico em andamento, e sem data-alvo fica só com as revisões e o próximo passo (RF-22).
  - [ ] Um item da missão pode ser trocado por outro do mesmo tipo, e a revisão, que não tem substituto, é recusada sem erro de sistema (RF-23).
  - [ ] A versão curta da missão soma até 10 minutos (RF-24).
  - [ ] O tempo de cada item vem da média do próprio usuário a partir de 3 registros e, antes disso, do padrão de 12 minutos por lição, 3 por questão e 45 segundos por cartão (RF-25).
  - [ ] Os temas e tópicos saem com o domínio em faixas, e um tópico passa de começando a praticando e a firme pela regra RN-10 (RF-27, CT-16).
  - [ ] Errar uma questão ou abrir a dica 3 registra no caderno a questão, a resposta dada, o motivo e o tópico, e as dicas 1 e 2 não contam como erro (RF-45, CT-27).
  - [ ] Cada entrada do caderno volta em 1, 3 e 7 dias, é superada depois da terceira volta certa e recomeça em 1 dia depois de um novo erro (RF-46, CT-27).
  - [ ] O código passa em `cargo fmt` e em `cargo clippy -- -D warnings`, sem `unwrap` nem `expect` fora dos testes e sem arquivo acima de 200 linhas.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-06, TASK-08
