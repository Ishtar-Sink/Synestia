# TASK-21: Revisão de cartões

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 7
- **Dependências:** TASK-05, TASK-11

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Revisão de cartões
- **Tipo:** historia
- **Descrição:** `Flashcard` e `ReviewRating` com `ts-fsrs`, intervalos limitados pela data-alvo e resumo.
- **Critérios de aceite:**
  - [ ] A revisão agenda com o `ts-fsrs` e mostra, nas quatro notas, o próximo intervalo de cada uma (RF-49, CT-28).
  - [ ] A prévia de um cartão já revisado parte do momento da última revisão que o servidor devolve, e o cartão novo parte do zero (RF-49, CT-28).
  - [ ] Cada nota é enviada com o momento do relógio injetado (CT-28).
  - [ ] O intervalo nunca passa da véspera da prova, e o botão mostra "antes da prova" quando o limite atua; sem data-alvo ou com ela passada, não há limite (RF-50, CT-29).
  - [ ] A revisão termina com o resumo de cartões, tempo e data da próxima revisão (RF-52, CT-28).
  - [ ] A tela tem os estados vazio, carregando e erro, com texto explicativo e ação (RF-49).
  - [ ] A tela funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-49).
  - [ ] A virada do cartão dura até 320 ms e vira troca direta com movimento reduzido (RF-49).
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-05, TASK-11
