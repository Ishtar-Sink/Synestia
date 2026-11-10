---
id: ESTUDO-001
title: "Synestia como plataforma de estudos pessoal e coletiva"
status: draft
author: "Victor Batalha"
created_at: 2026-11-10
tags: [produto, escopo, cursinho-popular, offline, revisao-espacada, lgpd, importacao]
---

# Synestia como plataforma de estudos pessoal e coletiva

## Resumo

O Synestia nasceu como um tutor rodando dentro do Claude Code, descrito num documento de
preparação para um vestibular. Este estudo amplia a ideia para uma **plataforma de estudos
com banco de dados próprio**, que não depende de IA para funcionar, e que serve a dois
usos com o mesmo software:

1. **Estudo pessoal.** Uma pessoa hospeda a própria instância, levanta conteúdo do jeito que
   preferir (IA, fontes manuais, o que for) e importa em formato estruturado.
2. **Escola ou cursinho popular.** A escola hospeda a própria instância para os alunos dela.
   Professores e voluntários publicam conteúdo, aplicam provas e trabalhos e acompanham os
   alunos.

A recomendação central é **um núcleo pequeno e opinativo**, não um LMS completo: conteúdo
em passos, revisão espaçada, caderno de erros, simulados, redação e acompanhamento. Isso
entra num servidor de binário único com PostgreSQL e num aplicativo web que funciona offline no
celular. O formato de pacote de conteúdo é aberto e versionado, e é o mesmo que a IA gera,
que uma escola exporta e que outra importa.

