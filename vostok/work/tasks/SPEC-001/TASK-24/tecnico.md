<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Feature `apps/web/src/features/essay/`, com a lista de propostas (`/essays`, no `AppLayout`) e o editor em modo foco (`/essays/$essayId`), sobre `GET`/`PUT /api/v1/essays/{id}/draft` da TASK-13 e duas rotas novas de leitura no contexto `essays`: `GET /api/v1/essays` e `GET /api/v1/essays/{id}`. A estimativa de linhas e o salvamento a cada pausa são funções e um hook puros, testados com relógio falso ([project/testing-05]).

**Decisões:**
- **Rotas novas das propostas, nesta tarefa:** a spec só tem o rascunho, e o editor precisa do texto da proposta e dos limites de linhas (RF-61, `essays/<id>.yaml`). As rotas ficam no contexto `essays` e leem o catálogo por funções públicas novas em `content::application::catalog` ([project/architecture-10]). Alternativa descartada: pôr a proposta dentro do `DraftResponse` da TASK-13, o que mudaria um contrato já gravado e não daria a lista.
- **Linhas = `ceil(palavras / palavras por linha)`**, como o `function essayLines` do protótipo; 220 palavras a 11 dão 20 (CT-34). Padrão de 11 palavras por linha, o mesmo `DEFAULT_WORDS_PER_LINE` da TASK-13, e a escolha é salva junto do rascunho.
- **Pausa de 1,5 s**, com salvamento imediato ao sair do campo, pela ação fixa e ao sair da tela. Salvar a cada tecla foi descartado: muitas requisições sem ganho; uma pausa maior arrisca perder texto ao fechar a aba.
- **Aviso de limite no contador, sem `error`:** o `error` do `TextAreaField` marca o campo como inválido, e a spec pede tom neutro sem bloquear (CB-17, [project/pedagogy-05]).
- **Estado do salvamento numa região `aria-live="polite"` própria**, fora do contador, que a Vega lê sem anunciar a cada tecla.
- **Esqueleto ligado só na visita**, sem preferência salva: é um apoio de momento, e salvar pediria um campo novo na conta.

**Riscos.** As rotas novas alteram `catalog.rs` e `catalog_repository.rs` da TASK-08 e `routes.rs` e `dto.rs` da TASK-13; a TASK-23 (onda 6) também acrescenta uma função ao catálogo, depois desta. O texto de 220 palavras das fixtures é autoral, sem tema de prova real (decisão 9).

**Referências da spec.** RF-61, RF-62, RF-63, CB-17, CT-34, CA-16, decisão 9; ESTUDO-002, "Redação (fase 1: só o editor)".

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts` e `apps/web/src/app/api/schema.d.ts`, alterados também pelas outras tarefas de tela da onda 5 (TASK-15, TASK-16, TASK-19, TASK-21, TASK-22 e TASK-25): o Coordenador as executa em sequência nesses arquivos.
