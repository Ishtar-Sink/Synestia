### Concluída quando

- [x] Numa instância sem contas, o primeiro acesso cria a conta de administração com nome, e-mail e senha, e uma segunda conta é recusada com `setup_already_done` (RF-01, CT-02, CB-01).

  > Como comprovar: abrir `identity-integration.txt` e ver `setup_creates_admin_account_when_instance_is_empty` e `setup_rejects_second_account_with_setup_already_done` com `ok`.

- [x] O estudo só abre depois da confirmação do TOTP: antes dela, as rotas protegidas respondem `totp_required` (RF-02, CT-01).

  > Como comprovar: em `identity-integration.txt`, ver `study_routes_require_confirmed_totp` e `totp_confirmation_rejects_wrong_code` com `ok`.

- [x] O login pede e-mail, senha e código TOTP, abre a sessão em cookie `HttpOnly`, `Secure` e `SameSite=Strict`, e recusa um código TOTP reutilizado (RF-03, CT-01).

  > Como comprovar: em `identity-integration.txt`, ver `login_requires_password_and_totp` e `totp_code_cannot_be_reused` com `ok`; em `identity-unit.txt`, ver `session_cookie_is_httponly_secure_samesite_strict` com `ok`.

- [x] Errar a senha várias vezes faz o tempo de espera crescer a cada tentativa, no login e no primeiro acesso, e a resposta é a mesma exista ou não a conta (RF-04, CT-03, CB-02).

  > Como comprovar: em `identity-integration.txt`, ver `login_lockout_grows_with_each_failure`, `login_failure_message_is_the_same_for_unknown_email` e `setup_attempts_are_rate_limited` com `ok`; em `identity-unit.txt`, ver os três testes de `lockout` com `ok`.

- [x] A conta lista as próprias sessões, com a atual marcada, e encerrar uma sessão tira o acesso dela (RF-05, CT-04).

  > Como comprovar: em `identity-integration.txt`, ver `sessions_list_marks_current_session` e `revoked_session_loses_access` com `ok`.

- [x] Passados 5 minutos sem requisições, a sessão expira e a próxima requisição pede login; com atividade, ela continua (RF-06, CT-05).

  > Como comprovar: em `identity-integration.txt`, ver `idle_session_expires_after_five_minutes` e `activity_extends_idle_deadline` com `ok`.

- [x] O usuário exporta os próprios dados em JSON e em CSV, com a conta e todas as tabelas de estudo ligadas a ela, sem senha nem segredo do 2FA (RF-07, CT-06).

  > Como comprovar: em `identity-integration.txt`, ver `export_json_contains_account_and_study_sections` e `export_csv_is_zip_with_one_file_per_section` com `ok`.

- [x] A exclusão da conta apaga os dados pessoais e as sessões e mantém o histórico de estudo só anonimizado (RF-08, CT-07).

  > Como comprovar: em `identity-integration.txt`, ver `delete_account_anonymizes_and_keeps_study_rows` e `delete_account_requires_password_and_totp` com `ok`.

- [x] A data-alvo com o nome da prova é gravada, alterada e removida a qualquer momento (RF-09).

  > Como comprovar: em `identity-integration.txt`, ver `target_date_can_be_set_changed_and_removed` com `ok`.

- [x] As rotas de identidade aparecem no OpenAPI, e o extrator `CurrentAccount` fica disponível aos outros contextos.

  > Como comprovar: abrir `identity-openapi.txt` e ver as rotas `/api/v1/setup`, `/api/v1/sessions` e `/api/v1/account/...`; ver que o arquivo `apps/server/src/identity/interface/current_account.rs` existe com `CurrentAccount`.

- [x] O código passa em `cargo fmt` e em `cargo clippy -- -D warnings`, sem `unwrap` nem `expect` fora dos testes e sem arquivo acima de 200 linhas.

  > Como comprovar: rodar a Verificação e ver os dois primeiros comandos sem saída de erro; rodar `wc -l apps/server/src/identity/*/*.rs` e ver todos abaixo de 200.
