---
id: SPEC-001
title: "MVP pessoal do Synestia para a prova de 06/12"
status: planned
author: "Victor Batalha"
created_at: 2026-11-10T20:40:40Z
updated_at: 2026-11-10T23:38:53Z
tags: []
type: feature
source: "draft/SPEC-001-mvp-pessoal-do-synestia-para-a-prova-de-06-12.md"
refined_at: 2026-11-10T20:59:52Z
adjustments: 2
adjusted_at: 2026-11-10T22:52:12Z
content_hash: 4d18704e01afa6f9020d24750a97514c706b9ff80ee26129adb59eec20f7b52f
approved_at: 2026-11-10T22:52:12Z
approved_hash: 4d18704e01afa6f9020d24750a97514c706b9ff80ee26129adb59eec20f7b52f
status_history: 2026-11-10T22:52:12Z approved; 2026-11-10T23:38:53Z planned
---

# MVP pessoal do Synestia para a prova de 06/12 - Especificação Refinada

O núcleo web do Synestia numa instância pessoal: conta com 2FA, importação de pacote, lições em passos com a conta armada, questões com as três dicas, caderno de erros, revisão com FSRS, missão do dia, simulado cronometrado e editor de redação, usado pelo computador a partir do servidor pessoal. O PWA offline e a sincronização ficam para a SPEC-002.

## Objetivo

Um adulto que volta a estudar, com bloqueio em matemática elementar, precisa de uma plataforma de estudo em passos para a prova do IFRS em 06/12/2026, sem depender do chat do Claude Code. O resultado esperado é o núcleo de estudo (importar, estudar, revisar) usável até 18/11/2026 e o MVP completo por volta de 22/11/2026, rodando no servidor pessoal e usado pelo navegador do computador.

## Escopo

### Dentro do escopo

- Monorepo com `apps/server` (Rust), `apps/web` (React) e `packages/package-schema`, com CI.
- Instância pessoal: primeiro acesso, conta de administração com 2FA obrigatório, sessões, bloqueio progressivo, exportação e exclusão dos próprios dados.
- Data-alvo opcional com o nome da prova.
- Importação de pacote `.zip` validado pelo schema, com o relatório de erros, e o schema publicado com a primeira skill de IA.
- Navegação (`AppShell` da Vega), menu da conta e modo foco.
- Hoje: contagem regressiva, missão do dia (completa e curta) e continuar de onde parou.
- Estudar: temas, tópicos e domínio em faixas.
- Lição em passos com os 8 tipos de bloco.
- Motor da conta armada (divisão, multiplicação, soma e subtração, com vírgula e zero intermediário), usado nas lições e na tela "Treinar contas".
- Fórmulas com KaTeX.
- Questão com a escada de três dicas, a resolução linha por linha e "onde você travou".
- Caderno de erros com os cinco motivos e a volta em 1, 3 e 7 dias.
- Revisão de cartões com `ts-fsrs`, limitada pela data-alvo, com log imutável.
- Simulado em modo prova e em modo treino, com cronômetro, grade de questões e resultado por área.
- Editor de redação com contador de linhas e esqueleto de 4 parágrafos.
- Configurações: tamanho do texto, tema, bloqueio por inatividade e administração (importar pacote, aviso de backup velho).
- Backup e restauração com um comando.
- Imagem Docker, `docker-compose.yml`, `.env.example` e o guia de implantação no servidor pessoal atrás do Caddy, em `https://synestia.local`.

### Fora do escopo

- PWA instalável, estudo offline, IndexedDB, service worker, sincronização e indicador de conexão: ficam na SPEC-002.
- Uso no celular na fase 1. O layout continua funcional a partir de 360 px, pela regra [project/frontend-01], mas não é testado num aparelho.
- Trocar de usuário, porque a instância pessoal tem um usuário só.
- Modo escolar: turmas, papéis, convites, avaliações, notas de prova em papel e acompanhamento.
- Fórum.
- Correção de redação, humana ou por IA.
- Exportação de pacotes de conteúdo, GIFT, Aiken, Moodle XML e CSV de cartões.
- IA por dentro da plataforma.
- White label pelo backoffice.
- O conteúdo do pacote do vestibular, que é produzido à parte.
- Mudar o código da Vega: o pedido vai pelo KT-002.

## Requisitos funcionais

