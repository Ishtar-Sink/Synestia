# TASK-06: Contexto de identidade

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 3
- **Dependências:** TASK-04

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Contexto de identidade
- **Tipo:** historia
- **Descrição:** Primeiro acesso, 2FA obrigatório, login, bloqueio progressivo, sessões, inatividade, data-alvo, exportação e exclusão dos dados.
- **Critérios de aceite:**
  - [ ] Numa instância sem contas, o primeiro acesso cria a conta de administração com nome, e-mail e senha, e uma segunda conta é recusada com `setup_already_done` (RF-01, CT-02, CB-01).
  - [ ] O estudo só abre depois da confirmação do TOTP: antes dela, as rotas protegidas respondem `totp_required` (RF-02, CT-01).
  - [ ] O login pede e-mail, senha e código TOTP, abre a sessão em cookie `HttpOnly`, `Secure` e `SameSite=Strict`, e recusa um código TOTP reutilizado (RF-03, CT-01).
  - [ ] Errar a senha várias vezes faz o tempo de espera crescer a cada tentativa, no login e no primeiro acesso, e a resposta é a mesma exista ou não a conta (RF-04, CT-03, CB-02).
  - [ ] A conta lista as próprias sessões, com a atual marcada, e encerrar uma sessão tira o acesso dela (RF-05, CT-04).
  - [ ] Passados 5 minutos sem requisições, a sessão expira e a próxima requisição pede login; com atividade, ela continua (RF-06, CT-05).
  - [ ] O usuário exporta os próprios dados em JSON e em CSV, com a conta e todas as tabelas de estudo ligadas a ela, sem senha nem segredo do 2FA (RF-07, CT-06).
  - [ ] A exclusão da conta apaga os dados pessoais e as sessões e mantém o histórico de estudo só anonimizado (RF-08, CT-07).
  - [ ] A data-alvo com o nome da prova é gravada, alterada e removida a qualquer momento (RF-09).
  - [ ] As rotas de identidade aparecem no OpenAPI, e o extrator `CurrentAccount` fica disponível aos outros contextos.
  - [ ] O código passa em `cargo fmt` e em `cargo clippy -- -D warnings`, sem `unwrap` nem `expect` fora dos testes e sem arquivo acima de 200 linhas.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-04
