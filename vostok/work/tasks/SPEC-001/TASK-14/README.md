# TASK-14: Contexto de administração

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 4
- **Dependências:** TASK-04, TASK-06

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Contexto de administração
- **Tipo:** tarefa
- **Descrição:** Comandos `backup` e `restore` e o estado do último backup.
- **Critérios de aceite:**
  - [ ] O `backup` grava o banco e os arquivos num único arquivo cifrado, e o `restore` traz tudo de volta igual, cada um com um único comando (RF-66, CT-36).
  - [ ] A restauração só acontece com a instância parada e com a chave certa, e não altera nada quando recusa (RF-66).
  - [ ] Sem espaço em disco, o backup falha com código diferente de zero e mensagem clara, e o backup anterior continua lá (CB-18).
  - [ ] A administração consulta o estado do último backup só com a sessão autenticada, e um backup de 8 dias atrás aparece como velho (RF-65, CT-36).
  - [ ] O backup usa o mesmo arquivo de chave, no mesmo formato, que o login usa para guardar o segredo do 2FA, sem pedir outra chave (RF-66).
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-04, TASK-06