O prazo pedido (uso pessoal até a prova de 06/12/2026) cabe só se a primeira fase for
estritamente pessoal. Ver [Fases e prazo](#fases-e-prazo).

## O que muda em relação ao documento de referência

O documento original ("Vestibular IFRS e Ferramenta Claude") descreve uma ferramenta local
em Python, com estado em JSON e Markdown, operada pelo Claude Code por meio de um `CLAUDE.md`
e de comandos como `/aula` e `/simulado`.

| Ponto | Documento de referência | Este estudo |
|---|---|---|
| Quem conduz o estudo | O Claude Code, como tutor socrático no chat | A plataforma. A IA é opcional, por fora ou por dentro |
| Onde ficam os dados | Arquivos JSON e Markdown na pasta do projeto | Banco de dados da instância, com exportação em formato aberto |
| Como o conteúdo entra | O Claude Code lê PDFs e escreve os módulos | Importação de pacotes estruturados, gerados por qualquer meio |
| Usuários | Uma pessoa | Uma pessoa, ou uma escola com papéis e turmas |
| Acesso | Navegador no computador, mais o terminal | Celular primeiro, offline, e computador |
| Tema | Um vestibular específico | Qualquer tema, novo ou revisto. O vestibular é o primeiro pacote |

**O que se mantém do documento**, por ser genérico e não depender do vestibular:

- **Sem pular etapas.** Nenhuma explicação supõe que o aluno sabe fazer o passo do meio.
- **Andaimes socráticos.** O problema é quebrado em perguntas curtas antes da resposta.
- **Três dicas antes do gabarito:** traduzir o enunciado, mostrar qual é a base da resolução,
  resolver linha por linha.
- **Tradução para o cotidiano:** cada conceito ganha um exemplo concreto (dinheiro, receita,
  conta de casa).
- **Caderno de erros:** onde o aluno travou e por quê.
- **Revisão espaçada** do que foi errado.
- **Missão do dia e contagem regressiva** quando há uma data-alvo.
- **Simulados cronometrados** a partir de provas anteriores, com diagnóstico.
- **Oficina de redação** com contador de linhas e esqueleto guiado.
- **Reforço positivo:** o erro no treino é tratado como parte do aprendizado, não como falha.

O que é específico do vestibular (pesos do edital, raio-x das provas passadas, cronograma de
35 dias, simulador de divisão na chave) vira **conteúdo do primeiro pacote**, não regra do
produto.

## Decisões tomadas

Decididas com o Victor em 2026-11-10:

| Tema | Decisão |
|---|---|
| Hospedagem | Não há instância central da organização. Quem usa hospeda: uma pessoa para o próprio estudo, ou uma escola para os alunos dela |
| Contas de aluno | Numa instância escolar, cada aluno tem conta própria, estuda, faz avaliações e tem o progresso acompanhado |
| IA | Opcional. A plataforma funciona inteira sem chave de API; quem configurar uma ganha recursos extras |
| Prioridade | Uso pessoal primeiro, com a plataforma usável ainda na prova de 06/12/2026 |
| Avaliações | Online na plataforma e presenciais, com lançamento de notas de provas feitas em papel |
| Acesso | Celular primeiro, com funcionamento offline, e também computador pessoal ou da escola |
| Compartilhamento | Uma instância exporta conteúdo (banco de questões, aulas) em arquivo, e outra importa |
| Marca | White label: Synestia é o padrão, e cada instância configura o próprio nome e a própria identidade pelo backoffice |

Decididas com o Victor em 2026-11-10, na inicialização do harness (regras em `vostok/rules/project/`):

| Tema | Decisão |
|---|---|
| Banco de dados | PostgreSQL, e não SQLite: o sistema é robusto o bastante para pedir um banco completo. A autohospedagem fica simples com um `docker-compose` de referência |
| Cadastro | Toda instância tem cadastro, inclusive a pessoal, onde o primeiro acesso cria a conta de administração. A conta é sempre local à instância |
| Fórum | Entra no escopo. A fase em que entra fica para a spec |
| Componentes e tema | Vêm da Vega (`Ishtar-Sink/Vega`). O que faltar e fizer sentido para mais de um produto é pedido para inclusão na Vega |
| Internacionalização | Todas as mensagens vêm de arquivos de tradução, com i18next e `pt-br` como padrão |
| Segurança e privacidade | Reforçadas além do levantado neste estudo: 2FA, bloqueio progressivo, criptografia em repouso dos dados sensíveis, auditoria de acesso e exportação e exclusão pelo próprio usuário |

## Um software, dois modos

A mesma instalação atende os dois usos. O que muda é a configuração inicial:

- **Instância pessoal.** Um único usuário, que é ao mesmo tempo administrador, autor e aluno.
  Ele se cadastra no primeiro acesso. Não há turmas nem convites. É o modo da primeira fase.
- **Instância escolar.** Papéis separados:
  - **administração:** configura a instância, faz backups e gerencia contas;
  - **coordenação:** cria turmas e acompanha todas elas;
  - **professor:** publica conteúdo, aplica avaliações e acompanha as próprias turmas;
  - **aluno:** estuda e faz as avaliações.

**O conteúdo pertence à turma ou à instância, não à pessoa.** Em cursinho popular a
rotatividade de voluntários é uma dor recorrente, e um material preso à conta de um
professor que saiu se perde.

A convenção do Ishtar Sink diz "sem conta obrigatória", no sentido de nenhuma conta na
organização. Toda instância do Synestia tem cadastro, inclusive a pessoal, para proteger os
dados de estudo com senha forte, 2FA e sessões revogáveis. No modo escolar a conta de aluno
também serve à escola, que precisa dela para acompanhar. A conta é sempre local à instância e
nunca passa por um serviço da organização.

## White label

Synestia é o nome e a identidade padrão. Cada instância pode trocar a marca pelo
backoffice, sem mexer no código, para que um cursinho apareça para os alunos com o próprio
nome.

O que a administração configura:

- nome da plataforma, logo e ícone, inclusive o nome e o ícone do aplicativo instalado no
  celular (o manifesto do PWA é gerado por instância);
- cor de marca nos temas claro e escuro;
- textos de boas-vindas, rodapé e o aviso de privacidade da instância;
- domínio e e-mail de contato.

Regras:

- **As cores são validadas no backoffice.** Uma cor de marca que não passa em contraste AA
  (4,5:1) sobre o fundo é recusada para texto e aceita só como preenchimento, como já faz a
  paleta do Ishtar Sink. Assim, a marca de uma escola não deixa a interface ilegível.
- **Só a camada de marca muda.** Fundos, estados (sucesso, aviso, erro), raios, espaços e
  tipografia continuam os do ecossistema. A troca acontece em tempo de execução, por
  variáveis CSS que sobrescrevem os tokens de marca, pela API de tema da Vega.
- **O link para o código-fonte não pode ser removido.** A AGPL exige que quem usa pela rede
  tenha acesso ao código da versão em uso, e isso continua valendo com a marca trocada. O
  crédito "feito com Synestia" fica ligado por padrão, mas é opcional.
- **Pacotes exportados não carregam a marca da instância**, só o conteúdo. Uma escola que
  importa material de outra não herda o nome dela.

**Registro no ecossistema:** as regras de white label foram registradas no
`Ishtar-Sink/.github` em 2026-11-10, para valer em qualquer produto que venha a oferecê-lo.
No mesmo dia, as diretrizes passaram a permitir paleta própria por produto, com o tema vindo
da Vega. O Synestia continua no tema padrão do Ishtar Sink.

## Modelo de conteúdo

Um **tema** (ex.: "Vestibular IFRS 2027/1", "Inglês do zero") se organiza em **tópicos**, e
cada tópico tem itens de alguns tipos:

| Tipo | O que é |
|---|---|
| Lição | Explicação em passos, com exemplo do cotidiano e perguntas intermediárias |
| Questão | Enunciado, alternativas ou resposta aberta, gabarito, as três dicas e a resolução comentada |
| Cartão | Frente e verso para revisão espaçada |
| Proposta de redação | Tema, textos de apoio, limites de linhas e critérios de correção |
| Simulado | Conjunto de questões com tempo, ordem e pesos por área |

Cada item guarda **fonte, ano, licença e procedência** (autoral, importado, gerado por IA e
revisado ou não revisado). Essa procedência importa para a confiança no gabarito e para a
questão de direitos autorais (ver [Direitos sobre questões](#direitos-sobre-questões)).

### Formato de pacote

O formato canônico é um **pacote aberto e versionado**: um arquivo `.zip` com um manifesto,
o conteúdo em JSON ou YAML com texto em Markdown, e a mídia junto. Ele é validado por um
schema publicado no repositório.

O mesmo formato serve para três coisas:

- **Importar o que a IA gerou.** As skills de IA do projeto descrevem esse schema, para que
  qualquer assistente gere um pacote válido.
- **Compartilhar entre instâncias.** Uma escola exporta e outra importa.
- **Levar os dados embora.** Segue a premissa do ecossistema de dados em formato que o
  usuário consegue levar.

Na importação, o pacote é validado inteiro antes de qualquer gravação. Um item inválido
recusa o pacote com a lista do que está errado, em vez de gravar metade.

Compatibilidade com o que já existe, por ordem de valor:

| Formato | Uso |
|---|---|
| GIFT e Aiken | Importar. São formatos de texto do Moodle, fáceis de escrever à mão por um professor |
| Moodle XML | Importar e exportar. É a ponte mais realista com o ecossistema de LMS existente |
| CSV/TSV de cartões | Importar e exportar. O Anki importa oficialmente |
| Anki `.apkg` | Depois, e só se houver demanda. O formato mudou entre versões e não tem documentação oficial |
| QTI 3.0 | Depois. O suporte nos LMSs ainda é limitado, e o formato é complexo demais para modelo interno |
| H5P | Não adotar no início. É pesado e exige um runtime por tipo de conteúdo |

## Revisão espaçada

O documento propõe intervalos fixos de 1, 3 e 7 dias. Hoje, a referência para um projeto
novo é o **FSRS** (Free Spaced Repetition Scheduler), nativo no Anki desde a versão 23.10.
Num benchmark público com cerca de 10 mil coleções, ele foi mais preciso que o SM-2, o
algoritmo clássico, na grande maioria delas. Existem implementações com licença MIT
(`ts-fsrs`, `py-fsrs`) e BSD-3 (`fsrs-rs`), todas compatíveis com AGPL.

Recomendação:

- **FSRS com parâmetros padrão**, com retenção desejada de 90%. A otimização a partir do
  histórico fica para depois.
- **Guardar o log completo de revisões desde o primeiro dia:** item, nota de 1 a 4 e
  momento. Com o log, dá para trocar o algoritmo ou otimizar os parâmetros sem perder nada.
- **A data-alvo limita os intervalos.** Um cartão não deve ser agendado para depois da prova.
- **O caderno de erros pode usar os intervalos simples** (1, 3 e 7 dias), que são fáceis de
  explicar ao aluno, enquanto os cartões usam o FSRS.

## Escola e cursinho

O que a instância escolar precisa, em ordem de valor para um cursinho popular:

1. **Turmas e convites simples.** Um código ou link de convite, sem exigir e-mail. Muitos
   alunos usam o celular de outra pessoa da família.
2. **Avaliações online** com correção automática nas objetivas.
3. **Lançamento de notas de provas em papel**, para o que é aplicado presencialmente.
4. **Redação:** o aluno escreve ou fotografa a folha, e o professor corrige por critério,
   com comentários.
5. **Acompanhamento:** quem está estudando, quem sumiu, onde a turma está errando mais.
   Evasão é uma das dores mais relatadas em cursinhos populares, e ver cedo quem está
   sumindo é algo que planilha e WhatsApp não fazem bem.
6. **Trabalhos** com entrega de arquivo e prazo.
7. **Fórum** da turma, para dúvidas que ficam registradas e ajudam as próximas turmas. Entrou
   no escopo em 2026-11-10; a fase é decidida na spec.

O que **fica de fora**, para o escopo não explodir: chat e mensagens (o WhatsApp já resolve),
videoconferência, SCORM e LTI, calendário próprio, sistema de plugins e notas
ponderadas complexas. Moodle e Canvas levaram mais de uma década para chegar onde estão, e
tentar paridade com eles mata o projeto.

## IA opcional

**Por fora**, sem nenhuma integração: o projeto publica skills para assistentes de IA que
descrevem o formato de pacote. Você pede a uma IA "gere as questões de porcentagem desta
prova no formato do Synestia", revisa e importa. A plataforma não sabe nem precisa saber
que houve IA, a não ser pelo campo de procedência.

**Por dentro**, só se a instância configurar uma chave de API:

- correção sugerida de redação, que o professor revisa antes de liberar;
- tutor conversacional sobre uma questão, seguindo as regras pedagógicas acima;
- geração de dicas e de resolução comentada para questões importadas sem elas.

Regras:

- Sem chave, nenhum recurso some; só os extras de IA ficam ocultos.
- A interface diz quando um conteúdo vai ser enviado a um provedor de IA e o quê.
- Numa instância escolar, os recursos de IA são desligados por padrão para alunos menores
  de idade até que a administração os ligue, porque o envio de dados de menores a um
  terceiro precisa de base legal (ver [LGPD e ECA Digital](#lgpd-e-eca-digital)).

## Celular e offline

Segundo a TIC Domicílios 2024 e 2025, cerca de 60% a 65% dos usuários de internet no Brasil
acessam **só pelo celular**, com proporção maior nas classes D e E. Em cursinhos populares,
a falta de dados móveis já tirou alunos das aulas online durante a pandemia.

Isso leva a:

- **Aplicativo web instalável (PWA), offline-first.** O aluno baixa o conteúdo da turma
  quando tem Wi-Fi, estuda e responde sem conexão, e o progresso sincroniza depois.
- **Sincronização simples e explícita.** O progresso de estudo (revisões, respostas, caderno
  de erros) é escrito por uma pessoa só e quase não gera conflito. As avaliações têm hora de
  início e de fim registradas no aparelho e conferidas no servidor.
- **Leve em dados.** Medir o peso de cada tela, comprimir imagens e não embutir vídeo por
  padrão.
- **Aparelho compartilhado.** Sessões curtas, troca de usuário fácil, e os dados offline de
  um aluno não ficam visíveis para o próximo.

Offline-first é o requisito mais caro deste estudo. Por isso a primeira fase usa a mesma
arquitetura, mas com sincronização de um usuário só (ver [Fases e prazo](#fases-e-prazo)).

## Arquitetura recomendada

Seguir o que o ecossistema já usa no Flare e no Nebula, em vez da stack Python sugerida no
documento original:

- **Servidor em Rust** (axum, sqlx), compilado num **binário único** que entrega o
  aplicativo, com **PostgreSQL** e migrações automáticas. Um `docker-compose` de referência
  sobe o app e o banco juntos. É o que um voluntário consegue manter: instalar, atualizar e
  fazer backup sem conhecer o sistema por dentro.
- **Aplicativo web em React, Vite e TypeScript**, como PWA, com banco local no navegador
  (IndexedDB) para o modo offline.
- **Componentes e tema da Vega** (`@ishtar-sink/vega`), importados e não copiados.
- **Internacionalização com i18next**, com todas as mensagens em arquivos de tradução.
- **`ts-fsrs`** no aplicativo, para que a revisão funcione offline.
- **Schema do pacote** publicado no repositório, usado pelo validador da importação e
  pelas skills de IA.
- **Backup e restauração com um comando** e um aviso visível no painel de administração
  quando o último backup estiver velho. Com a rotatividade de voluntários, "ninguém sabe onde
  está o backup" é a falha mais provável.
- **Requisitos modestos:** rodar numa VPS barata, num computador velho da escola ou num
  Raspberry Pi, como o Kolibri faz.
- **Link de código-fonte na interface**, para facilitar o cumprimento da AGPL por quem
  modificar e hospedar.

Alternativa considerada: **Python com FastAPI**, como no documento. É mais rápido de escrever
para quem já domina Python, mas não resolve o offline (o aplicativo continua em JavaScript),
distribui pior que um binário e não reaproveita nada do Flare.

Alternativa descartada em 2026-11-10: **SQLite**, que era a recomendação inicial deste estudo.
Suportar SQLite e PostgreSQL ao mesmo tempo dobraria as migrações e os testes, e o `sqlx`
perderia a checagem das queries na compilação. O PostgreSQL ficou como banco único.

## LGPD e ECA Digital

*Isto são recomendações de desenho, não parecer jurídico.*

- **O controlador dos dados é quem opera a instância** (a escola ou o coletivo), não a
  organização Ishtar Sink. O software deve facilitar o cumprimento, com um modelo de aviso
  de privacidade e um campo para o encarregado.
- **Minimização:** sem CPF nem endereço por padrão. Dados socioeconômicos e raça/cor, comuns
  em cursinhos de ação afirmativa, são **dados sensíveis**: devem ser opcionais, guardados à
  parte e com acesso restrito.
- **Menores de idade:** o Enunciado CD/ANPD nº 1/2023 permite outras bases legais além do
  consentimento dos pais, desde que se observe o melhor interesse. A plataforma deve
  registrar a faixa etária, oferecer o registro de ciência do responsável e usar
  configurações mais restritivas por padrão.
- **ECA Digital (Lei 15.211/2025)**, em vigor desde março de 2026: alcança serviços de
  provável acesso por menores e cita plataformas educacionais. **Não está claro** como se
  aplica a uma instância autohospedada sem fins lucrativos. Pré-vestibular tem muitos alunos
  de 16 e 17 anos, então isso precisa de leitura jurídica antes da fase escolar.
- **Direitos do titular:** exportar os próprios dados em JSON ou CSV, corrigir e excluir ou
  anonimizar.
- **Retenção:** expurgo ou anonimização de turmas encerradas.
- **Segurança:** permissões mínimas por papel, nenhum professor vê outra turma, log de
  acesso e backups criptografados.

## Direitos sobre questões

- As provas do ENEM estão no site do INEP, cujo rodapé declara a licença **CC BY-ND 3.0**.
  A cláusula "sem derivações" levanta dúvida sobre reformatar e comentar questões.
- As questões incluem textos, imagens e charges de terceiros, com direito autoral próprio.
  Esse é o maior risco real.
- Outros vestibulares e institutos federais têm termos próprios, não verificados.

Por isso:

- **O software não distribui nenhum banco de questões embutido.**
- Cada instância importa o que quiser, com fonte, ano, licença e link para o PDF oficial
  em cada item.
- O conteúdo autoral dos voluntários, sob CC BY ou CC BY-SA, é o que se compartilha
  livremente entre escolas.
- Há um procedimento claro para remover um item a pedido do titular.
- Consultar o INEP ou um advogado antes de publicar qualquer pacote "oficial" de questões.

## Panorama de alternativas

| Plataforma | Licença | Por que não basta |
|---|---|---|
| Moodle | GPL-3.0 | Completo, mas pesado de operar e de atualizar por voluntários, e sem revisão espaçada nem tutoria em passos |
| Canvas LMS | AGPL-3.0 | Autohospedagem difícil, pensado para a versão SaaS |
| Open edX | AGPL-3.0 | Exige pelo menos 4 GB de RAM e vários containers |
| Chamilo, ILIAS | GPL-3.0 | LMS genéricos, sem revisão espaçada, fracos no celular |
| Anki | AGPL-3.0 | Referência em revisão, mas individual: sem turma, prova ou professor |
| Kolibri | MIT | O vizinho mais próximo: offline, leve, com turmas. Mas é centrado em conteúdo curado, com quizzes simples e sem redação nem revisão espaçada |
| Oppia | Apache-2.0 | Lições com feedback por erro, mas pouco conteúdo e sem gestão de turma |

Não foi encontrada plataforma aberta brasileira consolidada para cursinhos populares.

**O que estudar antes de construir:**

- o modelo de sincronização offline do Kolibri;
- a revisão do Anki (FSRS);
- o feedback por resposta errada do Oppia;
- as dicas passo a passo do Khan Academy.

## Fases e prazo

Hoje (10/11) faltam 26 dias para a prova de 06/12/2026. Um software só ajuda se estiver
pronto **antes** dos últimos dias de estudo, então o prazo realista para a primeira fase é
**por volta de 22/11**, o que deixa duas semanas de uso.

**Fase 1: pessoal, até ~22/11**

- Instância pessoal: um usuário com cadastro, sem turmas e sem papéis.
- Importação do pacote no formato canônico, com o schema e a primeira skill de IA.
- Lições em passos, questões com as três dicas, cartões com FSRS e caderno de erros.
- Missão do dia e contagem regressiva.
- Simulado cronometrado com diagnóstico por área.
- PWA instalável no celular, com estudo offline e sincronização de um usuário só.
- Fica de fora: redação com correção (no máximo, um editor com contador de linhas),
  exportação, GIFT e Moodle XML, IA por dentro.

**Até a fase 1 ficar pronta**, o estudo continua pelo fluxo do documento original, no Claude
Code. O conteúdo levantado nesse período já deve ser escrito no formato do pacote, para
entrar na plataforma sem retrabalho.

**Fase 2: escola, depois da prova**

- Modo escolar: papéis, turmas, convites e contas de aluno.
- Avaliações online e lançamento de notas de provas em papel.
- Redação com correção pelo professor e acompanhamento da turma.
- Sincronização offline com vários usuários.
- Exportação e importação entre instâncias, mais GIFT, Aiken, Moodle XML e CSV.
- Requisitos de LGPD e ECA Digital, com a leitura jurídica feita antes.
- White label configurado pelo backoffice.

**Fase 3: extras**

- IA por dentro (correção sugerida de redação, tutor).
- Trabalhos com entrega de arquivo.
- Otimização dos parâmetros do FSRS.
- Exportação para Anki e QTI, se houver demanda.

**O risco da fase 1** é o prazo, não a técnica. Se em 18/11 o núcleo de estudo (importar,
estudar, revisar) não estiver usável, o melhor é cortar o PWA offline da fase 1 e usar a
versão web no computador até a prova.

## Riscos

| Risco | Mitigação |
|---|---|
| Escopo de LMS que explode | Núcleo opinativo e lista explícita do que fica de fora |
| Servidor abandonado quando o voluntário técnico sai | Binário único com `docker-compose` de referência, migrações automáticas, backup com um comando e aviso visível |
| Celular sem dados | Offline-first, telas leves, sem vídeo embutido |
| Gabarito errado gerado por IA | Validação por schema, campo de procedência e marca de "não revisado" visível |
| Direitos autorais de questões | Nenhum banco embutido, fonte e licença por item, remoção a pedido |
| LGPD e ECA Digital com menores | Minimização, padrões restritivos e leitura jurídica antes da fase 2 |
| Adoção por professores acostumados com Classroom e WhatsApp | Ser claramente melhor numa tarefa concreta: aplicar um simulado, corrigir redação, ver quem sumiu |
| Poucos mantenedores | Escopo que caiba em pouca gente, sem sistema de plugins |
| Prazo de 06/12 | Fase 1 só pessoal, com ponto de corte em 18/11 |

## Questões em aberto

1. **Escola piloto:** qual cursinho vai usar primeiro, e com quantos alunos? Isso define o
   hardware e a prioridade da fase 2.
2. **Redação no celular:** o aluno digita ou fotografa a folha manuscrita? Em vestibular a
   redação é à mão, e a contagem de linhas muda.
3. **ECA Digital:** quem faz a leitura jurídica, e antes de qual marco?
4. **Pacote do vestibular:** que parte do conteúdo vem de provas oficiais (com o risco de
   direitos) e que parte é autoral?
5. **Identidade dos alunos:** login por código de convite e senha, ou também por e-mail
   quando houver?
6. **Instância pessoal na rede:** o seu uso fica no computador e no celular pela rede de
   casa, ou num servidor acessível de fora (VPN)?

## Fontes

- Documento de referência: "Vestibular IFRS e Ferramenta Claude" (Victor Batalha, 2026-11).
- Moodle, requisitos de PHP: <https://docs.moodle.org/500/en/PHP>
- Canvas LMS, FAQ de licença: <https://www.github.com/instructure/canvas-lms/wiki/FAQ>
- Open edX (Tutor), requisitos: <https://docs.tutor.edly.io/gettingstarted/requirements.html>
- Kolibri, requisitos: <https://kolibri.readthedocs.io/en/latest/install/system_requirements.html>
- Oppia Android: <https://github.com/oppia/oppia-android>
- Anki, licença: <https://raw.githubusercontent.com/ankitects/anki/main/LICENSE>
- Anki, opções de baralho e FSRS: <https://docs.ankiweb.net/deck-options.html>
- Benchmark de revisão espaçada: <https://github.com/open-spaced-repetition/srs-benchmark>
- ts-fsrs: <https://github.com/open-spaced-repetition/ts-fsrs>
- Formato do Anki: <https://eikowagenknecht.com/posts/understanding-the-anki-apkg-format/>
- QTI 3.0: <https://www.1edtech.org/blog/finally-final-the-qti-30-release>
- TIC Domicílios 2024: <https://cetic.br/media/docs/publicacoes/2/20250512115624/tic_domicilios_2024_resumo_executivo.pdf>
- TIC Domicílios 2025: <https://www.cetic.br/media/docs/publicacoes/2/pt-br/20260511173151/tic_domicilios_2025_resumoexecutivo%20pt.pdf>
- UNEafro: <https://almapreta.com.br/sessao/agenda/uneafro-abre-inscricoes-gratuitas-para-cursinhos/>
- Rede Emancipa: <https://www.brasildefato.com.br/2024/02/29/cursinho-pre-universitario-gratuito-da-rede-emancipa-oferece-formacao-para-voluntarios-neste-sabado-2/>
- Cursinhos populares e rotatividade: <https://brasildefato.com.br/2020/01/20/cursinhos-populares-combinam-educacao-formacao-politica-e-entrada-em-universidades>
- Evasão em cursinho (FCA/UNESP): <https://oasisbr.ibict.br/vufind/Record/UNSP_10d0b046bd1f338def0600b4c893d62b>
- Acesso à internet em cursinho popular: <https://www.goethe.de/prj/hum/pt/dos/nae/21997793.html>
- Enunciado CD/ANPD nº 1/2023: <https://lefosse.com/noticias/alerta/anpd-publica-enunciado-sobre-o-tratamento-de-dados-pessoais-de-criancas-e-adolescentes/>
- ECA Digital: <https://www.mayerbrown.com/pt/insights/publications/2026/04/enforcement-of-brazils-eca-digital-introduces-new-obligations-for-companies>
- INEP, provas e gabaritos: <https://www.gov.br/inep/pt-br/areas-de-atuacao/avaliacao-e-exames-educacionais/enem/provas-e-gabaritos>
- Lei 9.610/98: <http://www.planalto.gov.br/ccivil_03/leis/l9610.htm>
