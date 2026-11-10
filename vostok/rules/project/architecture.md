# Arquitetura

Define a organização do código, os limites entre os módulos e as premissas estruturais do Synestia.

[project/architecture-01]: Monorepo com pnpm workspaces e Cargo workspace: `apps/server` (Rust), `apps/web` (React, PWA) e `packages/` (schema do pacote de conteúdo e contratos).
[project/architecture-02]: O servidor compila num binário único que entrega o frontend já compilado: um único processo além do PostgreSQL.
[project/architecture-03]: Núcleo opinativo: chat e mensagens, videoconferência, SCORM e LTI, calendário próprio, sistema de plugins e notas ponderadas complexas ficam fora do escopo; qualquer um deles só entra com uma decisão registrada na memória.
[project/architecture-04]: Instância pessoal e instância escolar são o mesmo build; o modo muda só pela configuração.
[project/architecture-05]: O conteúdo pertence à turma ou à instância, nunca à conta de quem o publicou.
[project/architecture-06]: Offline-first: o app estuda e responde sem conexão, com banco local no navegador (IndexedDB), e sincroniza depois; a revisão espaçada roda no cliente.
[project/architecture-07]: A plataforma funciona inteira sem IA; sem chave de API, só os recursos de IA ficam ocultos e nenhum outro recurso some.
[project/architecture-08]: Nenhum serviço externo obrigatório (SaaS, CDN, telemetria): tudo funciona numa rede interna sem internet.
[project/architecture-09]: Componentes e tema vêm da Vega (`@ishtar-sink/vega`); nenhum app redeclara cor, raio, espaço, fonte ou movimento, e o white label sobrescreve só a camada de marca pela API de tema da Vega.
[project/architecture-10]: Backend em DDD: cada área do produto é um contexto delimitado com as camadas `domain`, `application`, `infrastructure` e `interface`; a camada `domain` não depende de framework, banco nem HTTP, e um contexto fala com outro só por serviço de aplicação ou evento de domínio.
