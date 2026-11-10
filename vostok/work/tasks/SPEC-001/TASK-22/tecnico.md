<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Feature `apps/web/src/features/today/`, na `todayRoute` (`/`) dentro do `AppLayout` (TASK-05). A missão vem de `GET /api/v1/daily-mission?variant=full|short` e a troca de `POST /api/v1/daily-mission/items/{id}/swap` (TASK-10), que já montam os itens, a estimativa de tempo pela média do usuário com os padrões da decisão 13 (lição 12 min, questão 3 min, cartão 45 s) e a sessão em andamento (`resume`). A data-alvo, o nome da prova e o fuso vêm de `GET /api/v1/account` (TASK-06). A tela só apresenta: a contagem usa o `Countdown` da Vega 0.3.0 (KT-002), com o `today` calculado no fuso da conta (RN-12).

**Decisões:**
- **Contagem escondida com a data passada** (CB-12), em vez do "Já passou" padrão do `Countdown`: a spec manda a contagem sumir. No dia da prova fica o "É hoje" da Vega.
- **`today` no cliente, pelo fuso da conta**, com `Intl.DateTimeFormat('en-CA')`, porque o `Countdown` não lê o relógio; o fuso do navegador foi descartado porque o dia de estudo é o do usuário (RN-12), e o servidor continua dono do dia da missão (TASK-10).
- **Títulos dos itens lidos do catálogo** (`GET /api/v1/lessons/{id}` e `GET /api/v1/topics/{id}`), porque o item da TASK-10 traz só os ids. As consultas ficam no cache do TanStack Query e servem às telas de lição e tópico depois. Pedir o título no DTO da missão foi descartado: mudaria o contrato de outra tarefa da onda anterior.
- **Versão curta como parâmetro de busca `variant`** da rota, para sobreviver a recarregar a página, e enviada à API. Guardar no navegador foi descartado: a escolha vale só para aquela visita.
- **Troca grava a missão devolvida no cache** (`setQueryData`), sem nova consulta; a recusa `mission_item_not_swappable` vira um aviso `info`, sem tom de erro. A revisão não tem "Trocar", porque a TASK-10 recusa a troca dela.
- **Destinos dos itens fixados em `mission-item-href.ts`:** `/review/session` (TASK-21), `/lessons/{id}` (TASK-16) e `/questions/{id}` (TASK-19, a primeira questão do item). A TASK-22 não depende dessas telas, então usa caminhos e não rotas tipadas.
- **Fora desta tarefa:** o link "Defina a data" do protótipo (a tela `/target-date` é da TASK-07, que não é dependência) e os atalhos de redação e caderno.

**Riscos.** Os nomes exatos dos campos da missão (`items`, `kind`, `estimated_seconds`, `done`, `resume`) são os do `schema.d.ts` gerado da TASK-10; a adaptação fica em `use-daily-mission.ts` e `mission-item-href.ts`. O CT-14 se completa com a TASK-16 abrindo a lição no passo salvo.

**Referências da spec.** RF-21 a RF-26, RN-11, RN-12, CB-12, FA-01, FA-03, FA-05, CT-08, CT-14, CT-15, CA-07, decisão 13; ESTUDO-002, "Hoje"; KT-002.

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts` e `apps/web/src/app/api/schema.d.ts`, alterados também pelas outras tarefas de tela da onda 5 (TASK-15, TASK-16, TASK-19, TASK-21, TASK-24 e TASK-25): o Coordenador as executa em sequência nesses arquivos.
