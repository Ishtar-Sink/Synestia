# Implantação do Synestia no servidor pessoal

Guia de implantação e manutenção do Synestia no servidor pessoal, atrás do Caddy em `https://synestia.local` com `tls internal`. Todos os comandos remotos usam o alias `ssh -T server`.

## Visão geral

O computador abre `https://synestia.local`. O Caddy do servidor (`192.168.2.17`) termina o TLS com `tls internal` e repassa para `127.0.0.1:8080`, onde o `docker-compose.yml` (no Colima) publica o app. O PostgreSQL fica só na rede do compose e não é publicado no servidor. O `nebula.local`, que já roda no mesmo Caddy, não pode mudar.

## Pré-requisitos

O Colima precisa estar rodando e iniciado com o login do servidor:

```bash
ssh -T server 'colima status'
ssh -T server 'brew services list | grep colima'
```

A segunda linha deve mostrar `started`. O Caddy usa o arquivo `/opt/homebrew/etc/Caddyfile`. O computador de uso já confia na CA interna do Caddy, como no `nebula.local`.

## Código no servidor

Na primeira vez:

```bash
ssh -T server 'git clone https://github.com/Ishtar-Sink/Synestia ~/apps/synestia'
```

Numa atualização:

```bash
ssh -T server 'git -C ~/apps/synestia pull'
```

O repositório é privado e o servidor não tem credencial do GitHub, então o `git clone` por HTTPS falha com `could not read Username`. Sem acesso ao remoto, envie do computador a versão commitada, sem as mudanças ainda não commitadas:

```bash
ssh -T server 'mkdir -p ~/apps/synestia'
git archive --format=tar HEAD | ssh -T server 'tar -x -C ~/apps/synestia'
```

O `tar` sobrescreve os arquivos do repositório e mantém o `.env` e a pasta `secrets/` do servidor. Para enviar também o que ainda não foi commitado, use o `rsync`, nunca com `--delete`:

```bash
rsync -az --exclude target --exclude node_modules --exclude .env --exclude secrets -e 'ssh -T' ./ server:~/apps/synestia/
```

## Configuração

```bash
ssh -T server 'cd ~/apps/synestia && cp .env.example .env'
```

Confira no `.env` do servidor:

- `SYNESTIA_PUBLIC_URL=https://synestia.local`
- `SYNESTIA_TRUSTED_PROXIES=172.30.0.1/32`, o gateway fixo da rede do compose, por onde o app enxerga o Caddy.
- O restante como no exemplo.

Crie a chave de criptografia, que nunca entra no repositório:

```bash
ssh -T server 'cd ~/apps/synestia && mkdir -p secrets && openssl rand -hex 32 > secrets/synestia_key && chmod 600 secrets/synestia_key'
```

Aviso: a chave fica fora do repositório e precisa de uma cópia guardada separadamente dos backups. Sem ela, nenhum backup é restaurado ([project/security-12]).

## Subida

A porta `127.0.0.1:8080` do servidor precisa estar livre para o compose publicar o app. Na primeira implantação, ela estava com o `local.exercito-api`, que foi parado e removido a pedido do usuário. Confira antes de subir:

```bash
ssh -T server 'lsof -nP -iTCP:8080 -sTCP:LISTEN || echo "8080 livre"'
```

```bash
ssh -T server 'cd ~/apps/synestia && docker compose up -d --build --wait'
ssh -T server 'curl -sS http://127.0.0.1:8080/healthz'
```

A resposta esperada é `{"status":"ok","database":"ok"}`. Com `restart: unless-stopped`, o app e o banco voltam junto com o Colima depois de um reboot.

## Caddy

Faça a cópia de segurança antes de editar:

```bash
ssh -T server 'cp /opt/homebrew/etc/Caddyfile /opt/homebrew/etc/Caddyfile.antes-synestia'
```

Acrescente o bloco abaixo ao lado do `nebula.local`, sem alterar o bloco dele:

```caddyfile
synestia.local {
	tls internal
	encode zstd gzip
	reverse_proxy 127.0.0.1:8080
}
```

Valide e recarregue:

```bash
ssh -T server 'caddy validate --config /opt/homebrew/etc/Caddyfile'
ssh -T server 'caddy reload --config /opt/homebrew/etc/Caddyfile'
```

Se a validação falhar, restaure a cópia `Caddyfile.antes-synestia` e recarregue.

## Nome `synestia.local` na rede

O `nebula.local` é resolvido de uma de duas formas: mDNS anunciado no servidor (um LaunchAgent com `dns-sd -P`) ou uma entrada no `hosts` do computador. Descubra qual vale:

