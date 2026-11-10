<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Um guia em `docs/implantacao/servidor-pessoal.md` e a execução dele no servidor pessoal (`server`, `192.168.2.17`, macOS com Colima), seguindo a skill `server`. O `docker-compose.yml` da TASK-04 sobe o app e o PostgreSQL no Colima, com a porta `8080` publicada só no loopback; o Caddy do host, que já serve o `nebula.local`, ganha o bloco `synestia.local` com `tls internal` e `reverse_proxy 127.0.0.1:8080`, como pede o contrato da spec. Nenhum código muda nesta tarefa.

**Decisões:**
- **Docker pelo `docker-compose.yml`, não LaunchAgent**: o app é uma imagem com o PostgreSQL ao lado; o `restart: unless-stopped` do compose e o Colima em `brew services` cobrem o reboot, como a skill descreve. O LaunchAgent do Nebula serve a um processo Node fora de container.
- **Caddy no host, só o bloco novo**: cópia de segurança do Caddyfile, `caddy validate` antes de `caddy reload`, e conferência do `nebula.local` no baseline e na verificação, para provar que nada dele mudou.
- **`SYNESTIA_TRUSTED_PROXIES=172.30.0.1/32`**: o app, no container, vê o Caddy pelo gateway da sub-rede fixa definida no compose da TASK-04, e só desse endereço aceita `X-Forwarded-*` ([project/self-hosting-06]). O `127.0.0.1/32` do `.env.example` serve à execução fora de container.
- **Resolução do nome igual à do `nebula.local`**: a skill diz que o `nebula.local` depende de mDNS, sem dizer como é anunciado; o passo 4 descobre (LaunchAgent com `dns-sd -P` ou `hosts` do computador) e replica, e o guia registra o caso real.
- **Conferência sem `-k`**: os comandos usam `--cacert` com a raiz da CA interna do Caddy e `--resolve` para o loopback, provando a cadeia de certificado sem depender do mDNS dentro do próprio servidor.
- **Backups fora do volume**: o guia copia cada `.synbak` para `~/backups/synestia/` com `docker compose cp`, porque um backup dentro do volume do próprio app se perde junto com ele; a chave de `secrets/` tem cópia separada.

**Riscos.** O caminho da CA interna (`~/Library/Application Support/Caddy/pki/...`) vale para o Caddy rodando como o usuário `server` em `brew services`; se ele rodar como root, o caminho muda para o `HOME` do root, e o passo de conferência aponta o caminho certo. O build da imagem Rust no Colima (6 GB de RAM) pode ser lento na primeira vez. Toda ação no servidor tem efeito real e pede confirmação ao usuário, como manda a skill. A evidência do navegador é manual, porque depende do computador de uso confiar na CA interna.

**Referências da spec.** "Contratos e interfaces" (implantação com o Caddy em `/opt/homebrew/etc/Caddyfile`, variáveis de ambiente), "Componentes afetados" (`docs/implantacao/servidor-pessoal.md`), "Premissas e dependências" (servidor pessoal, Colima, CA interna confiável), "Riscos" (CA interna no navegador), Fluxo principal passo 1 e passo 11, RNF-11, RNF-17, CA-01 e decisão 15 do registro.

**Arquivos em comum com a onda.** Nenhum: o guia é o único arquivo, e as outras tarefas da onda 3 não tocam em `docs/implantacao/`. A tarefa fecha depois da TASK-25, para a conferência final ser feita com a plataforma completa.