| ID | Requisito |
|---|---|
| RF-01 | O sistema deve, numa instância sem contas, levar ao primeiro acesso e criar a conta de administração com nome, e-mail e senha. |
| RF-02 | O sistema deve exigir a configuração do 2FA por TOTP da conta de administração antes de liberar o estudo. |
| RF-03 | O sistema deve autenticar com e-mail, senha e código TOTP, abrindo uma sessão em cookie. |
| RF-04 | O sistema deve aplicar bloqueio progressivo às tentativas de login, de cadastro e de recuperação de senha. |
| RF-05 | O sistema deve listar as sessões ativas da conta e permitir encerrar cada uma. |
| RF-06 | O sistema deve encerrar a sessão depois do tempo de inatividade configurado, com 5 minutos por padrão. |
| RF-07 | O sistema deve permitir que o usuário exporte os próprios dados em JSON e em CSV. |
| RF-08 | O sistema deve permitir que o usuário exclua a própria conta, anonimizando o histórico de estudo. |
| RF-09 | O sistema deve guardar uma data-alvo opcional com o nome da prova, editável a qualquer momento. |
| RF-10 | O sistema deve importar um pacote `.zip` só depois de validar o pacote inteiro contra o schema. |
| RF-11 | O sistema deve recusar o pacote inteiro quando houver qualquer item inválido, com a lista de erros, cada um com o caminho do item e o motivo. |
| RF-12 | O sistema deve mostrar o progresso da importação por etapa e, no fim, o resumo de temas, tópicos, lições, questões, cartões, propostas e simulados. |
| RF-13 | O sistema deve guardar em cada item importado a fonte, o ano, a licença e a procedência. |
| RF-14 | O repositório deve publicar o schema versionado do pacote em `packages/package-schema`. |
| RF-15 | O repositório deve publicar uma skill de IA que descreve o schema e gera pacotes válidos. |
| RF-16 | O `AppShell` deve mostrar Hoje, Estudar, Revisar e Simulados na `BottomNav` abaixo de 720 px e na `Sidebar` a partir de 720 px. |
| RF-17 | O menu da conta deve abrir, pela foto e pelo nome, as opções Configurações, Alternar tema e Sair. |
| RF-18 | O sistema deve abrir lição, questão, revisão, simulado e redação em modo foco, com o `FocusHeader` e a ação principal fixa embaixo. |
| RF-19 | O sistema deve pedir confirmação para sair do modo foco só quando houver resposta escolhida e não enviada. |
| RF-20 | O sistema deve salvar o progresso a cada passo e retomar exatamente de onde o usuário parou. |
| RF-21 | Hoje deve mostrar a contagem de dias até a data-alvo, calculada no fuso do usuário, e escondê-la quando não houver data. |
| RF-22 | O sistema deve montar a missão do dia com as revisões pendentes, o próximo passo de estudo e questões do tópico em andamento. |
| RF-23 | O sistema deve permitir trocar um item da missão por outro do mesmo tipo. |
| RF-24 | O sistema deve oferecer a versão curta da missão, de cerca de 10 minutos. |
| RF-25 | O sistema deve estimar o tempo de cada item da missão pela média do próprio usuário, com um valor padrão enquanto não houver histórico. |
| RF-26 | Hoje deve mostrar "continuar de onde parou" com a última sessão em andamento. |
| RF-27 | Estudar deve listar temas e tópicos com o domínio de cada tópico em faixas. |
| RF-28 | O tópico deve listar as lições, com o estado de cada uma, e as questões para praticar. |
| RF-29 | A lição deve renderizar os blocos passo, pergunta intermediária, exemplo do cotidiano, conta armada, fórmula, armadilha, imagem ou tabela, e "Agora você". |
| RF-30 | A pergunta intermediária deve liberar o próximo passo só depois de respondida. |
| RF-31 | Uma resposta errada na pergunta intermediária deve mostrar o porquê e oferecer "ver de novo este passo" e "seguir". |
| RF-32 | A lição deve mostrar acima, em resumo, os passos já feitos. |
| RF-33 | O motor da conta armada deve calcular os passos da divisão na chave, com resto, com vírgula no dividendo ou no divisor e com zero intermediário no quociente. |
| RF-34 | O motor da conta armada deve calcular os passos da multiplicação, da soma e da subtração em colunas, inclusive com vírgula. |
| RF-35 | O `ColumnArithmetic` deve mostrar cada passo com o algarismo ativo destacado e um texto equivalente para leitor de tela. |
| RF-36 | A tela "Treinar contas" deve aceitar uma conta digitada pelo usuário e conduzi-la pelos passos do motor. |
| RF-37 | A conta armada deve mostrar a tabuada do divisor sob demanda. |
| RF-38 | O sistema deve renderizar fórmulas com KaTeX em HTML e MathML, carregando o KaTeX só nas telas com fórmula. |
| RF-39 | A questão deve abrir as dicas em ordem, cada uma só depois da anterior, mantendo as abertas visíveis. |
| RF-40 | A dica 3 deve mostrar a resolução linha por linha, com um "por quê?" recolhível em cada linha. |
| RF-41 | Depois de responder, a questão deve mostrar a alternativa certa em `success` e a escolhida, se errada, em tom neutro como "sua resposta". |
| RF-42 | Depois de um erro, a questão deve perguntar onde o usuário travou, com os cinco motivos fixos. |
| RF-43 | A questão deve mostrar sempre a fonte e o ano, e o selo "gerada por IA, não revisada" quando for o caso. |
| RF-44 | Uma questão sem dicas no pacote deve mostrar só a resolução. |
| RF-45 | O sistema deve registrar no caderno de erros a questão, a resposta dada, o motivo e o tópico quando o usuário errar ou abrir a dica 3. |
| RF-46 | O sistema deve agendar cada entrada do caderno para voltar em 1, 3 e 7 dias. |
| RF-47 | O caderno de erros deve agrupar as entradas por motivo e, dentro de cada motivo, por tópico, e mostrar as já superadas. |
| RF-48 | "Refazer agora" deve abrir a questão em modo foco, começando pela dica ligada ao motivo registrado. |
| RF-49 | A revisão deve agendar os cartões com `ts-fsrs` e mostrar, nas quatro notas, o próximo intervalo de cada uma. |
| RF-50 | O sistema deve limitar o intervalo de um cartão à data-alvo, mostrando "antes da prova" quando o limite atuar. |
| RF-51 | O sistema deve gravar cada revisão num log imutável com o item, a nota de 1 a 4 e o momento. |
| RF-52 | A revisão deve terminar com o resumo de cartões, tempo e data da próxima revisão. |
| RF-53 | O simulado em modo prova deve ter tempo, não ter dicas, permitir marcar questões para revisar e ser entregue no fim. |
| RF-54 | O simulado em modo treino deve ter dicas e não ter tempo. |
| RF-55 | O cronômetro do simulado deve poder ser ocultado e anunciar os avisos de 30, 10 e 5 minutos numa região `aria-live` educada. |
| RF-56 | A grade de questões do simulado deve mostrar os estados em branco, respondida e marcada, num `BottomSheet`. |
| RF-57 | A entrega do simulado deve pedir confirmação com o número de questões em branco e de marcadas. |
| RF-58 | O simulado em modo prova deve ser entregue automaticamente quando o tempo acabar. |
| RF-59 | O resultado do simulado deve mostrar os acertos por área com o peso de cada área e abrir, primeiro, o que melhorar. |
| RF-60 | O resultado do simulado deve listar as questões erradas com "onde você travou?", para registrar cada uma no caderno de erros. |
| RF-61 | O editor de redação deve estimar as linhas pelo número de palavras, de 10 a 12 por linha, contra o limite da proposta. |
| RF-62 | O editor de redação deve ligar e desligar o esqueleto de 4 parágrafos com a função de cada um. |
| RF-63 | O editor de redação deve salvar o rascunho no servidor a cada pausa na digitação. |
| RF-64 | As Configurações devem ajustar o tamanho do texto de estudo em três níveis, o tema e o tempo de bloqueio por inatividade. |
| RF-65 | As Configurações devem dar à administração a importação de pacote e o aviso de backup velho. |
| RF-66 | O servidor deve fazer backup e restauração do banco e dos arquivos, cada um com um único comando. |
| RF-67 | A interface deve mostrar o link para o código-fonte da versão em uso e o crédito "feito com Synestia". |
| RF-68 | Toda tela deve mostrar os estados vazio, com texto explicativo, carregando, com `Skeleton`, e erro. |

## Requisitos não funcionais

