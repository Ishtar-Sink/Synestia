<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** A feature `apps/web/src/features/catalog/` entrega Estudar (`/study`, que troca o `UpcomingScreen` da TASK-05) e o tópico (`/topics/$topicId`), dentro do shell, sobre `GET /api/v1/themes` e `GET /api/v1/topics/{id}` da TASK-10. A faixa de domínio vem pronta do servidor, que aplica a RN-10; o app só a mostra, com o nome escrito e três pontos, como a fn `mastery` do protótipo. Cada tela usa o `ScreenState` da TASK-05 para vazio, carregando e erro (RF-68), e os textos ficam no namespace `catalog`.

**Decisões:**
- **Faixa calculada no servidor**, não no cliente: a regra depende de estabilidade FSRS de todos os cartões e do caderno aberto, dados que o cliente não tem inteiros. O CT-16 é coberto em duas partes: a transição pela regra, nos testes de domínio da TASK-10, e a exibição de cada faixa, aqui.
- **Nome da faixa sempre escrito**, com os pontos `aria-hidden` e o nome acessível "Domínio: Firme": a cor não é o único sinal ([project/frontend-07]), e nenhum tom de `danger` (RN-14). Sem número nem porcentagem, pela decisão 12 da spec (faixas em vez de 0 a 5).
- **`FocusCardLink` com `router.history.push`** para a lição e a questão: as rotas `/lessons/$lessonId` (TASK-16) e `/questions/$questionId` (TASK-19) são criadas na mesma onda 5, e o `Link` tipado do TanStack não compilaria antes delas. Descartado registrar essas rotas aqui, o que duplicaria o trabalho das TASK-16 e TASK-19 em `routes.tsx`. Os caminhos seguem os da API (`/lessons/{id}`, `/questions/{id}`).
- **"Praticar" abre a primeira questão do tópico**; a sequência entre questões fica com a tela da questão (TASK-19).
- **`loader` com `ensureQueryData`** no tópico, para começar a busca na navegação, sem relançar o erro: o `ScreenState` mostra a falha com nova tentativa, e o 404 vira um estado vazio com volta para Estudar.
- **Estado vazio de Estudar leva a `/import`** (TASK-09, onda 4, já concluída quando esta roda), o caminho do primeiro conteúdo depois do primeiro acesso.

**Riscos.** Os valores do enum da faixa e os nomes dos campos (estado da lição, passo atual, contagens) vêm do `schema.d.ts` gerado da TASK-10; o mapa `Record<MasteryBandValue, ...>` e as fixtures com `satisfies` fazem o typecheck acusar qualquer diferença. Até as TASK-16 e TASK-19 terminarem, os links de lição e questão levam à página "não encontrada" do roteador.

**Referências da spec.** RF-27, RF-28, CT-16, RN-10, RN-11, RN-14, RF-68; decisão 12 do "Registro de decisões"; "Contratos e interfaces" (`GET /api/v1/themes`, `GET /api/v1/topics/{id}`); CA-08.

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts` e `apps/web/src/app/api/schema.d.ts` também são alterados pelas TASK-16, TASK-19, TASK-21, TASK-22, TASK-24 e TASK-25, na mesma onda 5: o Coordenador sequencia as edições desses três arquivos.
