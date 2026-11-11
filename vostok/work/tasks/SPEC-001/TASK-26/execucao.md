### Ler

- `vostok/work/specs/refined/SPEC-001-mvp-pessoal-do-synestia-para-a-prova-de-06-12.md` (variáveis de ambiente e "Implantação no servidor pessoal" em "Contratos e interfaces", "Premissas e dependências", RNF-11, RNF-17, CA-01, decisão 15 do registro)
- `/home/victor/.claude/skills/server/SKILL.md` (Conectar, Docker, Nebula, Transferir arquivos e Cuidados)
- `vostok/rules/project/self-hosting.md`
- `vostok/rules/project/security.md` (security-12, security-15)
- `vostok/rules/project/language.md`
- `Dockerfile`
- `docker-compose.yml`
- `.env.example`
- `apps/server/src/main.rs`

### Mudar

- `docs/implantacao/servidor-pessoal.md` (criar): guia, em pt-br, de implantação e manutenção do Synestia no servidor pessoal, atrás do Caddy em `https://synestia.local` com `tls internal`.

### Passos

1. `docs/implantacao/servidor-pessoal.md` (criar): escreva o guia com estas seções, na ordem, cada comando num bloco `bash` e cada comando remoto no formato `ssh -T server '...'` da skill `server`:
   - **Visão geral:** o computador abre `https://synestia.local`; o Caddy do servidor (`192.168.2.17`) termina o TLS com `tls internal` e repassa para `127.0.0.1:8080`, onde o `docker-compose.yml` (no Colima) publica o app; o PostgreSQL fica só na rede do compose.
   - **Pré-requisitos:** `colima status` rodando e `brew services list | grep colima` com `started`; Caddy com `/opt/homebrew/etc/Caddyfile`; o computador já confia na CA interna do Caddy, como no `nebula.local`.
   - **Código no servidor:** `git clone https://github.com/Ishtar-Sink/Synestia ~/apps/synestia` (ou `git -C ~/apps/synestia pull` numa atualização); sem acesso ao remoto, `rsync -az --exclude target --exclude node_modules --exclude .env --exclude secrets -e 'ssh -T' ./ server:~/apps/synestia/`, nunca com `--delete`.
   - **Configuração:** `cp .env.example .env`, com `SYNESTIA_PUBLIC_URL=https://synestia.local`, `SYNESTIA_TRUSTED_PROXIES=172.30.0.1/32` (o gateway fixo da rede do compose, por onde o app vê o Caddy) e o resto como no exemplo; `mkdir -p secrets && openssl rand -hex 32 > secrets/synestia_key && chmod 600 secrets/synestia_key`; e o aviso de que a chave fica fora do repositório e precisa de cópia separada, porque sem ela nenhum backup é restaurado ([project/security-12]).
   - **Subida:** `docker compose up -d --build --wait` e `curl -sS http://127.0.0.1:8080/healthz`; `restart: unless-stopped` faz o app voltar com o Colima depois de um reboot.
   - **Caddy:** cópia de segurança com `cp /opt/homebrew/etc/Caddyfile /opt/homebrew/etc/Caddyfile.antes-synestia`, o bloco abaixo acrescentado ao lado do `nebula.local`, sem alterar o bloco dele, `caddy validate --config /opt/homebrew/etc/Caddyfile` e `caddy reload --config /opt/homebrew/etc/Caddyfile`:

     ```caddyfile
     synestia.local {
     	tls internal
     	encode zstd gzip
     	reverse_proxy 127.0.0.1:8080
     }
     ```
   - **Nome `synestia.local` na rede:** como o `nebula.local` é resolvido (mDNS anunciado no servidor ou entrada no `hosts` do computador) e o mesmo procedimento para o `synestia.local`; com VPN ligada no computador, a resolução `.local` pode falhar.
   - **Conferência:** no servidor, gravar a raiz da CA do Caddy, obtida da API de administração (`curl -sS localhost:2019/pki/ca/local`, campo `root_certificate`), em `/tmp/caddy-root.crt` e rodar `curl -sS --resolve synestia.local:443:127.0.0.1 --cacert /tmp/caddy-root.crt https://synestia.local/healthz`, porque o Caddy roda como root e a CA da home do usuário `server` é antiga, e abrir `https://synestia.local` no navegador do computador, que mostra o primeiro acesso numa instância nova.
   - **Backup semanal:** `docker compose exec -T app mkdir -p /var/lib/synestia/backups`, `docker compose exec -T app synestia-server backup --out /var/lib/synestia/backups/synestia-$(date +%F).synbak` e `docker compose cp app:/var/lib/synestia/backups/synestia-<data>.synbak ~/backups/synestia/`; o aviso aparece nas Configurações depois de 7 dias sem backup.
   - **Restauração:** `docker compose stop app`, `docker compose run --rm -v ~/backups/synestia:/restore:ro app restore --from /restore/<arquivo>.synbak`, `docker compose start app`, e um backup novo logo depois, porque o estado do backup volta ao que estava no arquivo restaurado.
   - **Atualização:** backup, `git pull`, `docker compose up -d --build --wait`; as migrações rodam sozinhas na subida ([project/self-hosting-03]).
   - **Diagnóstico:** `docker compose ps`, `docker compose logs --tail 100 app`, `caddy validate`, e a conferência do `nebula.local` com `curl -sk https://nebula.local/api/health`, que não pode mudar.
   Confira: o arquivo tem as onze seções e nenhum segredo (nenhuma chave, senha ou valor de `secrets/`).
2. No servidor, peça confirmação ao usuário antes de cada ação com efeito (clonar, criar arquivo, subir container, editar o Caddyfile), como manda a skill `server` em "Cuidados". Siga o guia do passo 1 até a seção "Subida". Confira: `ssh -T server 'cd ~/apps/synestia && docker compose ps --format "{{.Service}} {{.State}}"'` mostra `app running` e `db running`.
3. No servidor, siga a seção "Caddy" do guia. Confira: `ssh -T server 'caddy validate --config /opt/homebrew/etc/Caddyfile'` termina com `Valid configuration` e `ssh -T server 'curl -sk -o /dev/null -w "%{http_code}\n" https://nebula.local/api/health'` continua `200`.
4. No servidor, descubra como o `nebula.local` é resolvido com `ssh -T server 'ls ~/Library/LaunchAgents/; launchctl list | grep -v com.apple'`: se houver um LaunchAgent com `dns-sd -P` para o `nebula`, crie `~/Library/LaunchAgents/local.synestia-mdns.plist` copiando o dele e trocando `nebula` por `synestia`, e ative com `launchctl load -w`; se não houver, acrescente `192.168.2.17 synestia.local` ao `hosts` do computador de uso, como está para o `nebula.local`. Registre no guia qual dos dois casos vale. Confira: no computador, `ping -c 1 synestia.local` responde de `192.168.2.17`.
5. Rode a Verificação inteira e confira código de saída 0. Depois, com o computador de uso, abra `https://synestia.local` e tire o print da evidência manual.
