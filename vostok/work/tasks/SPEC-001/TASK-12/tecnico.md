<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Contexto delimitado `exams` em `apps/server/src/exams/`, nas quatro camadas ([project/architecture-10]). O servidor é a fonte do tempo (decisão 17 da spec): grava o início e o prazo da tentativa e confere o prazo em toda chamada com o `Clock` injetado ([project/testing-05]). O cronômetro na tela, os avisos de 30, 10 e 5 minutos e a grade são da TASK-23; aqui ficam as regras e os dados.

**Decisões:**
- **Entrega automática "preguiçosa"**: a tentativa vencida é entregue na primeira chamada depois do prazo (abrir, salvar ou entregar), sempre com `submitted_at` igual ao prazo e `submission_kind: automatic`. Alternativa descartada: uma tarefa de fundo no `tokio` que varre as tentativas vencidas, que acrescentaria um agendador, não-determinismo nos testes e nenhum ganho visível, porque o resultado só é visto quando o usuário volta. O efeito para o usuário é o mesmo de CB-15 e RF-58.
- **Retomar pelo próprio `POST /api/v1/mock-exams/{id}/attempts`**: com uma tentativa aberta, o `POST` a devolve (`200`) com as respostas salvas e o tempo restante; se ela venceu, devolve a entrega automática com o resultado; o `POST` seguinte abre uma nova. Assim CB-15 se resolve sem uma rota nova fora do contrato da spec, e o cliente não precisa guardar o id da tentativa. Uma tentativa aberta em outro modo devolve `409 attempt_in_progress`.
- **Uma tentativa aberta por simulado**, garantida no banco por índice único parcial (`WHERE submitted_at IS NULL`) ([project/database-03]).
- **Gabarito, dicas e resolução nunca saem numa tentativa de prova aberta**: as questões da tentativa vêm do servidor, e não de `GET /api/v1/questions/{id}`, para o modo prova não depender do cliente esconder nada. No modo treino vêm as dicas e a resolução (RF-54); o gabarito só aparece no resultado, em `wrong_questions`, base para o "onde você travou?" da TASK-23 (RF-60).
- **`PUT` substitui a folha inteira** (`answers` e `marked`), como diz o contrato `{ answers, marked }`, e devolve `blank_count` e `marked_count`, que a TASK-23 usa na confirmação da entrega (RF-57) sem recontar no cliente.
- **Pontuação por área: `weighted_score = peso × acertos / total`**, com o total ponderado como soma. Ordem "o que melhorar primeiro" (RF-59): mais pontos ponderados perdidos primeiro (`peso × erros / total`), empate pela ordem alfabética da área. Alternativas descartadas: ordenar só pela porcentagem de acerto (ignora o peso, que o RF-59 pede mostrar justamente para priorizar) ou pela ordem do pacote (não aponta o que melhorar). Branco conta como erro; área sem peso no pacote pesa 1.
- **Resultado gravado na entrega** (`mock_exam_area_results`), e não recalculado: um pacote reimportado depois não muda o resultado de uma prova já feita; entregar de novo devolve o mesmo resultado.
- **Sem tolerância depois do prazo**: a resposta que chega depois do prazo é recusada com `attempt_expired` (código da spec). O cliente salva a cada resposta, então no máximo a última escolha antes do fim se perde; uma tolerância abriria espaço para responder fora do tempo.
- **`sqlx::query_as` em tempo de execução**, como no restante do servidor, coberto pelos testes contra PostgreSQL real ([project/testing-02]).

**Riscos.**
- O formato do simulado vem da TASK-02 (schema) e da TASK-08 (catálogo): a área de cada questão e os pesos (`area_weights`) precisam estar disponíveis pelo serviço de catálogo de `content`. Se a TASK-08 não expuser o simulado com a área por questão, a lacuna vai para ajuste dela, sem esta tarefa ler as tabelas de `content` por fora.
- O pacote de exemplo precisa ter um simulado com pelo menos duas áreas e uma duração; os testes leem tudo do pacote (RN-13) e não fixam números do IFRS.
- O CT-32 é comprovado em vídeo pela TASK-23 (cronômetro e avisos); aqui ele se comprova pela entrega automática com o relógio injetado.

**Referências da spec.** RF-53, RF-54, RF-57, RF-58, RF-59 (e RF-55, RF-56, RF-60 nas telas); RN-13; CB-15; CT-32 (e CT-30, CT-31, CT-33 na TASK-23); "Contratos e interfaces" (rotas de `mock-exams` e `mock-exam-attempts`, `attempt_expired`, `mock-exams/<id>.yaml`); decisões 7, 16 e 17.

**Arquivos em comum com a onda.** `apps/server/src/lib.rs` e `apps/server/src/http/router.rs`, alterados também pela TASK-10, pela TASK-11 e pela TASK-13 (onda 4) para registrar os contextos; o Coordenador executa as quatro em sequência nesses dois arquivos. As migrações usam o prefixo reservado `2026111112`, sem colisão.
