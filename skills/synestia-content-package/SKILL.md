---
name: synestia-content-package
description: Gera pacotes de conteúdo do Synestia válidos pelo schema v1 (temas, lições, questões, cartões, propostas de redação e simulados), a partir de um tema ou de um material fornecido.
---

# Pacote de conteúdo do Synestia

## Quando usar

Use quando a pessoa pedir um pacote de conteúdo do Synestia: um tema com lições, questões, cartões, propostas de redação ou simulados, a partir de um assunto ou de um material que ela fornecer. O resultado é uma pasta que o validador aceita e que depois vira um `.zip` para importar.

## Estrutura do pacote

```text
<pasta>/
  manifest.json
  themes/<id>.yaml
  lessons/<id>.yaml
  questions/<id>.yaml
  cards/<id>.yaml
  essays/<id>.yaml
  mock-exams/<id>.yaml
  media/<nome>.webp
```

O nome de cada arquivo é igual ao `id` do item. Todo `id` casa com `^[a-z0-9][a-z0-9-]{0,63}$`. O `manifest.json` declara a versão do schema:

```json
{
  "schema_version": "1.0.0",
  "package_id": "synestia-exemplo",
  "version": "1.0.0",
  "title": "Pacote de exemplo do Synestia",
  "license": "CC-BY-4.0",
  "source": "Synestia (autoral)"
}
```

## Campos por arquivo

Há um pacote completo em `fixtures/sample-package/`; copie o formato dele.

Tema (`themes/matematica-basica.yaml`), com ao menos um tópico:

```yaml
id: matematica-basica
title: Matemática básica
order: 0
topics:
  - id: divisao
    title: Divisão
    summary: Dividir é repartir em partes iguais.
    order: 0
```

Lição (`lessons/divisao-na-chave.yaml`), com `provenance` e ao menos um bloco. Os 8 tipos de bloco:

- `step`: `title?`, `body`.
- `check`: `prompt`, `options` (2 a 5 itens `{id: A..E, text}`), `answer`, `why` (explica o erro).
- `everyday`: `body` (o exemplo do dia a dia).
- `column_arithmetic`: `operation` (`divide`, `multiply`, `add` ou `subtract`), `left` e `right` como texto com vírgula decimal, como `"287"` ou `"2,5"`.
- `formula`: `latex`, `caption?`.
- `pitfall`: `body` (o erro comum).
- `media`: `kind: image` com `src: media/<nome>.webp` e `alt`, ou `kind: table` com `caption`, `header` e `rows`.
- `your_turn`: `prompt`, `answer`, `explanation?`.

```yaml
id: divisao-na-chave
topic: divisao
title: Divisão na chave
order: 0
provenance: authored
blocks:
  - type: step
    title: Monte a conta
    body: Escreva o dividendo dentro da chave e o divisor do lado de fora.
  - type: column_arithmetic
    operation: divide
    left: "287"
    right: "11"
  - type: formula
    latex: \frac{287}{11} = 26 + \frac{1}{11}
  - type: media
    kind: image
    src: media/tabuada-do-2.webp
    alt: Tabuada do 2
  - type: your_turn
    prompt: Calcule 96 ÷ 4.
    answer: "24"
```

Questão (`questions/divisao-001.yaml`): exatamente 5 alternativas, `source` e `year` obrigatórios, `hints` opcionais (exatamente 3).

```yaml
id: divisao-001
topic: divisao
statement: Uma turma de 287 alunos será dividida em grupos de 11. Quantos grupos completos se formam?
options:
  - { id: A, text: "24" }
  - { id: B, text: "25" }
  - { id: C, text: "26" }
  - { id: D, text: "27" }
  - { id: E, text: "28" }
answer: C
hints:
  - O enunciado pede grupos completos.
  - A conta é 287 dividido por 11.
  - 11 vezes 26 dá 286, e sobra 1.
solution_lines:
  - text: Divida 287 por 11.
    why: Cada grupo tem 11 alunos.
source: Synestia (autoral)
year: 2026
provenance: authored
```

Cartão (`cards/divisao-001.yaml`):

```yaml
id: divisao-001
topic: divisao
front: Como se chama o número que é dividido?
back: O dividendo.
provenance: authored
```

Proposta de redação (`essays/proposta-001.yaml`):

```yaml
id: proposta-001
title: A importância de estudar com constância
prompt: Escreva uma dissertação argumentativa sobre estudar um pouco todos os dias.
support_texts:
  - { title: Texto de apoio, body: Estudar um pouco por dia ajuda a fixar o conteúdo., source: Synestia (autoral) }
min_lines: 18
max_lines: 30
provenance: authored
```

Simulado (`mock-exams/simulado-curto.yaml`): toda `area` usada precisa ter peso em `area_weights`.

```yaml
id: simulado-curto
title: Simulado curto de divisão
duration_minutes: 20
questions:
  - { question: divisao-001, area: matematica }
area_weights:
  matematica: 1
provenance: authored
```

## Regras

- Todo item gerado por IA leva `provenance: ai_unreviewed`; só quem revisou muda para `ai_reviewed`.
- Toda questão tem `source` e `year`.
- Nenhuma questão de prova oficial entra sem licença que permita o uso; sem licença, escreva questões autorais.
- Questão com exatamente 5 alternativas (`A` a `E`).
- Dicas: exatamente 3, na ordem enunciado, qual conta e a conta.
- `solution_lines` com `why` em cada linha que tiver um motivo a explicar.
- Números com vírgula decimal (`"2,5"`), nunca com ponto.
- Mídia só WebP ou AVIF, sempre com `alt`.
- Tudo em português do Brasil.

## Passos

1. Escreva os arquivos numa pasta, seguindo a estrutura acima.
2. Rode `node packages/package-schema/dist/cli.js <pasta>` (antes, `pnpm --filter @synestia/package-schema build`).
3. Corrija cada linha `<arquivo>#<caminho>: <motivo>` até a saída ser `pacote válido`.
4. Só então compacte: `cd <pasta> && zip -r ../<package_id>-<version>.zip .`

## Mudanças no schema

Mudou o schema em `packages/package-schema/schema/v1/`? Suba a versão (`schema_version` e `SCHEMA_VERSION`) e atualize esta skill na mesma tarefa ([project/development-methodology-03]).