| ID | Requisito | Como verificar |
|---|---|---|
| RNF-01 | Todas as telas passam em WCAG 2.2 AA, com alvo de toque de 44 px no estudo e ação principal de 48 px. | axe sem violações nos testes de componente e no Playwright; navegação só por teclado no Playwright |
| RNF-02 | O layout funciona a partir de 360 px, com quebras em 480 px e 720 px. | Playwright a 360 px, 720 px e 1280 px, sem rolagem horizontal |
| RNF-03 | O JavaScript da primeira tela tem até 170 KB comprimido, e o KaTeX não entra nesse pacote. | relatório do build do Vite com gzip na CI |
| RNF-04 | As telas principais têm Lighthouse de 90 ou mais. | Lighthouse CI em Hoje, Estudar, lição e questão |
| RNF-05 | A interface usa só componentes e tokens da Vega, sem cor, raio, espaço, fonte ou duração literal. | lint de estilos na CI e revisão do `apps/web/src` |
| RNF-06 | Todo texto da interface vem dos arquivos de tradução `pt-br`, inclusive os `labels` passados à Vega. | regra de lint contra texto literal em JSX |
| RNF-07 | As animações usam os tokens de movimento, até 320 ms, e respeitam `prefers-reduced-motion`. | teste de componente com `prefers-reduced-motion` emulado |
| RNF-08 | Senhas com Argon2id, cookie de sessão `HttpOnly`, `Secure` e `SameSite`, e proteção contra CSRF em toda alteração. | testes de integração da autenticação |
| RNF-09 | Cabeçalhos de segurança: CSP sem inline, `frame-ancestors 'none'`, `Referrer-Policy`, `nosniff` e HSTS com TLS. | teste de integração dos cabeçalhos em `/` e em `/api/v1` |
| RNF-10 | A mídia do pacote tem o tipo checado pelo conteúdo, um limite de tamanho e um nome gerado pelo servidor. | teste de integração com um arquivo de extensão falsa |
| RNF-11 | O servidor roda como binário único com o PostgreSQL, numa imagem Docker sem root. | `docker compose up` no servidor pessoal e `/healthz` respondendo |
| RNF-12 | A plataforma funciona sem IA e sem nenhum serviço externo, numa rede sem internet. | Playwright com a rede externa bloqueada |
| RNF-13 | Cobertura de 80% ou mais nas camadas `domain` e `application`. | relatório de cobertura na CI |
| RNF-14 | Rust sem warnings em `cargo fmt` e `cargo clippy -- -D warnings`, e TypeScript sem warnings em ESLint e Prettier. | CI |
| RNF-15 | Sem vulnerabilidade alta ou crítica em `cargo deny` e `pnpm audit`. | CI |
| RNF-16 | Os testes são determinísticos, com o relógio e a geração de ids injetáveis. | testes do FSRS, do caderno e do cronômetro com relógio fixo |
| RNF-17 | Do toque no ícone ao primeiro passo de estudo leva menos de 10 segundos. | medição manual no computador, contra `https://synestia.local` |

## Regras de negócio

| ID | Regra |
|---|---|
| RN-01 | A instância pessoal tem uma única conta, que é administradora, autora e aluna ao mesmo tempo. |
| RN-02 | A conta de administração não estuda sem 2FA por TOTP configurado ([project/security-04]). |
| RN-03 | Um pacote é gravado inteiro ou não é gravado. |
| RN-04 | O software não traz nenhum banco de questões embutido ([project/content-package-05]). |
| RN-05 | As dicas 1 e 2 não contam como erro. Abrir a dica 3 manda a questão ao caderno como "precisou da resolução", sem mensagem de falha. |
| RN-06 | Os motivos do caderno são fixos: não entendi o enunciado, não sabia qual conta fazer, errei a conta, me distraí e chutei. |
| RN-07 | Os motivos se ligam às dicas: enunciado à dica 1, qual conta à dica 2, a conta à dica 3, e distração e chute à dica 1. |
| RN-08 | Nenhum cartão é agendado para depois da data-alvo. |
| RN-09 | O caderno de erros usa os intervalos fixos de 1, 3 e 7 dias, e os cartões usam o FSRS com retenção desejada de 90%. |
| RN-10 | O domínio de um tópico é "começando" sem nenhuma revisão no tópico, "firme" com todos os cartões em estabilidade FSRS de 21 dias ou mais e nenhuma entrada aberta no caderno, e "praticando" nos demais casos. |
| RN-11 | Faltar um dia não zera o domínio, e uma missão incompleta não gera aviso no dia seguinte. |
| RN-12 | O dia de estudo, a missão do dia e a data-alvo são calculados no fuso do usuário, e as datas são guardadas em UTC. |
| RN-13 | O número de questões, o tempo, a ordem e os pesos por área do simulado vêm do pacote. |
| RN-14 | O erro de estudo nunca aparece em `danger`, que fica só para ações destrutivas e falhas de sistema. |
| RN-15 | Um item com procedência "gerado por IA, não revisado" é sempre marcado para o usuário. |
| RN-16 | Na exclusão da conta, o histórico de estudo fica só anonimizado. |
| RN-17 | O backup conta como velho depois de 7 dias. |

## Fluxos

### Fluxo principal

1. A pessoa sobe a instância no servidor pessoal pelo `docker-compose.yml` e abre `https://synestia.local` no computador.
2. Sem contas, o app mostra o primeiro acesso, e ela cria a conta de administração.
3. O app pede a configuração do 2FA, com o QR code do TOTP e a confirmação de um código.
4. Ela informa a data-alvo (06/12/2026) e o nome da prova, ou pula.
5. Ela importa o primeiro pacote. O servidor valida tudo, grava e mostra o resumo.
6. O app abre Hoje com a contagem regressiva e a missão do dia.
7. Ela começa a missão: revisa os cartões, faz a lição em passos e responde as questões com as dicas.
8. Cada erro vai para o caderno com o motivo, e o tópico atualiza a faixa de domínio.
9. Em outro dia, ela faz um simulado em modo prova, entrega e registra os erros no caderno pelo resultado.
10. Ela escreve um rascunho de redação no editor.
11. Toda semana, a administração faz o backup com um comando.

### Fluxos alternativos

- FA-01 (passo 4): sem data-alvo, Hoje esconde a contagem, e a missão usa só as revisões pendentes e o próximo passo do tema.
- FA-02 (passo 5): um pacote com problemas é recusado com a lista de erros. Nada é gravado, e ela escolhe outro arquivo.
- FA-03 (passo 7): no dia corrido, ela escolhe a missão curta, de cerca de 10 minutos.
- FA-04 (passo 7): numa pergunta intermediária errada, o app mostra o porquê, e ela escolhe "ver de novo este passo" ou "seguir".
- FA-05 (passo 7): ela sai do modo foco no meio da lição. O progresso fica salvo, e Hoje mostra "continuar de onde parou".
- FA-06 (passo 9): o tempo do modo prova acaba, e o simulado é entregue automaticamente.
- FA-07 (passo 9): ela usa o modo treino, sem tempo e com dicas.
- FA-08 (passo 7): ela abre "Treinar contas", digita 15 ÷ 2,5 e segue os passos do motor.
- FA-09 (passo 2): passados 5 minutos sem atividade, a sessão expira, e o app pede login com TOTP de novo.

