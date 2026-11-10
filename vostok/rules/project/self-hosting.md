# Autohospedagem

Define o que garante que uma pessoa ou uma escola consiga hospedar e manter o Synestia sem conhecer o sistema por dentro.

[project/self-hosting-01]: Requisitos modestos: roda numa VPS barata, num computador velho da escola ou num Raspberry Pi.
[project/self-hosting-02]: Imagem Docker oficial, que roda sem root, e um `docker-compose.yml` de referência com o app e o PostgreSQL.
[project/self-hosting-03]: Migrações aplicadas automaticamente na subida do servidor; atualizar a versão nunca perde dados.
[project/self-hosting-04]: Backup e restauração com um comando, cobrindo o banco e os arquivos, e um aviso visível no painel de administração quando o último backup estiver velho.
[project/self-hosting-05]: Toda configuração por variáveis `SYNESTIA_`, com padrões seguros e documentados, e um `.env.example` no repositório.
[project/self-hosting-06]: Funciona atrás de proxy reverso com TLS terminado fora; cabeçalhos `X-Forwarded-*` só são aceitos de proxies configurados.
[project/self-hosting-07]: Endpoint `/healthz` e logs estruturados em JSON, com nível configurável.
