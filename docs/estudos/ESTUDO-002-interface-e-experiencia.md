---
id: ESTUDO-002
title: "Interface e experiência do Synestia"
status: draft
author: "Victor Batalha"
created_at: 2026-11-10
tags: [ui, ux, celular, offline, acessibilidade, pedagogia, vega]
---

# Interface e experiência do Synestia

## Resumo

Este estudo define como a interface do Synestia é montada para que estudar seja agradável,
rápido de começar e coerente com o jeito de explicar do produto: em passos, com perguntas
antes da resposta, exemplos do cotidiano e três dicas antes do gabarito. Ele parte do
[ESTUDO-001](ESTUDO-001-plataforma-de-estudos.md) e das regras do projeto em
`vostok/rules/project/`, sobretudo `frontend`, `pedagogy` e `security`.

As recomendações centrais:

1. **Duas posturas de tela.** Navegar (escolher o que estudar) usa a navegação normal do app.
   Estudar (lição, questão, revisão, simulado) entra num **modo foco**: sem menu, uma coisa
   por vez, com a ação principal ao alcance do polegar.
2. **A explicação é um componente, não um texto corrido.** A lição é uma sequência de
   blocos tipados (passo, pergunta intermediária, exemplo do cotidiano, conta armada,
   armadilha), revelados no ritmo do aluno. É o que torna a interface compatível com o tipo
   de explicação.
3. **As três dicas formam uma escada**, e o motivo do erro usa a mesma escada. "Não entendi o
   enunciado", "não sabia qual conta" e "errei a conta" correspondem às dicas 1, 2 e 3. O
   caderno de erros se organiza por esses motivos, e a revisão sabe qual dica oferecer
   primeiro.
4. **Tom calmo e honesto.** Errar no treino nunca aparece em vermelho. Não há sequência
   punitiva nem contador de urgência. A contagem regressiva informa, sem pressionar.
5. **Celular básico e dados limitados como referência**, não o computador de quem
   desenvolve. O orçamento de peso, o modo offline e o aparelho compartilhado entram no
   desenho desde a primeira tela.

A interface é montada com a Vega. O que a Vega ainda não tem está levantado no
[ESTUDO-003](ESTUDO-003-componentes-para-a-vega.md).

## Quem usa e em que condições

O primeiro usuário é um adulto que volta a estudar depois de anos, com bloqueio em
matemática elementar e uma prova marcada. Na fase 2 entram alunos de cursinho popular,
muitos com 16 e 17 anos, e professores voluntários. O desenho parte destas condições:

| Condição | Consequência na interface |
|---|---|
| Celular como único acesso, muitas vezes Android básico | Tela de 360 px como referência, toque com uma mão, nada que dependa de passar o mouse |
| Dados móveis limitados | Conteúdo baixado por tema no Wi-Fi, com o tamanho mostrado antes, e telas leves |
| Sessões curtas e interrompidas (ônibus, intervalo) | Retomar exatamente de onde parou; nenhuma sessão perde progresso ao fechar o app |
| Ansiedade com matemática | Um passo por vez, linguagem simples, erro tratado como parte do treino |
| Aparelho compartilhado com a família | Troca de usuário rápida e bloqueio por inatividade, sem dados de um aluno visíveis ao próximo |
| Leitura cansada à noite, vista de adulto | Tema escuro, texto de estudo em 18 px e controle de tamanho de texto no próprio app |
| Professor com pouco tempo, no computador da escola | Telas de turma densas e no computador primeiro, separadas do modo de estudo |

## Princípios de desenho

