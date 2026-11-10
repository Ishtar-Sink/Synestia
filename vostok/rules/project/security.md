# Segurança

Define as proteções obrigatórias de uma plataforma que guarda dados pessoais, inclusive de menores, e é exposta a outras pessoas.

[project/security-01]: Toda instância tem cadastro com conta local, nunca num serviço da organização; na instância pessoal, o primeiro acesso cria a conta de administração.
[project/security-02]: Senhas com hash Argon2id.
[project/security-03]: Sessão em cookie `HttpOnly`, `Secure` e `SameSite`, sem token de sessão em `localStorage`; toda requisição que altera dados é protegida contra CSRF.
[project/security-04]: 2FA por TOTP opcional para todos e obrigatório para administração e coordenação.
[project/security-05]: Limite de tentativas com bloqueio progressivo no login, no cadastro e na recuperação de senha.
[project/security-06]: Convite e token de recuperação de senha são de uso único, expiram rápido e são guardados só como hash; a resposta é a mesma exista ou não a conta.
[project/security-07]: Sessões expiram por inatividade, e cada pessoa vê e encerra as próprias sessões.
[project/security-08]: A autorização é feita no servidor, dentro da própria query, por papel e por turma; um professor nunca vê outra turma.
[project/security-09]: Toda entrada é validada na borda, com tipo e limites; queries só parametrizadas.
[project/security-10]: Mídia de pacote e uploads: tipo checado pelo conteúdo, limite de tamanho, nome gerado pelo servidor e arquivo servido com `nosniff` e `Content-Disposition`; Markdown sanitizado ao renderizar.
[project/security-11]: Dados sensíveis e chaves de API criptografados em repouso, com a chave de criptografia guardada fora do banco.
[project/security-12]: Segredos e chaves de API só por variável de ambiente ou arquivo, nunca no repositório, no log ou no cliente.
[project/security-13]: Antes de enviar qualquer conteúdo a um provedor de IA, a interface diz o que será enviado.
[project/security-14]: Logs sem conteúdo pessoal, só ids; um log de auditoria registra o acesso a dados de alunos e as ações administrativas.
[project/security-15]: Cabeçalhos de segurança: CSP sem inline, `frame-ancestors 'none'`, `Referrer-Policy`, `X-Content-Type-Options: nosniff` e HSTS quando houver TLS.
[project/security-16]: `cargo deny` e `pnpm audit` na CI, sem vulnerabilidade alta ou crítica.
[project/security-17]: Aparelho compartilhado: ao sair ou trocar de usuário, os dados offline de uma pessoa são apagados do aparelho e não ficam acessíveis à próxima.
[project/security-18]: Sem telemetria.
