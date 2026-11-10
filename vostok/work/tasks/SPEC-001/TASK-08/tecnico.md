<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Contexto `content` em DDD ([project/architecture-10]). A importação é um pipeline em quatro etapas (`read`, `validate`, `media`, `store`): as três primeiras rodam em memória e coletam todos os problemas; só um pacote sem nenhum problema abre a transação, e a mídia sai da área provisória só depois do commit (RN-03, [project/content-package-03]). O mesmo JSON Schema da TASK-02 valida a importação e guia a skill de IA ([project/content-package-02]), compilado no binário por `include_str!`.

**Contrato para os outros contextos.** `content::application::catalog` (`list_themes`, `get_topic`, `get_lesson`, `get_question`, `answer_key`, `topic_cards`, `lessons_in_order`) é a porta de leitura do catálogo para `study`, `review`, `exams` e `essays`. As rotas de aluno que juntam catálogo e progresso (`GET /api/v1/themes` e `GET /api/v1/topics/{id}`, com a faixa de domínio e o estado das lições) ficam no contexto `study` (TASK-10), porque o `content` não conhece o progresso. Esta tarefa serve `GET /api/v1/lessons/{id}`, `GET /api/v1/questions/{id}` (sem o gabarito, que só a resposta revela) e `GET /api/v1/media/{id}`. `tests/content_fixtures/mod.rs` monta o pacote de exemplo para os testes dos outros contextos.

**Decisões:**
- **Validar tudo, depois gravar**, coletando todos os erros e não só o primeiro, para quem gera o pacote corrigir de uma vez (RF-11). As referências entre itens só são conferidas depois do schema, porque dependem de arquivos bem formados.
- **Relatório síncrono** na resposta do `POST`, com as etapas e o resultado de cada uma; o progresso do envio é mostrado pela TASK-09 pelo upload do navegador. Descartado: importação assíncrona com fila e consulta periódica, desnecessária para pacotes de até 50 MiB numa instância pessoal.
- **Erros com código estável** por item (`schema_violation`, `missing_reference`, `media_type_mismatch` e outros) e o `detail` técnico do validador; a TASK-09 traduz os códigos para o pt-br.
- **Duplicado pela chave `(package_id, version)` do manifesto**, recusado com 409 `package_duplicate` (inferência N, decisão 19). Descartado: sobrescrever.
- **Mídia checada pela assinatura** (`infer`), só WebP e AVIF, até 5 MiB, com nome UUID gerado pelo servidor e servida com `nosniff` ([project/security-10], RNF-10). O `.zip` tem limites de tamanho, de entradas e de caminhos contra zip bomb e path traversal.
- **Fonte, ano e licença do manifesto herdados pelo item** quando ele não traz os próprios, e a procedência sempre por item ([project/database-06]).
- **O gabarito fica fora de `GET /questions/{id}`**; `answer_key` é usado pelo `study` para corrigir a resposta.

**Dependências novas ([project/stack-11]).** `jsonschema` (validação pelo schema publicado, RF-10); `serde_yaml_ng` (YAML do pacote; descartados `serde_yaml`, arquivado, e `serde_yml`, sem manutenção confiável); `infer` (tipo da mídia pelo conteúdo, RNF-10); feature `multipart` do `axum` (upload). O `zip` que lê o pacote já foi acrescentado pela TASK-06 (exportação em CSV), com a mesma versão e a feature `deflate`.

**Riscos.**
- Os schemas de `packages/package-schema/schema/v1/` e as regras de referência de `check-references.ts` vêm da TASK-02; esta tarefa os compila no binário e repete as referências em Rust, sem redefinir o formato. Uma divergência entre as duas conferências de referência aparece no CT-09, que importa o mesmo pacote de exemplo que o validador da TASK-02 aceita. Se o schema mudar, a importação segue a nova versão no mesmo commit ([project/development-methodology-03]).
- Queries com `sqlx::query!` e a pasta `.sqlx/` versionada, criada pela TASK-06 para o `SQLX_OFFLINE`; o `cargo sqlx prepare --workspace` regera a pasta inteira, então quem roda por último na onda deixa os dados de todos os contextos.
- As mensagens do `jsonschema` são em inglês; por isso o contrato expõe o `code` e o app mostra o texto traduzido.

**Referências da spec.** RF-10 a RF-13, RN-03, RN-04, RN-15, CB-03 a CB-05, CT-09, CT-10, RNF-10; formato do pacote `.zip` e `provenance` em "Contratos e interfaces"; códigos `package_invalid` e `package_duplicate`; decisões 9 (pacote autoral em `fixtures/sample-package/`) e 19.

**Dependência da TASK-06.** As rotas usam o extrator `CurrentAccount` de `identity::interface::current_account` e os testes autenticam pelo `signed_in_client` de `tests/support/identity.rs`, ambos entregues pela TASK-06, que roda numa onda anterior.

**Arquivos em comum com a onda.** `apps/server/Cargo.toml`, `apps/server/src/lib.rs` e `apps/server/src/http/router.rs`, alterados também pela TASK-14 na mesma onda. O Coordenador executa esses trechos em sequência.