Cada princípio vem de uma regra do projeto ou de uma referência de ciência da
aprendizagem, citada em [Fontes](#fontes).

- **Uma coisa por tela no estudo.** A segmentação, ou seja, dividir o conteúdo em unidades
  que o aluno avança no próprio ritmo, reduz a carga cognitiva. Ela é um dos efeitos mais
  consistentes da teoria de aprendizagem multimídia. No modo foco, cada tela tem um passo,
  uma pergunta ou um cartão.
- **Do exemplo resolvido para o problema.** Para quem é novato, estudar um exemplo
  resolvido ensina mais que tentar resolver sozinho. Esse efeito se inverte à medida que o
  aluno domina o assunto. Por isso a lição começa com um exemplo resolvido em passos e
  termina com um problema parecido em que os passos vão sendo retirados ("esmaecimento").
- **Perguntar antes de mostrar.** Toda lição intercala perguntas curtas com a explicação.
  Recuperar da memória fixa mais que reler.
- **Feedback que explica.** Depois de responder, o aluno vê por que a resposta está certa ou
  errada, não só o gabarito. Um feedback com informação sobre o processo tem mais efeito que
  um feedback só de certo ou errado.
- **Dica é ajuda, não punição.** Usar as dicas 1 e 2 não conta como erro. A dica 3 é a
  resolução completa: depois dela, a questão vai para o caderno de erros como "precisou da
  resolução", sem nenhuma mensagem de falha.
- **Honestidade sobre o progresso.** O domínio de cada tópico aparece em faixas (começando,
  praticando, firme), calculadas pelos dados de revisão e pelo caderno de erros, não por
  pontos ou medalhas. Faltar um dia não zera nada.
- **O que está acontecendo fica sempre visível** ([project/frontend-04]): carregando,
  baixando, offline, sincronizando, sincronizado.

## Navegação

### Destinos

| Destino | O que tem | Fase |
|---|---|---|
| **Hoje** | Contagem regressiva, missão do dia e retomar de onde parou | 1 |
| **Estudar** | Temas, tópicos e lições, com o domínio de cada tópico | 1 |
| **Revisar** | Cartões do dia (FSRS) e o caderno de erros | 1 |
| **Simulados** | Simulados disponíveis, em andamento e resultados | 1 |
| **Turma** | Avaliações, recados e o fórum da turma, que reúne também as dúvidas presas a questões e lições | 2 |
| Perfil (no topo) | Conta, sessões, tamanho do texto, tema, uso offline, trocar de usuário | 1 |
| Administração | Instância, conteúdo, importação, backup e, na fase 2, turmas e pessoas | 1 (mínima) |

**No celular**, os destinos ficam numa barra inferior com quatro itens, ao alcance do
polegar. Na fase 2, o quinto item é "Turma". Perfil e administração ficam no avatar, no
topo. **No computador**, a barra inferior vira a barra lateral, no mesmo padrão do Atria: a
marca no topo, os destinos no meio, e alternar tema e sair no rodapé.

**A área do professor e a administração são outra postura de tela:** densas, com tabelas e
filtros, pensadas para o computador e funcionais no celular. Elas usam a mesma barra
lateral, com uma seção própria.

### Modo foco

Ao começar uma lição, uma questão, uma revisão ou um simulado, o app entra no modo foco:

```
┌──────────────────────────────────┐
│ ✕ Sair        Porcentagem   3/8  │  ← cabeçalho mínimo: sair, tópico e posição
│ ▓▓▓▓▓▓▓░░░░░░░░░░░░░░░░░░░░░░░░  │  ← progresso da sessão
│                                  │
│   (conteúdo do passo atual)      │
│                                  │
│                                  │
│                                  │
├──────────────────────────────────┤
│        [   Continuar   ]         │  ← ação principal fixa embaixo
└──────────────────────────────────┘
```

- A barra inferior some. Sair pede confirmação só quando há resposta não enviada. O
  progresso fica salvo a cada passo, inclusive offline.
- A ação principal fica fixa embaixo, com pelo menos 48 px de altura e a largura da tela.
- Voltar (gesto ou botão do sistema) volta um passo, nunca sai da sessão sem aviso.

## Telas da fase 1

### Hoje

```
┌──────────────────────────────────┐
│ Synestia                     (V) │
│                                  │
│  Faltam 26 dias                  │  ← Outfit, grande; data da prova embaixo
│  Prova em 06/12, domingo         │
│                                  │
│  Missão de hoje  · cerca de 35 min│
│  ┌────────────────────────────┐  │
│  │ ○ Revisar 12 cartões  8 min│  │
│  │ ○ Lição: divisão na chave  │  │
│  │ ○ 5 questões de porcentagem│  │
│  └────────────────────────────┘  │
│  [   Começar a missão   ]        │
│  Hoje está corrido? Missão curta │  ← versão de 10 minutos, sem culpa
│                                  │
│  Continuar de onde parou         │
│  Frações · passo 4 de 7      ›   │
├──────────────────────────────────┤
│ Hoje   Estudar   Revisar   Simul.│
└──────────────────────────────────┘
```

- A missão é montada pelo app, e o aluno pode trocar um item. Ela é pequena e possível de
  cumprir. Itens concluídos ficam marcados, e uma missão
  incompleta não gera aviso no dia seguinte.
- Sem data-alvo, a contagem some e a missão é montada só pelas revisões pendentes e pelo
  próximo passo do tema.
- O tempo estimado de cada item vem da média do próprio usuário, com um valor padrão no
  começo.

### Lição em passos

A lição é a tela que mais precisa casar com o tipo de explicação. O conteúdo vem do pacote
como uma lista de **blocos tipados**, e cada tipo tem uma forma própria na tela:

| Bloco | Na tela | Por que existe |
|---|---|---|
| Passo | Texto curto, de uma a três frases, com no máximo uma ideia | Sem pular o passo do meio |
| Pergunta intermediária | Pergunta com alternativas ou campo curto; o próximo passo só aparece depois da resposta | Andaime socrático |
| Exemplo do cotidiano | Cartão com fundo `accentSoft` e um ícone (dinheiro, receita, casa) | Tradução para o cotidiano |
| Conta armada | A conta no formato do papel, avançando algarismo por algarismo | "Como armar a conta", do documento original |
| Fórmula | Matemática renderizada, com leitura acessível | Clareza e acessibilidade |
| Armadilha | Cartão com fundo `warningSoft` ("Atenção: o zero do meio") | Os erros mais comuns, ditos antes |
| Imagem ou tabela | Com legenda e texto alternativo; a tabela rola na horizontal sem quebrar a página | Leitura de gráficos e tabelas |
| Agora você | Problema parecido, com os primeiros passos já feitos e lacunas nos seguintes | Esmaecimento do exemplo |

```
┌──────────────────────────────────┐
│ ✕       Divisão na chave    4/9  │
│ ▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░░░░░░░░░░░░░░  │
│                                  │
│ ✓ 2 não cabe em 11. Juntamos o   │  ← passos anteriores, em resumo, rolam para cima
│   próximo algarismo: 28.         │
│                                  │
│ Quantas vezes o 11 cabe no 28    │  ← passo atual, em destaque
│ sem passar?                      │
│                                  │
│      2 8 7 │ 1 1                 │  ← conta armada no estado deste passo
│            └─────                │
│              ?                   │
│                                  │
│  ( 1 )   ( 2 )   ( 3 )           │
│                                  │
│  Não sei. Me mostra a tabuada    │  ← ajuda dentro do passo
├──────────────────────────────────┤
│        [  Responder  ]           │
└──────────────────────────────────┘
```

- Os passos já feitos ficam acima, em resumo. Rolar para cima revê o raciocínio sem perder
  a posição.
- Uma resposta errada numa pergunta intermediária não trava a lição. O app mostra o porquê
  e oferece "ver de novo este passo" ou "seguir".
- Na conta armada, o algarismo ativo fica destacado, e cada passo tem um texto equivalente
  para leitores de tela ("Baixamos o 7. Agora temos 67."). A animação respeita
  `prefers-reduced-motion`.

### Questão com as três dicas

```
┌──────────────────────────────────┐
│ ✕     5 questões · Porcent.  2/5 │
│                                  │
│ IFRS 2026/2 · Questão 07         │  ← fonte e ano, sempre visíveis
│ Até 2025, a gasolina tinha 27,5% │
│ de etanol. Passou a ter 30%...   │
│                                  │
│ ┌ A ┐ 2,5 litros                 │  ← alternativa é um cartão inteiro tocável
│ ┌ B ┐ 3 litros                   │
│ ┌ C ┐ ...                        │
│                                  │
│ Precisa de ajuda?                │
│ [1 · O que a questão pede]       │  ← escada: a 2 aparece depois da 1
├──────────────────────────────────┤
│        [  Responder  ]           │
└──────────────────────────────────┘
```

- **A escada:** a dica 1 traduz o enunciado, a dica 2 mostra qual conta resolve e a dica 3
  mostra a resolução linha por linha. Cada dica abre embaixo da anterior, e as abertas
  continuam visíveis.
- **Depois de responder:**
  - Se acertou, um retorno curto em `success` e, se o aluno quiser, a resolução.
  - Se errou, a alternativa dele aparece em tom neutro como "sua resposta", a certa
    aparece em `success`, e o app pergunta **onde travou**, com três escolhas que espelham
    as dicas, mais "me distraí" e "chutei". A resposta vai para o caderno de erros.
- **A resolução linha por linha** mostra, em cada linha, a conta e o que foi feito ("Andamos
  a vírgula duas casas: 1% de 240 é 2,40"). Cada linha pode abrir um "por quê?" que leva ao
  passo da lição correspondente.
- Uma questão sem dicas no pacote mostra só a resolução, e a interface não finge a escada.
- Um item gerado por IA e não revisado traz um selo visível ([project/pedagogy-06]).

### Revisão de cartões

```
┌──────────────────────────────────┐
│ ✕      Revisão de hoje     7/12  │
│                                  │
│   ┌──────────────────────────┐   │
│   │ Quanto é 10% de R$ 35,00?│   │
│   │                          │   │
│   │      [ Mostrar ]         │   │
│   └──────────────────────────┘   │
│                                  │
│ Depois de mostrar:               │
│ ┌────────┬────────┬───────┬────┐ │
│ │Não     │Difícil │Lembrei│Fácil│ │
│ │lembrei │ 2 dias │ 5 dias│9 d.│ │  ← o próximo intervalo aparece em cada botão
│ │10 min  │        │       │    │ │
│ └────────┴────────┴───────┴────┘ │
└──────────────────────────────────┘
```

- São as quatro notas do FSRS, com rótulos em linguagem do dia a dia, e cada botão mostra
  quando o cartão volta. "Lembrei" é o botão de destaque, porque é a nota mais comum.
- Os intervalos nunca passam da data-alvo; perto dela, o botão mostra "antes da prova".
- A virada do cartão é uma transição de até 320 ms. Com movimento reduzido, a resposta só
  aparece embaixo.
- No fim, um resumo calmo: quantos cartões, quanto tempo, quando é a próxima revisão.

### Caderno de erros

- Agrupado por **motivo** (enunciado, qual conta, a conta em si, distração, chute) e,
  dentro de cada motivo, por tópico.
- Cada entrada mostra a questão, a resposta dada, o motivo e quando volta (1, 3 e 7 dias).
- "Refazer agora" abre a questão no modo foco. Na revisão do caderno, a primeira dica
  oferecida é a do motivo registrado: quem travou no enunciado começa pela dica 1, quem
  errou a conta começa pela 3.
- O caderno também mostra o que já foi superado, para que o progresso fique visível.
- Os cinco motivos são fixos. Na fase 2, o professor pode acrescentar motivos próprios de
  um tema.

### Simulado

- **Dois modos:**
  - O **modo prova** fica fiel ao vestibular: com tempo, sem dicas, com marcar para revisar
    e entrega no fim.
  - O **modo treino** não tem tempo e libera as dicas.
- **O cronômetro** fica pequeno no cabeçalho e pode ser ocultado. Avisos discretos aos 30,
  10 e 5 minutos, anunciados para leitor de tela por região `aria-live` educada, nunca a
  cada segundo. O tempo do modo prova é essencial à atividade (exceção do critério 2.2.1 da
  WCAG), e o modo treino é a alternativa sem limite.
- **A navegação entre questões** é uma grade de números com três estados (em branco,
  respondida, marcada), aberta num painel inferior no celular.
- **Funciona offline.** O início e o fim ficam registrados no aparelho e são conferidos no
  servidor ao sincronizar.
- **O resultado** mostra acertos por área com barras e o peso de cada área. Cada área leva
  ao caderno de erros e às lições do tópico. A primeira frase é sobre o que melhorar, não
  sobre a nota.

### Redação (fase 1: só o editor)

- Editor de texto com contador de linhas estimado, ajustável em palavras por linha (10 a
  12, o padrão do documento original), mais o limite da proposta (ex.: 18 a 30 linhas).
- Esqueleto de 4 parágrafos que pode ser ligado e desligado, com a função de cada parágrafo
  ao lado.
- O rascunho é salvo a cada pausa, inclusive offline.

### Primeiro acesso e importação

1. Cadastro da conta de administração ([project/security-01]).
2. Data-alvo opcional ("Tem uma prova marcada?").
3. Importar o primeiro pacote: escolher o arquivo e ver o progresso. Se for válido, um
   resumo (temas, lições, questões, cartões). Se não for, a lista de erros com o caminho de
   cada item, e nada é gravado ([project/content-package-03]).
4. Oferecer baixar o tema para uso offline, mostrando o tamanho.

## Conteúdo matemático

- **Fórmulas.** KaTeX, com saída em HTML e MathML: o visual fica igual em
  todos os navegadores, e o MathML serve aos leitores de tela. O KaTeX é carregado só nas
  telas com fórmula ([project/frontend-03]), e as fontes dele são servidas pelo app.
  A alternativa descartada foi converter o LaTeX em MathML na importação, no servidor (o
  crate `math-core` faz isso em Rust), e não mandar nenhum JavaScript de matemática ao
  cliente. Ela depende do MathML Core no Chrome para Android, que ainda tem lacunas em
  expressões complexas.
- **Contas armadas.** A divisão na chave, a multiplicação e a soma em colunas não são
  fórmulas. São um componente próprio, com grade de algarismos em fonte de largura fixa,
  estados por passo e texto equivalente. É a peça mais característica do produto.
- **Números** formatados no padrão brasileiro dentro da explicação (vírgula decimal), com
  `Intl` para o que é gerado pelo app.

## Linguagem e microtexto

A voz é de alguém paciente sentado ao lado, não de um sistema. As mensagens vêm dos arquivos
de tradução ([project/language-06]), e estas regras valem para o texto em `pt-br`:

| Situação | Evitar | Preferir |
|---|---|---|
| Resposta errada | "Errado!" | "Ainda não. Vamos ver onde travou?" |
| Ver a resolução | "Desistir" | "Ver a resolução" |
| Missão incompleta | "Você perdeu sua sequência" | (nada; amanhã é um novo dia) |
| Importação recusada | "Erro 422" | "O pacote tem 3 problemas. Nada foi importado." |
| Offline | "Sem conexão" | "Você está offline. O que fizer agora fica salvo e sincroniza depois." |
| Sincronizado | (silêncio) | "Tudo sincronizado · há 2 min", discreto no perfil |

- Frases curtas, no "você", sem jargão. Um termo técnico da matéria (quociente, dividendo)
  aparece junto com a explicação na primeira vez.
- O vermelho (`danger`) fica só para ações destrutivas e falhas de sistema, nunca para o
  erro de estudo.

## Ergonomia, leitura e movimento

- **Toque:** 44 px no mínimo em todo alvo do estudo, acima dos 24 px que a WCAG 2.2 exige no
  AA. A ação principal tem 48 px.
- **Leitura:** o texto de estudo usa Inter em 18 px (`fontSizes.lg`), com `line-height` 1,6 e
  no máximo 68 caracteres por linha. O controle de tamanho de texto tem três níveis e afeta
  só o conteúdo de estudo, não a navegação.
- **Temas:** claro como padrão e escuro para a noite, os dois da Vega
  ([project/frontend-06]).
- **Movimento:** revelar um passo leva 200 ms (`motion.base`), virar um cartão até 320 ms
  (`motion.slow`). Com movimento reduzido, tudo vira troca direta.
- **Teclado no computador:** Enter responde e avança, os números de 1 a 5 escolhem
  alternativas e as notas da revisão, e H abre a próxima dica. Os atalhos aparecem no
  rodapé do modo foco.

## Peso, carregamento e offline

Orçamento inicial, a calibrar com medição num Android básico em 4G lento:

| Item | Orçamento |
|---|---|
| JavaScript da primeira tela (comprimido) | até 170 KB |
| Tela de estudo sem mídia | até 50 KB além do que já está em cache |
| Imagem de conteúdo | WebP ou AVIF, até 100 KB, com `loading="lazy"` |
| KaTeX | só nas telas com fórmula |
| Vídeo | nenhum embutido por padrão |

- **Carregamento:** com Skeleton no formato do conteúdo, nunca uma tela branca. Com
  ProgressBar em importação, download e sincronização, com o número ("baixando 4 de 9
  tópicos").
- **Estado da conexão:** um indicador discreto no cabeçalho aparece só quando muda algo
  (offline, sincronizando, falha). O detalhe fica no perfil, com a hora da última
  sincronização e a fila pendente.
- **Uso offline por tema:** um interruptor "disponível offline" com o tamanho ao lado. O
  download pergunta antes de usar dados móveis.
- **Aparelho compartilhado:** "Trocar de usuário" fica a um toque do avatar, e o app
  bloqueia por inatividade. Ao sair, os dados offline daquela pessoa são apagados do
  aparelho ([project/security-17]).

## Acessibilidade

- WCAG 2.2 AA em todas as telas, testado com axe e por teclado ([project/testing-08]).
- Leitores de tela: a fórmula tem MathML, a conta armada tem texto equivalente por passo, o
  progresso da sessão é anunciado ("passo 4 de 9") e o resultado da resposta vai numa região
  `aria-live`.
- Estado nunca só por cor: acerto, erro e marcação também têm ícone e palavra.
- Foco visível, ordem de foco natural e foco movido para o novo passo a cada avanço.

## White label

Uma instância com marca própria troca só a camada de marca da Vega ([project/frontend-09]).
Os tons de estudo (`accentSoft` do exemplo do cotidiano, `warningSoft` da armadilha,
`success` do acerto) não fazem parte da marca e não mudam. Assim, a linguagem visual da
explicação é a mesma em qualquer escola.

## Como validar

Sem telemetria ([project/security-18]), a validação é qualitativa e feita por pessoas:

- **Fase 1:** o próprio Victor usa o app nas duas semanas antes da prova e anota, num
  caderno de campo, onde a interface atrapalhou. As anotações viram ajustes antes da fase 2.
- **Antes da fase 2:** sessões de teste com 3 a 5 alunos do cursinho piloto, no celular
  deles. Cada pessoa recebe uma tarefa ("comece a missão de hoje", "refaça a questão do
  caderno") e a gente observa onde ela hesita.
- **Medidas simples:**
  - do toque no ícone ao primeiro passo de estudo, menos de 10 segundos;
  - nenhuma ajuda externa para concluir uma lição;
  - o aluno sabe dizer se está offline.

## Decisões tomadas

Decididas com o Victor em 2026-11-10:

| Tema | Decisão |
|---|---|
| Fórmulas | KaTeX no cliente, com saída em HTML e MathML, carregado só nas telas com fórmula. O MathML gerado na importação fica descartado por enquanto |
| Motivos do erro | Os cinco motivos padrão (enunciado, qual conta, a conta, distração, chute) são fixos. Na fase 2, o professor pode acrescentar motivos por tema |
| Missão do dia | Montada pelo app. O aluno pode trocar um item ou escolher a versão curta |
| Domínio do tópico | Em faixas (começando, praticando, firme), derivadas do FSRS e do caderno de erros, em vez do número de 0 a 5 |
| Fórum (fase 2) | Nos dois lugares: dúvidas presas a uma questão ou lição, mais um espaço geral da turma que reúne todas |
| Protótipo | Um protótipo navegável em HTML das telas da fase 1 vem antes da spec |

## Fontes

- [ESTUDO-001](ESTUDO-001-plataforma-de-estudos.md) e o documento de referência "Vestibular
  IFRS e Ferramenta Claude" (Victor Batalha, 2026-11).
- Regras do projeto em `vostok/rules/project/` (`frontend`, `pedagogy`, `security`,
  `language`, `testing`).
- Vega, componentes e tokens: <https://github.com/Ishtar-Sink/Vega>
- Identidade do ecossistema:
  <https://github.com/Ishtar-Sink/.github/blob/main/docs/identidade-ecossistema.md>
- Mayer et al. (2017), segmentação em lições multimídia:
  <https://par.nsf.gov/servlets/purl/10061485>
- Spanjers, van Gog e van Merriënboer (2012), segmentação de exemplos resolvidos:
  <https://cris.maastrichtuniversity.nl/en/publications/segmentation-of-worked-examples-effects-on-cognitive-load-and-lea/>
- Princípio do exemplo resolvido e esmaecimento (Cambridge Handbook of Multimedia
  Learning):
  <https://resolve-he.cambridge.org/core/books/cambridge-handbook-of-multimedia-learning/worked-example-principle-in-multimedia-learning/CDECDB094C169A37A79F589994C8F641>
- Efeito de reversão por especialidade: <https://en.wikipedia.org/wiki/Expertise_reversal_effect>
- Wisniewski, Zierer e Hattie (2020), "The Power of Feedback Revisited", Frontiers in
  Psychology (meta-análise sobre feedback).
- Roediger e Karpicke (2006), "Test-Enhanced Learning", Psychological Science (prática de
  recuperação).
- Khan Academy, dicas e rationales: <https://blog.khanacademy.org/?p=963>
- WCAG 2.2, tamanho mínimo de alvo (2.5.8): <https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html>
- WCAG 2.2, tempo ajustável (2.2.1): <https://www.w3.org/WAI/WCAG22/Understanding/timing-adjustable.html>
- Temml, LaTeX para MathML: <https://github.com/ronkok/Temml>
- `math-core`, LaTeX para MathML em Rust: <https://docs.rs/crate/math-core/latest>
- MathML nativo nos navegadores:
  <https://www.fondazionelia.org/en/research-and-development/we-finally-have-mathematical-formulas-natively-accessible-in-all-major-browsers/>