## Casos de borda

| ID | Situação | Comportamento esperado | Requisitos |
|---|---|---|---|
| CB-01 | Tentativa de criar uma segunda conta numa instância pessoal | O primeiro acesso não aparece, e o cadastro é recusado | RF-01 |
| CB-02 | Várias tentativas de login com senha errada | O bloqueio cresce a cada tentativa, e a resposta não diz se a conta existe | RF-04 |
| CB-03 | Pacote com um único item inválido entre centenas de válidos | O pacote inteiro é recusado, e a lista mostra só aquele item | RF-10, RF-11 |
| CB-04 | Pacote com mídia de extensão falsa (um `.png` que é executável) | O pacote é recusado, e a mídia é citada na lista de erros | RF-11 |
| CB-05 | Pacote importado de novo com a mesma versão | A importação é recusada como duplicada, sem gravar nada | RF-10 |
| CB-06 | Divisão com zero intermediário, como 208 ÷ 2 | O motor põe o 0 no quociente e dá 104 | RF-33 |
| CB-07 | Divisão com vírgula no divisor, como 15 ÷ 2,5 | O motor iguala as casas, tira as vírgulas e resolve 150 ÷ 25 = 6 | RF-33 |
| CB-08 | Divisão que continua depois da vírgula, como 15 ÷ 2 | O motor põe a vírgula no quociente, acrescenta o zero ao resto e dá 7,5 | RF-33 |
| CB-09 | Divisão por zero digitada no "Treinar contas" | O app explica que não se divide por zero e não abre os passos | RF-36 |
| CB-10 | Dízima periódica, como 10 ÷ 3 | O motor para em 2 casas decimais (3,33) e avisa que a conta continua | RF-33 |
| CB-11 | Cartão cujo intervalo do FSRS passa da data-alvo | O intervalo é cortado na véspera da prova, e o botão mostra "antes da prova" | RF-50 |
| CB-12 | Data-alvo já passada | A contagem some, e a revisão volta ao FSRS sem limite | RF-21, RF-50 |
| CB-13 | Questão sem dicas no pacote | Só a resolução aparece, sem a escada | RF-44 |
| CB-14 | Usuário abre a dica 3 e depois acerta | A questão vai ao caderno como "precisou da resolução" | RF-45 |
| CB-15 | Navegador fechado no meio do simulado em modo prova | O tempo continua contando no servidor. Ao voltar, o simulado retoma com o tempo restante, ou é entregue se o tempo acabou | RF-53, RF-58 |
| CB-16 | Título longo no `FocusHeader` a 360 px | O título corta com reticências, sem quebrar a linha | RF-18 |
| CB-17 | Redação abaixo de 18 ou acima de 30 linhas estimadas | O contador avisa em tom neutro, sem bloquear o salvamento | RF-61 |
| CB-18 | Backup sem espaço em disco | O comando falha com código diferente de zero e mensagem clara, sem apagar o backup anterior | RF-66 |

## Contratos e interfaces

Variáveis de ambiente (`.env.example`):

```bash
SYNESTIA_DATABASE_URL=postgres://synestia:synestia@db:5432/synestia
SYNESTIA_BIND_ADDR=0.0.0.0:8080
SYNESTIA_PUBLIC_URL=https://synestia.local
SYNESTIA_TRUSTED_PROXIES=127.0.0.1/32
SYNESTIA_SESSION_IDLE_MINUTES=5
SYNESTIA_DATA_DIR=/var/lib/synestia
SYNESTIA_ENCRYPTION_KEY_FILE=/run/secrets/synestia_key
SYNESTIA_LOG_LEVEL=info
SYNESTIA_SOURCE_URL=https://github.com/Ishtar-Sink/Synestia
```

Comandos do binário:

```bash
synestia-server serve                      # sobe a API e o frontend; aplica as migrações
synestia-server backup --out <arquivo>     # banco e arquivos num único arquivo criptografado
synestia-server restore --from <arquivo>   # restaura numa instância parada
```

API (`/api/v1`, JSON, erros em `application/problem+json` com `code` estável):

```text
POST   /api/v1/setup                      primeiro acesso (só sem contas)
POST   /api/v1/sessions                   login (email, password, totp)
GET    /api/v1/sessions                   sessões da conta
DELETE /api/v1/sessions/{id}              encerrar sessão
POST   /api/v1/account/totp               configurar 2FA
GET    /api/v1/account/export?format=json|csv
DELETE /api/v1/account
PUT    /api/v1/account/target-date        { exam_name, date }
POST   /api/v1/content-packages           upload .zip (multipart) -> relatório
GET    /api/v1/themes                     temas, tópicos e faixa de domínio
GET    /api/v1/topics/{id}
GET    /api/v1/lessons/{id}               blocos tipados
PUT    /api/v1/lessons/{id}/progress      { step_index }
GET    /api/v1/questions/{id}
POST   /api/v1/questions/{id}/answers     { choice, hints_opened }
POST   /api/v1/mistake-logs               { question_id, answer, reason }
GET    /api/v1/mistake-logs
GET    /api/v1/reviews/due
POST   /api/v1/reviews                    { card_id, rating, reviewed_at }
GET    /api/v1/daily-mission
POST   /api/v1/mock-exams/{id}/attempts   { mode: exam|practice }
PUT    /api/v1/mock-exam-attempts/{id}    { answers, marked }
POST   /api/v1/mock-exam-attempts/{id}/submit
GET    /api/v1/essays/{id}/draft
PUT    /api/v1/essays/{id}/draft          { text, words_per_line }
GET    /api/v1/admin/backup-status
GET    /healthz
```

Códigos de erro estáveis (exemplos): `package_invalid`, `package_duplicate`, `totp_required`, `totp_invalid`, `rate_limited`, `setup_already_done`, `attempt_expired`.

Pacote de conteúdo (`.zip`):

```text
manifest.json        { schema_version, package_id, version, title, license, source }
themes/<tema>.yaml   tema e tópicos
lessons/<id>.yaml    blocos: step | check | everyday | column_arithmetic | formula | pitfall | media | your_turn
questions/<id>.yaml  statement, options[5], answer, hints[3]?, solution_lines[], source, year, provenance
cards/<id>.yaml      front, back, topic
essays/<id>.yaml     prompt, support_texts[], min_lines, max_lines
mock-exams/<id>.yaml questions[], duration_minutes, area_weights{}
media/               imagens WebP ou AVIF
```

