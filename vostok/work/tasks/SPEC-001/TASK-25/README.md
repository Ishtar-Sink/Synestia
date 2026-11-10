# TASK-25: Configurações

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 6
- **Dependências:** TASK-06, TASK-09, TASK-14

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Configurações
- **Tipo:** historia
- **Descrição:** Texto, tema, bloqueio, sessões, exportação e exclusão dos dados, importação e aviso de backup.
- **Critérios de aceite:**
  - [ ] O tamanho do texto de estudo tem três níveis, muda só o conteúdo de estudo e fica salvo (RF-64, CT-35).
  - [ ] O tema muda e fica salvo no navegador (RF-64, CT-35).
  - [ ] O novo tempo de bloqueio por inatividade é gravado no servidor e passa a valer (RF-64, CT-35).
  - [ ] As sessões abertas aparecem, com a atual marcada, e as outras podem ser encerradas (RF-05).
  - [ ] O usuário exporta os próprios dados em JSON e em CSV (RF-07).
  - [ ] O usuário exclui a própria conta depois de confirmar com senha e código, e o erro de senha ou código é explicado (RF-08).
  - [ ] A administração leva à importação de pacote e vê o aviso de backup velho, ou de nenhum backup (RF-65).
  - [ ] A tela tem os estados vazio (nenhum backup), carregando e erro, e funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-64, RF-65).
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-06, TASK-09, TASK-14
