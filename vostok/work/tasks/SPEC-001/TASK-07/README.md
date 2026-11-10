# TASK-07: Telas de primeiro acesso

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 4
- **Dependências:** TASK-05, TASK-06

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Telas de primeiro acesso
- **Tipo:** historia
- **Descrição:** Cadastro, configuração do TOTP, login e data-alvo no app.
- **Critérios de aceite:**
  - [ ] Numa instância sem contas, o app leva ao primeiro acesso e cria a conta de administração com nome, e-mail e senha de 12 caracteres ou mais; uma segunda conta é recusada com mensagem neutra (RF-01, CB-01).
  - [ ] O estudo só abre depois do TOTP confirmado: sem 2FA, o app leva à configuração com QR code, chave manual e códigos de recuperação (RF-02).
  - [ ] O login pede e-mail, senha e código TOTP, abre a sessão e mostra a mesma mensagem para qualquer credencial errada (RF-03).
  - [ ] A data-alvo com o nome da prova pode ser definida, mudada, removida e pulada (RF-09, CT-08).
  - [ ] O fluxo inteiro de primeiro acesso funciona no navegador, de `/` ao cadastro, ao TOTP, à data-alvo e a Hoje.
  - [ ] As telas mostram os estados carregando e erro, e cada formulário vazio explica o que preencher, a 360 e a 1280 px, nos dois temas e sem violação de axe.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-05, TASK-06