`provenance`: `authored | imported | ai_reviewed | ai_unreviewed`. Bloco `column_arithmetic`: `{ operation: divide|multiply|add|subtract, left: "287", right: "11" }`; os passos são calculados pelo motor.

Motor da conta armada (`apps/web/src/features/column-arithmetic/engine/`):

```ts
type Operation = 'divide' | 'multiply' | 'add' | 'subtract';
interface ArithmeticStep { cells: GridCell[][]; active: CellRef[]; quotient?: string; spoken_text_key: string; spoken_params: Record<string, string>; }
function planSteps(operation: Operation, left: string, right: string, options?: { max_decimal_places?: number /* padrão: 2 */ }): ArithmeticStep[];
```

Implantação no servidor pessoal: o Caddy em `/opt/homebrew/etc/Caddyfile` ganha `synestia.local` com `tls internal` e `reverse_proxy 127.0.0.1:8080`, ao lado do `nebula.local`.

## Componentes afetados

| Caminho | Ação | Motivo |
|---|---|---|
| `Cargo.toml` | criar | Workspace Cargo do monorepo |
| `package.json` | criar | Raiz do workspace pnpm, com os scripts de lint, teste e build |
| `pnpm-workspace.yaml` | criar | Pacotes `apps/web` e `packages/*` |
| `.github/workflows/ci.yml` | criar | Lint, typecheck, testes, cobertura, `cargo deny`, `pnpm audit` e Lighthouse |
| `apps/server/Cargo.toml` | criar | Crate `synestia-server` |
| `apps/server/src/main.rs` | criar | Comandos `serve`, `backup` e `restore` |
| `apps/server/src/http/` | criar | Router, cabeçalhos de segurança, CSRF, problem+json e entrega do frontend |
| `apps/server/src/identity/` | criar | Contexto de conta, 2FA, sessões, bloqueio progressivo, exportação e exclusão |
| `apps/server/src/content/` | criar | Contexto de importação e validação de pacotes e de catálogo de conteúdo |
| `apps/server/src/study/` | criar | Contexto de progresso das lições, respostas, caderno de erros, missão do dia e domínio |
| `apps/server/src/review/` | criar | Contexto de log de revisões e cartões devidos |
| `apps/server/src/exams/` | criar | Contexto de tentativas de simulado, tempo no servidor e resultado por área |
| `apps/server/src/essays/` | criar | Contexto de rascunhos de redação |
| `apps/server/src/administration/` | criar | Contexto de backup, restauração e estado do backup |
| `apps/server/migrations/` | criar | Migrações versionadas do PostgreSQL |
| `apps/web/package.json` | criar | App React com `@ishtar-sink/vega` 0.3.0, TanStack, i18next, `ts-fsrs` e KaTeX |
| `apps/web/src/app/` | criar | `AppShell`, rotas, menu da conta e `FocusLayout` |
| `apps/web/src/i18n/pt-br/` | criar | Namespaces de tradução |
| `apps/web/src/features/onboarding/` | criar | Primeiro acesso, 2FA e data-alvo |
| `apps/web/src/features/content-import/` | criar | Upload, progresso e `ImportReport` |
| `apps/web/src/features/today/` | criar | `TargetCountdown`, `DailyMission` e continuar de onde parou |
| `apps/web/src/features/catalog/` | criar | Estudar e tópico, com o domínio em faixas |
| `apps/web/src/features/lesson/` | criar | `LessonStep`, `CheckQuestion`, `EverydayExample` e `PitfallNote` |
| `apps/web/src/features/column-arithmetic/engine/` | criar | Motor que calcula os passos das quatro operações |
| `apps/web/src/features/column-arithmetic/components/` | criar | `ColumnArithmetic` e a tabuada sob demanda |
| `apps/web/src/features/column-arithmetic/practice/` | criar | Tela "Treinar contas" com entrada livre |
| `apps/web/src/features/math-formula/` | criar | `MathFormula` com KaTeX sob demanda e plugin do `Prose` |
| `apps/web/src/features/question/` | criar | `QuestionView`, `HintLadder`, `WorkedSolution` e `MistakeReasonPicker` |
| `apps/web/src/features/mistake-log/` | criar | Caderno de erros |
| `apps/web/src/features/review/` | criar | `Flashcard`, `ReviewRating` e o agendamento com `ts-fsrs` |
| `apps/web/src/features/mock-exam/` | criar | Simulado, `ExamNavigator` e `AreaDiagnostic` |
| `apps/web/src/features/essay/` | criar | `EssayEditor` |
| `apps/web/src/features/settings/` | criar | Configurações e administração |
| `packages/package-schema/` | criar | Schema JSON versionado do pacote e os tipos gerados |
| `skills/synestia-content-package/SKILL.md` | criar | Skill de IA que gera pacotes válidos |
| `fixtures/sample-package/` | criar | Pacote de exemplo autoral para os testes |
| `Dockerfile` | criar | Imagem sem root com o binário e o frontend |
| `docker-compose.yml` | criar | App e PostgreSQL de referência |
| `.env.example` | criar | Variáveis `SYNESTIA_` documentadas |
| `docs/implantacao/servidor-pessoal.md` | criar | Implantação no servidor pessoal com Caddy e `tls internal` |
| `docs/glossario.md` | criar | Glossário pt-br e en dos termos do domínio ([project/language-07]) |

## Premissas e dependências

- A Vega 0.3.0 (`@ishtar-sink/vega`) está publicada, com os componentes do lote 1 e o `Timer`, o `Countdown` e o `ConnectionStatus` pedidos no KT-002.
- O `Timer` é usado no simulado (RF-55, RF-58) e o `Countdown` na contagem de Hoje (RF-21), ambos da Vega 0.3.0, atendendo ao KT-002 (`docs/kt/KT-002-vega-timer-e-conexao.md`).
- O `ConnectionStatus` também é pedido no KT-002, mas só é usado na SPEC-002.
- O servidor pessoal (`server`, `192.168.2.17`) tem Docker por Colima e o Caddy com `tls internal`, como já usa o `nebula.local`.
- O computador de uso confia na CA interna do Caddy, como já acontece com o `nebula.local`.
- O conteúdo do pacote do vestibular é produzido à parte, no formato do schema desta spec.
- O tempo, o número de questões e os pesos do simulado do curso escolhido entram pelo pacote.
- A SPEC-002 (PWA offline e sincronização) vem depois desta e reaproveita os contextos e as rotas daqui.

## Riscos