```bash
ssh -T server 'ls ~/Library/LaunchAgents/; launchctl list | grep -v com.apple'
```

- Com LaunchAgent de `dns-sd -P` para o `nebula`: copie o arquivo para `~/Library/LaunchAgents/local.synestia-mdns.plist`, troque `nebula` por `synestia` e ative com `launchctl load -w ~/Library/LaunchAgents/local.synestia-mdns.plist`.
- Sem ele: acrescente `192.168.2.17 synestia.local` ao `hosts` do computador de uso, como está para o `nebula.local`.

Caso aplicado nesta instalação: **mDNS no servidor**. O servidor anuncia os nomes `.local` com LaunchAgents de `dns-sd -P` (`local.atria-mdns`, `local.flare-mdns`). O do Synestia é `~/Library/LaunchAgents/local.synestia-mdns.plist`, copiado do `local.atria-mdns.plist` com `Atria` e `atria.local` trocados por `Synestia` e `synestia.local`. Ele anuncia `synestia.local` em `192.168.2.17:443` e grava os logs em `~/logs/synestia-mdns.{log,err}`. O computador de uso com Windows não resolveu o nome pelo mDNS e já tinha os outros nomes no `hosts`, então ganhou também `synestia.local` na linha do `192.168.2.17` em `C:\Windows\System32\drivers\etc\hosts`, editado como administrador, seguido de `ipconfig /flushdns`.

Com VPN ligada no computador, a resolução `.local` pode falhar. Confira com:

```bash
ping -c 1 synestia.local
```

A resposta deve vir de `192.168.2.17`.

## Conferência

No servidor, com a raiz da CA interna e sem `-k`. O Caddy roda como root, então a CA que vale é a dele, não a de `~/Library/Application Support/Caddy` do usuário `server`, que é de uma instalação antiga. A raiz atual vem da API de administração do Caddy (`localhost:2019`), gravada num arquivo temporário:

```bash
ssh -T server 'curl -sS localhost:2019/pki/ca/local | python3 -c "import json,sys; open(\"/tmp/caddy-root.crt\",\"w\").write(json.load(sys.stdin)[\"root_certificate\"])" && curl -sS --resolve synestia.local:443:127.0.0.1 --cacert /tmp/caddy-root.crt https://synestia.local/healthz'
```

No navegador do computador, abra `https://synestia.local`: numa instância nova, a tela é a do primeiro acesso, que cria a conta de administração.

## Backup semanal

```bash
ssh -T server 'cd ~/apps/synestia && docker compose exec -T app mkdir -p /var/lib/synestia/backups'
ssh -T server 'cd ~/apps/synestia && docker compose exec -T app synestia-server backup --out /var/lib/synestia/backups/synestia-$(date +%F).synbak'
ssh -T server 'cd ~/apps/synestia && mkdir -p ~/backups/synestia && docker compose cp app:/var/lib/synestia/backups/synestia-<data>.synbak ~/backups/synestia/'
```

Troque `<data>` pela data do arquivo gerado (`AAAA-MM-DD`). O aviso aparece nas Configurações depois de 7 dias sem backup.

## Restauração

```bash
ssh -T server 'cd ~/apps/synestia && docker compose stop app'
ssh -T server 'cd ~/apps/synestia && docker compose run --rm -v ~/backups/synestia:/restore:ro app restore --from /restore/<arquivo>.synbak'
ssh -T server 'cd ~/apps/synestia && docker compose start app'
```

Faça um backup novo logo depois, porque o estado do backup volta ao que estava no arquivo restaurado. A restauração exige a mesma chave `secrets/synestia_key` da época do backup.

## Atualização

```bash
ssh -T server 'cd ~/apps/synestia && docker compose exec -T app synestia-server backup --out /var/lib/synestia/backups/synestia-$(date +%F).synbak'
ssh -T server 'git -C ~/apps/synestia pull'
ssh -T server 'cd ~/apps/synestia && docker compose up -d --build --wait'
```

As migrações rodam sozinhas na subida ([project/self-hosting-03]).

## Diagnóstico

```bash
ssh -T server 'cd ~/apps/synestia && docker compose ps'
ssh -T server 'cd ~/apps/synestia && docker compose logs --tail 100 app'
ssh -T server 'caddy validate --config /opt/homebrew/etc/Caddyfile'
ssh -T server 'curl -sk https://nebula.local/api/health'
```

O último comando confere que o `nebula.local` segue respondendo; ele não pode mudar com a implantação do Synestia.
