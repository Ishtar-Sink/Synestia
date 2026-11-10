# TASK-08: Contexto de conteúdo

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 4
- **Dependências:** TASK-02, TASK-04, TASK-06

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Contexto de conteúdo
- **Tipo:** historia
- **Descrição:** Importação do `.zip` com validação total pelo schema, relatório de erros, procedência por item e catálogo.
- **Critérios de aceite:**
  - [ ] O pacote de exemplo é importado só depois de validado por inteiro contra o schema, e o relatório traz as etapas e as contagens de temas, tópicos, lições, questões, cartões, propostas e simulados (RF-10, RF-12, CT-09).
  - [ ] Um pacote com qualquer item inválido é recusado inteiro, sem gravar nada, com a lista de erros, cada um com o caminho do item e o motivo, mesmo quando é um só entre muitos (RF-11, CT-10, CB-03).
  - [ ] Uma mídia com extensão falsa, como um executável chamado `.png`, recusa o pacote e aparece na lista de erros (CB-04).
  - [ ] Importar de novo a mesma versão de um pacote é recusado como duplicado, sem gravar nada (CB-05).
  - [ ] Cada item importado guarda a fonte, o ano, a licença e a procedência, e a questão de IA não revisada sai marcada (RF-13, CT-09).
  - [ ] A importação e o catálogo exigem a sessão autenticada, e o `.zip` com caminho perigoso é recusado.
  - [ ] O código passa em `cargo fmt` e em `cargo clippy -- -D warnings`, sem `unwrap` nem `expect` fora dos testes e sem arquivo acima de 200 linhas.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-02, TASK-04, TASK-06