| Risco | Impacto | Mitigação |
|---|---|---|
| O escopo não cabe até 22/11 | alto | Plano com o núcleo (conta, importação, lição, questão, revisão) primeiro e ponto de corte em 18/11 |
| O motor da conta armada erra casos com vírgula ou zero intermediário | alto | Testes unitários com os exemplos do documento de referência (287 ÷ 11, 208 ÷ 2, 15 ÷ 2,5, 15 ÷ 2) |
| O schema do pacote muda durante a fase 1 e quebra o conteúdo já escrito | médio | Schema versionado desde o início e mudança só com a skill de IA atualizada ([project/development-methodology-03]) |
| 2FA obrigatório atrasa o primeiro uso | baixo | TOTP padrão, com QR code e códigos de recuperação |
| A CA interna do Caddy não é confiável no navegador do computador | médio | Seguir o mesmo procedimento já usado no `nebula.local` |
| Direitos autorais das questões de provas oficiais no pacote | médio | Nenhum banco embutido, fonte e licença por item, e o pacote fica só na instância pessoal |

## Casos de teste

| ID | Cenário | Passos | Resultado esperado | Requisitos |
|---|---|---|---|---|
| CT-01 | Primeiro acesso e 2FA | Subir uma instância limpa, criar a conta, configurar o TOTP e entrar | Conta criada; o estudo só abre depois do TOTP confirmado | RF-01, RF-02, RF-03 |
| CT-02 | Segunda conta recusada | Com uma conta, chamar `POST /api/v1/setup` | Resposta com `setup_already_done` | RF-01 |
| CT-03 | Bloqueio progressivo | Errar a senha 10 vezes seguidas | O tempo de espera cresce, e a mensagem é a mesma exista ou não a conta | RF-04 |
| CT-04 | Sessões | Entrar em dois navegadores e encerrar uma sessão pelo outro | A sessão encerrada perde o acesso | RF-05 |
| CT-05 | Expiração por inatividade | Com relógio injetado, avançar 5 minutos sem requisições | A próxima requisição pede login | RF-06 |
| CT-06 | Exportação dos dados | Exportar em JSON e em CSV | Os arquivos trazem conta, respostas, caderno, revisões e rascunhos | RF-07 |
| CT-07 | Exclusão da conta | Excluir a conta | Os dados pessoais somem e o histórico de estudo fica anonimizado | RF-08 |
| CT-08 | Data-alvo | Definir, mudar e remover a data | Hoje mostra, atualiza e esconde a contagem | RF-09, RF-21 |
| CT-09 | Pacote válido | Importar `fixtures/sample-package/` | Relatório com as contagens; fonte, ano, licença e procedência gravados | RF-10, RF-12, RF-13 |
| CT-10 | Pacote inválido | Importar o pacote de exemplo com um item sem gabarito | Nada é gravado; a lista cita o caminho e o motivo | RF-10, RF-11 |
| CT-11 | Schema e skill | Validar o pacote de exemplo pelo schema publicado e seguir a skill para gerar um pacote | O pacote gerado passa na validação | RF-14, RF-15 |
| CT-12 | Navegação e menu da conta | Abrir o app a 360 px e a 1280 px e usar o menu da conta | `BottomNav` abaixo de 720 px, `Sidebar` acima; o menu abre as três opções | RF-16, RF-17 |
| CT-13 | Modo foco | Escolher uma alternativa sem responder e sair | Pede confirmação; sem resposta pendente, sai direto | RF-18, RF-19 |
| CT-14 | Retomar | Sair da lição no passo 4 e abrir Hoje | "Continuar de onde parou" leva ao passo 4 | RF-20, RF-26 |
| CT-15 | Missão do dia | Com cartões devidos e uma lição em andamento, abrir Hoje, trocar um item e escolher a curta | A missão lista os itens com tempo estimado; a troca e a versão curta funcionam | RF-22, RF-23, RF-24, RF-25 |
| CT-16 | Domínio em faixas | Revisar todos os cartões de um tópico até a estabilidade de 21 dias, com relógio injetado | O tópico passa de começando a praticando e a firme | RF-27, RF-28 |
| CT-17 | Lição em passos | Fazer a lição de exemplo com todos os 8 tipos de bloco | Cada bloco renderiza; os passos feitos ficam acima em resumo | RF-29, RF-32 |
| CT-18 | Pergunta intermediária | Errar e depois acertar uma pergunta | O próximo passo só aparece depois da resposta; o erro mostra o porquê e as duas opções | RF-30, RF-31 |
| CT-19 | Motor da divisão | Rodar `planSteps` com 287 ÷ 11, 208 ÷ 2, 15 ÷ 2,5, 15 ÷ 2 e 10 ÷ 3 | 26 resto 1; 104; 6; 7,5; parada na quantidade fixa de casas | RF-33 |
| CT-20 | Motor das outras operações | Rodar `planSteps` com 3,5 × 2,5, 1.036 + 287 e 1.000 − 287 | 8,75; 1.323; 713, com os passos em colunas | RF-34 |
| CT-21 | `ColumnArithmetic` acessível | Avançar os passos com leitor de tela emulado | Cada passo tem o algarismo ativo e o texto equivalente anunciado | RF-35, RF-37 |
| CT-22 | Treinar contas | Digitar 15 ÷ 2,5 e depois 5 ÷ 0 | Passos do motor; a divisão por zero é explicada sem abrir passos | RF-36 |
| CT-23 | Fórmulas | Abrir uma lição com fórmula e outra sem | O KaTeX só carrega na primeira; a fórmula tem MathML | RF-38 |
| CT-24 | Escada de dicas | Abrir as dicas de uma questão em ordem | A dica 2 só aparece depois da 1; a 3 tem a resolução com "por quê?" | RF-39, RF-40 |
| CT-25 | Depois de errar | Escolher a alternativa errada e responder | A certa em `success`, a escolhida neutra, e a pergunta "onde você travou?" | RF-41, RF-42 |
| CT-26 | Fonte, selo e questão sem dicas | Abrir uma questão `ai_unreviewed` e outra sem dicas | Fonte e ano visíveis; selo de IA; a sem dicas mostra só a resolução | RF-43, RF-44 |
| CT-27 | Caderno de erros | Errar com o motivo "não sabia qual conta" e abrir a dica 3 noutra questão | Duas entradas; volta em 1, 3 e 7 dias; agrupadas por motivo; "Refazer agora" começa pela dica 2 | RF-45, RF-46, RF-47, RF-48 |
| CT-28 | Revisão FSRS | Revisar cartões com as quatro notas, com relógio injetado | Intervalos do `ts-fsrs`; log gravado; resumo no fim | RF-49, RF-51, RF-52 |
| CT-29 | Data-alvo limitando o intervalo | Revisar um cartão com "Fácil" a 5 dias da prova | O intervalo para antes da prova, e o botão mostra "antes da prova" | RF-50 |
| CT-30 | Simulado em modo prova | Responder, marcar, abrir a grade e entregar | Sem dicas; grade com os três estados; confirmação com brancas e marcadas | RF-53, RF-56, RF-57 |
| CT-31 | Simulado em modo treino | Começar em modo treino | Sem cronômetro, com dicas | RF-54 |
| CT-32 | Cronômetro | Com relógio injetado, avançar até 30, 10 e 5 minutos do fim e até o fim (Playwright com vídeo) | Avisos na região `aria-live`; ocultar funciona; entrega automática no fim | RF-55, RF-58 |
| CT-33 | Resultado do simulado | Entregar com erros e registrar o motivo de um deles | Acertos e pesos por área; o erro registrado aparece no caderno | RF-59, RF-60 |
| CT-34 | Editor de redação | Escrever 220 palavras a 11 por linha, ligar o esqueleto e recarregar a página | Cerca de 20 linhas; esqueleto visível; rascunho mantido | RF-61, RF-62, RF-63 |
| CT-35 | Configurações | Mudar o tamanho do texto, o tema e o tempo de bloqueio | O texto de estudo muda de tamanho; o tema fica salvo; o novo tempo vale | RF-64 |
| CT-36 | Administração e backup | Rodar `backup` e `restore` numa instância de teste e abrir as Configurações com o último backup de 8 dias atrás | Os dados voltam iguais; o aviso de backup velho aparece | RF-65, RF-66 |
| CT-37 | Rodapé e estados | Abrir cada tela sem dados, com resposta lenta e com erro do servidor | Estados vazio, carregando e erro; link do código-fonte e crédito visíveis | RF-67, RF-68 |

