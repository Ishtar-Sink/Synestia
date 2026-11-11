### Baseline

- `git ls-files -- docs/estudos docs/kt README.md LICENSE | sort`
- `ssh -T server 'curl -sk -o /dev/null -w "%{http_code}\n" https://nebula.local/api/health'`

### Verificação

```bash
# evidência: caddy-validate.txt
ssh -T server 'caddy validate --config /opt/homebrew/etc/Caddyfile 2>&1 | tail -1'
# evidência: synestia-local-healthz.txt
ssh -T server 'curl -sS localhost:2019/pki/ca/local | python3 -c "import json,sys; open(\"/tmp/caddy-root.crt\",\"w\").write(json.load(sys.stdin)[\"root_certificate\"])" && curl -sS --resolve synestia.local:443:127.0.0.1 --cacert /tmp/caddy-root.crt https://synestia.local/healthz'
# evidência: synestia-local-headers.txt
ssh -T server 'curl -sS localhost:2019/pki/ca/local | python3 -c "import json,sys; open(\"/tmp/caddy-root.crt\",\"w\").write(json.load(sys.stdin)[\"root_certificate\"])" && curl -sSI --resolve synestia.local:443:127.0.0.1 --cacert /tmp/caddy-root.crt https://synestia.local/ | grep -iE "^(HTTP/|strict-transport-security|content-security-policy|x-content-type-options|referrer-policy)"'
# evidência: synestia-containers.txt
ssh -T server 'cd ~/apps/synestia && docker compose ps --format "{{.Service}} {{.State}}" && docker compose exec -T app id -u'
ssh -T server 'curl -sk -o /dev/null -w "%{http_code}\n" https://nebula.local/api/health'
```

### Evidências

- `caddy-validate.txt` (automática, da verificação)
  - Título: Caddyfile válido com o bloco do Synestia
  - Prova: o Caddy aceita a configuração com `synestia.local` e `tls internal` ao lado do `nebula.local` (decisão 15 da spec).
  - Trecho: `Valid configuration`.
  - Falha: `Error: adapting config` ou qualquer linha com `Error`.
  - Requer: `docs/implantacao/servidor-pessoal.md`
- `synestia-local-healthz.txt` (automática, da verificação)
  - Título: synestia.local responde com TLS da CA interna
  - Prova: o Synestia responde em `https://synestia.local` com certificado da CA interna do Caddy, sem `-k`, e o banco está no ar (CA-01, RNF-11).
  - Trecho: `{"status":"ok","database":"ok"}`.
  - Falha: `curl: (60) SSL certificate problem`, `curl: (7)`, `502 Bad Gateway` ou `"database_unavailable"`.
  - Requer: `docs/implantacao/servidor-pessoal.md`
- `synestia-local-headers.txt` (automática, da verificação)
  - Título: Cabeçalhos de segurança atrás do Caddy
  - Prova: atrás do proxy, a página sai com HSTS, CSP, `nosniff` e `Referrer-Policy` (RNF-09, [project/security-15]).
  - Trecho: `HTTP/2 200` e as linhas `strict-transport-security: max-age=31536000`, `content-security-policy: default-src 'self'; ...`, `x-content-type-options: nosniff` e `referrer-policy: no-referrer`.
  - Falha: falta de `strict-transport-security` (o `SYNESTIA_PUBLIC_URL` não está em `https`) ou `HTTP/2 502`.
  - Requer: `docs/implantacao/servidor-pessoal.md`
- `synestia-containers.txt` (automática, da verificação)
  - Título: App e banco no ar no servidor, sem root
  - Prova: os dois serviços do compose rodam no Colima e o app roda com o usuário `10001` (RNF-11, [project/self-hosting-02]).
  - Trecho: `app running`, `db running` e `10001`.
  - Falha: `no configuration file provided`, um serviço `exited` ou `0` no lugar de `10001`.
  - Requer: `docs/implantacao/servidor-pessoal.md`
- `synestia-local-navegador.png` (manual): print do navegador do computador de uso em `https://synestia.local`, com o cadeado de conexão segura e a tela do Synestia carregada.
  - Título: Synestia aberto no navegador do computador
  - Prova: o computador resolve `synestia.local`, confia no certificado e carrega o app (CA-01).
  - Trecho: a barra de endereço com `https://synestia.local`, sem aviso de certificado, e a tela de primeiro acesso ou de login.
  - Falha: "Não foi possível acessar", aviso "Sua conexão não é particular" ou página em branco.
