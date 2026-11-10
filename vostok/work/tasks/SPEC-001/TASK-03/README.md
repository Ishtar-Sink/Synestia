# TASK-03: Motor da conta armada

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 3
- **Dependências:** TASK-05

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Motor da conta armada
- **Tipo:** historia
- **Descrição:** `planSteps` para divisão, multiplicação, soma e subtração, com vírgula, zero intermediário e dízima em 2 casas.
- **Critérios de aceite:**
  - [ ] O motor resolve a divisão na chave com resto, seguindo as 4 perguntas: 287 ÷ 11 dá 26, com resto 1 (RF-33, CT-19).
  - [ ] O motor escreve o zero intermediário no quociente: 208 ÷ 2 dá 104, e não 14 (RF-33, CB-06).
  - [ ] Com vírgula no divisor, o motor iguala as casas e tira as vírgulas antes de dividir: 15 ÷ 2,5 vira 150 ÷ 25 e dá 6 (RF-33, CB-07).
  - [ ] Quando acabam os algarismos e sobra resto, o motor põe a vírgula no quociente e acrescenta o zero: 15 ÷ 2 dá 7,5 (RF-33, CB-08).
  - [ ] Numa dízima, o motor para em 2 casas por padrão e o último passo avisa que a conta continua: 10 ÷ 3 dá 3,33 (RF-33, CB-10, CT-19).
  - [ ] O motor calcula a multiplicação, a soma e a subtração em colunas, inclusive com vírgula: 3,5 × 2,5 dá 8,75, 1.036 + 287 dá 1.323 e 1.000 − 287 dá 713 (RF-34, CT-20).
  - [ ] Todo passo calculado tem um texto falado em pt-br, e a entrada inválida, como a divisão por zero, é recusada com um código estável (RF-33, RF-34).
  - [ ] O motor é TypeScript puro, sem React, sem warnings de lint e de tipos, e sem quebrar os testes do app.
- **Rótulos:** SPEC-001, julgamento
- **Estimativa:** julgamento
- **Bloqueada por:** TASK-05
