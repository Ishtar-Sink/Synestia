# TASK-13: Contexto de redação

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

- **Título:** Contexto de redação
- **Tipo:** tarefa
- **Descrição:** Rascunhos de redação por proposta, salvos no servidor.
- **Critérios de aceite:**
  - [ ] O rascunho de redação de cada proposta é salvo no servidor e volta igual depois de recarregar a página (RF-63).
  - [ ] Cada salvamento substitui o anterior, e a proposta tem um único rascunho por conta (RF-63).
  - [ ] Sem rascunho, a leitura devolve um texto vazio; proposta inexistente e rascunho inválido são recusados com códigos estáveis (RF-63).
  - [ ] A rota do rascunho está no OpenAPI, e o código passa no `clippy` e no `fmt` sem avisos.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-06, TASK-08