## Critérios de aceite

- [ ] CA-01: Uma instância limpa, subida pelo `docker-compose.yml` no servidor pessoal, responde em `https://synestia.local` e cria a conta de administração com 2FA obrigatório no primeiro acesso (RF-01, RF-02, RF-03).
- [ ] CA-02: Login com bloqueio progressivo, lista e encerramento de sessões e expiração por inatividade funcionam como nos casos CT-03 a CT-05 (RF-04, RF-05, RF-06).
- [ ] CA-03: O usuário exporta os próprios dados em JSON e CSV e exclui a conta, com o histórico anonimizado (RF-07, RF-08).
- [ ] CA-04: Um pacote válido é importado com relatório e procedência por item, e um pacote com um item inválido é recusado sem gravar nada, com a lista de erros (RF-10, RF-11, RF-12, RF-13).
- [ ] CA-05: O schema publicado em `packages/package-schema` valida o pacote de exemplo, e um pacote gerado pela skill `skills/synestia-content-package` passa na validação (RF-14, RF-15).
- [ ] CA-06: A navegação, o menu da conta e o modo foco seguem o protótipo em `docs/prototipo/`, a 360 px e a 1280 px (RF-16, RF-17, RF-18, RF-19).
- [ ] CA-07: O progresso é retomado de onde parou, e Hoje mostra a contagem regressiva, a missão completa ou curta, com troca de item e tempo estimado (RF-09, RF-20, RF-21, RF-22, RF-23, RF-24, RF-25, RF-26).
- [ ] CA-08: Estudar mostra os tópicos com o domínio em faixas pela regra RN-10 (RF-27, RF-28).
- [ ] CA-09: A lição de exemplo renderiza os 8 tipos de bloco, com as perguntas intermediárias e o resumo dos passos (RF-29, RF-30, RF-31, RF-32).
- [ ] CA-10: O motor da conta armada acerta os casos de CT-19 e CT-20, e a tela "Treinar contas" conduz uma conta digitada (RF-33, RF-34, RF-35, RF-36, RF-37).
- [ ] CA-11: As fórmulas renderizam com MathML, e o KaTeX não entra no pacote da primeira tela (RF-38).
- [ ] CA-12: A questão mostra a escada de dicas, a resolução com "por quê?", o retorno depois da resposta, "onde você travou", fonte, ano e selo de IA (RF-39, RF-40, RF-41, RF-42, RF-43, RF-44).
- [ ] CA-13: O caderno de erros registra, agenda em 1, 3 e 7 dias, agrupa por motivo e abre "Refazer agora" na dica do motivo (RF-45, RF-46, RF-47, RF-48).
- [ ] CA-14: A revisão usa o `ts-fsrs`, nunca agenda depois da data-alvo e grava o log imutável (RF-49, RF-50, RF-51, RF-52).
- [ ] CA-15: O simulado funciona em modo prova e em modo treino, com o cronômetro da Vega, a grade, a entrega com confirmação, a entrega automática e o resultado por área (RF-53, RF-54, RF-55, RF-56, RF-57, RF-58, RF-59, RF-60).
- [ ] CA-16: O editor de redação conta as linhas, mostra o esqueleto e mantém o rascunho depois de recarregar a página (RF-61, RF-62, RF-63).
- [ ] CA-17: As Configurações ajustam texto, tema e bloqueio, e a administração faz backup e restauração com um comando, com o aviso de backup velho (RF-64, RF-65, RF-66).
- [ ] CA-18: Toda tela tem os estados vazio, carregando e erro, e o rodapé tem o link do código-fonte e o crédito (RF-67, RF-68).
- [ ] CA-19: A CI passa com axe sem violações, Lighthouse de 90 ou mais, 170 KB na primeira tela, cobertura de 80% e nenhum warning (RF-16, RF-29, RF-39).
- [ ] CA-20: O cronômetro do simulado é o `Timer` publicado pela Vega a partir do KT-002, sem componente de cronômetro próprio em `apps/web` (RF-55).

## Referências

