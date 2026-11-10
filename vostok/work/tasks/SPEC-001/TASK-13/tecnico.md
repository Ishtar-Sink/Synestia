<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Contexto delimitado `essays` em `apps/server/src/essays/`, nas quatro camadas ([project/architecture-10]), com a menor superfície que o RF-63 pede: um rascunho por conta e proposta, lido e gravado pelas duas rotas do contrato. A contagem de linhas, o esqueleto de 4 parágrafos e o salvamento a cada pausa (debounce) ficam no editor, na TASK-24.

**Decisões:**
- **Um rascunho por proposta, substituído a cada salvamento** (`UNIQUE (account_id, essay_prompt_id)` e upsert). Alternativa descartada: guardar versões a cada pausa, que encheria o banco de cópias quase iguais sem nenhum requisito que as use.
- **`GET` sem rascunho devolve `200` com texto vazio e `updated_at: null`**, em vez de `404`: o editor abre sempre do mesmo jeito, e o `404` fica só para a proposta inexistente (`essay_not_found`).
- **`words_per_line` de 10 a 12, padrão 11**, a faixa do RF-61, guardado com o rascunho para o contador da TASK-24 voltar com a escolha do usuário. O servidor não calcula as linhas: a estimativa é só de exibição (RF-61, CB-17) e não bloqueia o salvamento.
- **Limite de 20.000 caracteres** (`draft_too_long`), muito acima das 30 linhas de uma redação (cerca de 360 palavras), só para proteger o servidor de um corpo abusivo; validado no domínio e no banco (`CHECK`, [project/database-03]).
- **Última gravação vence**, sem controle de versão: num único usuário com um editor aberto, as gravações chegam em ordem; a TASK-24 só envia a próxima depois da resposta da anterior.
- **`sqlx::query_as` em tempo de execução**, como no restante do servidor, coberto pelos testes contra PostgreSQL real ([project/testing-02]).

**Riscos.**
- Dependência do nome da tabela de propostas e do serviço de catálogo da TASK-08 (proposta existe?); se a TASK-08 não expuser a consulta, a lacuna vai para ajuste dela.
- Dois editores abertos ao mesmo tempo sobrescrevem um ao outro; aceito na instância pessoal da fase 1.

**Referências da spec.** RF-63 (e RF-61, RF-62, CB-17 e CT-34 na TASK-24); "Contratos e interfaces" (`GET` e `PUT /api/v1/essays/{id}/draft`, `essays/<id>.yaml`); decisão 14 (contextos do backend).

**Arquivos em comum com a onda.** `apps/server/src/lib.rs` e `apps/server/src/http/router.rs`, alterados também pela TASK-10, pela TASK-11 e pela TASK-12 (onda 4) para registrar os contextos; o Coordenador executa as quatro em sequência nesses dois arquivos. A migração usa o prefixo reservado `2026111113`, sem colisão.
