### Concluída quando

- [x] Numa instância sem contas, o app leva ao primeiro acesso e cria a conta de administração com nome, e-mail e senha de 12 caracteres ou mais; uma segunda conta é recusada com mensagem neutra (RF-01, CB-01).

  > Como comprovar: em `onboarding-unit.txt`, `redirects to setup when the instance has no account`, `creates the admin account with name, email and password` e `shows setup_already_done with a link to sign in` passam; os prints `cadastro-360-claro.png` e `cadastro-erro-360-escuro.png` mostram o formulário e o aviso.

- [x] O estudo só abre depois do TOTP confirmado: sem 2FA, o app leva à configuração com QR code, chave manual e códigos de recuperação (RF-02).

  > Como comprovar: em `onboarding-unit.txt`, `redirects to TOTP setup without 2FA` e `confirms the code and shows the recovery codes` passam; os prints `totp-1280-claro.png` e `recuperacao-1280-escuro.png` mostram o QR code e os códigos.

- [x] O login pede e-mail, senha e código TOTP, abre a sessão e mostra a mesma mensagem para qualquer credencial errada (RF-03).

  > Como comprovar: em `onboarding-e2e.txt`, `signs in with email, password and TOTP code` passa com o menu mostrando "Victor"; o print `login-recusado-1280-claro.png` mostra "E-mail, senha ou código não conferem.".

- [x] A data-alvo com o nome da prova pode ser definida, mudada, removida e pulada (RF-09, CT-08).

  > Como comprovar: em `onboarding-unit.txt`, `saves the target date and the exam name`, `changes an existing date`, `removes the date` e `skips without a date during onboarding` passam; os prints `data-alvo-360-claro.png` e `data-alvo-edicao-1280-escuro.png` mostram as duas versões.

- [x] O fluxo inteiro de primeiro acesso funciona no navegador, de `/` ao cadastro, ao TOTP, à data-alvo e a Hoje.

  > Como comprovar: em `onboarding-e2e.txt`, `first access creates the account, configures TOTP and sets the target date` passa.

- [x] As telas mostram os estados carregando e erro, e cada formulário vazio explica o que preencher, a 360 e a 1280 px, nos dois temas e sem violação de axe.

  > Como comprovar: abrir `totp-carregando-360-claro.png` (esqueleto), `totp-falha-360-escuro.png` (erro com "Tentar de novo") e `cadastro-360-claro.png` (ajuda "Pelo menos 12 caracteres."); todos os 11 prints foram gravados, e o spec falha com violação de axe.