| Tipo | Referência | Uso |
|---|---|---|
| arquivo | `vostok/work/specs/draft/SPEC-001-mvp-pessoal-do-synestia-para-a-prova-de-06-12.md` | Rascunho refinado |
| arquivo | `docs/estudos/ESTUDO-001-plataforma-de-estudos.md` | Escopo da fase 1, modelo de conteúdo, formato de pacote, FSRS e arquitetura |
| arquivo | `docs/estudos/ESTUDO-002-interface-e-experiencia.md` | Telas, blocos da lição, escada de dicas, caderno, simulado, redação e ergonomia |
| arquivo | `docs/estudos/ESTUDO-003-componentes-para-a-vega.md` | Componentes da Vega e componentes próprios do Synestia |
| arquivo | `docs/estudos/Vestibular IFRS e Ferramenta Claude.docx` | Prova sem calculadora, simulador da divisão na chave, casos de vírgula e zero intermediário, redação de 18 a 30 linhas |
| arquivo | `docs/kt/KT-001-vega-lote-1.md` | Interfaces do lote 1 pedidas à Vega |
| arquivo | `docs/prototipo/index.html` | Referência visual das telas e do menu da conta |
| arquivo | `../vega/CHANGELOG.md` | Componentes e props publicados nas versões 0.2.0 e 0.3.0 da Vega |
| arquivo | `../vega/src/` | CSS dos componentes da 0.2.0, usado para alinhar o protótipo |
| arquivo | `vostok/rules/project/` | Regras de stack, arquitetura, segurança, privacidade, testes, frontend, API, banco e autohospedagem |
| documentação | skill `server` (servidor pessoal) | Docker por Colima, Caddy com `tls internal` e o padrão do `nebula.local` |
| memória | `vostok memory search all` | Nenhuma entrada encontrada |

## O que mudou

| # | Assunto | Estado no Original | Estado Refinado |
|---|---|---|---|
| 1 | Offline | PWA offline e sincronização dentro do MVP | Na SPEC-002; esta spec é o núcleo web |
| 2 | Uso | Celular primeiro, com Android básico como referência | Uso pelo computador na fase 1, com o layout de 360 px mantido pela regra |
| 3 | Hospedagem | Não definida | Servidor pessoal, atrás do Caddy, em `https://synestia.local` |
| 4 | Conta armada | Bloco da lição e o simulador do documento de referência, sem decisão | Motor que calcula os passos, usado nas lições e na tela "Treinar contas" |
| 5 | `Timer` e `ConnectionStatus` | Decisão em aberto | Pedidos à Vega pelo KT-002 e publicados na 0.3.0 |
| 6 | Segurança e privacidade | Citadas pelas regras | 2FA obrigatório, exportação e exclusão dos dados já na fase 1 |
| 7 | Trocar de usuário | No perfil | Fora da fase 1 |
| 8 | Simulado | Sem o tamanho da prova | Tamanho, tempo e pesos vindos do pacote |
| 9 | Requisitos | Lista de recursos | 68 RF, 17 RNF, 17 RN, 18 CB, 37 CT e 20 CA |

## Registro de decisões

| # | Decisão | Alternativa descartada | Motivo |
|---|---|---|---|
| 1 | `Timer`/`Countdown` e `ConnectionStatus` pedidos à Vega agora, por um KT-002 | Nascer em `apps/web` com decisão registrada; fase 1 sem os dois | resposta 1B |
| 2 | Motor da conta armada nas lições e na tela "Treinar contas" com entrada livre | Só nas lições, calculada; só nas lições, escrita à mão | resposta 2A |
| 3 | Duas specs: esta com o núcleo web e a SPEC-002 com o PWA offline e a sincronização | Uma spec só | resposta 3A |
| 4 | 2FA obrigatório para a administração e exportação e exclusão dos dados na fase 1 | Relaxar as duas; só o 2FA | resposta 4A |
| 5 | Uso só pelo computador, com a instância no servidor pessoal | Servidor com TLS acessível pelo celular; rede de casa; localhost | resposta 5, texto livre |
| 6 | Tipo `feature` | `improvement` | inferência A |
| 7 | Tamanho, tempo e pesos do simulado vêm do pacote | Regras fixas do IFRS no produto | inferência B |
| 8 | Trocar de usuário fora da fase 1; bloqueio de 5 min e saída mantidos | Troca de usuário no menu | inferência C |
| 9 | Conteúdo do vestibular fora da spec; testes com pacote autoral em `fixtures/sample-package/` | Pacote com questões de provas oficiais no repositório | inferência D |
| 10 | Schema em `packages/package-schema/` e skill em `skills/synestia-content-package/SKILL.md` | Schema dentro de `apps/server` | inferência E |
| 11 | Backup e restauração na fase 1, com o backup velho depois de 7 dias | Backup só na fase 2 | inferência F |
| 12 | Domínio em faixas pela regra RN-10 | Número de 0 a 5 | inferência G |
| 13 | Tempo padrão da missão: lição 12 min, questão 3 min, cartão 45 s | Sem estimativa até haver histórico | inferência H |
| 14 | Contextos do backend: `identity`, `content`, `study`, `review`, `exams`, `essays` e `administration` | Um contexto único | inferência I |
| 15 | Implantação com o Caddy em `synestia.local` e `tls internal`, no padrão do `nebula.local` | HTTP direto pela rede | inferência J, pela skill `server` |
| 16 | No resultado, cada questão errada do simulado é registrada no caderno pelo "onde você travou?" | Envio automático ao caderno sem motivo | inferência K, pelos cinco motivos fixos |
| 17 | O tempo do modo prova corre no servidor, que entrega automaticamente ao fim | Tempo só no navegador | inferência L, pelo ESTUDO-002 (início e fim conferidos no servidor) |
| 18 | Uma dízima para numa quantidade fixa de casas, com aviso | Continuar indefinidamente | inferência M |
| 19 | Reimportar a mesma versão de um pacote é recusado como duplicado | Sobrescrever | inferência N |
| 20 | O KT-002 sai dos componentes afetados e vira premissa, porque já foi escrito em `docs/kt/` | Manter como arquivo a criar | ajuste 1 |
| 21 | O CA-20 passa a conferir o uso do `Timer` da Vega no simulado | Conferir a existência do KT-002 | ajuste 1 |
| 22 | O KT-002 sai também do "Dentro do escopo" | Manter no escopo | ajuste 1, inferência A |
| 23 | A spec passa a depender da Vega 0.3.0, já publicada com o `Timer` e o `Countdown`; o risco de atraso da Vega sai | Esperar a Vega ou criar o `Timer` em `apps/web` | ajuste 2 |
| 24 | Numa dízima, o motor para em 2 casas decimais e avisa | 3 casas | ajuste 2, resposta 1A |

## Pendências

| # | Pendência | Opções em aberto |
|---|---|---|
| - | Nenhuma | - |

## Histórico de ajustes

| # | Data | Origem | Resumo |
|---|---|---|---|
| 1 | 2026-11-10 | agente | KT-002 removido dos componentes afetados e do escopo; premissa do KT-002 atualizada; CA-20 confere o Timer da Vega no simulado |
| 2 | 2026-11-10 | agente | Vega 0.3.0 nas premissas e no apps/web/package.json; risco de atraso do Timer removido; CB-10 e planSteps param em 2 casas; pendências resolvidas |
