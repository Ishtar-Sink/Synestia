### Concluída quando

- [x] O motor resolve a divisão na chave com resto, seguindo as 4 perguntas: 287 ÷ 11 dá 26, com resto 1 (RF-33, CT-19).

  > Como comprovar: abrir `motor-divisao.txt` e ver aprovado o teste `287 ÷ 11 follows the four questions and gives 26 remainder 1`.

- [x] O motor escreve o zero intermediário no quociente: 208 ÷ 2 dá 104, e não 14 (RF-33, CB-06).

  > Como comprovar: em `motor-divisao.txt`, ver aprovado `208 ÷ 2 writes the intermediate zero and gives 104`.

- [x] Com vírgula no divisor, o motor iguala as casas e tira as vírgulas antes de dividir: 15 ÷ 2,5 vira 150 ÷ 25 e dá 6 (RF-33, CB-07).

  > Como comprovar: em `motor-divisao.txt`, ver aprovado `15 ÷ 2,5 equalizes the decimal places and solves 150 ÷ 25 = 6`.

- [x] Quando acabam os algarismos e sobra resto, o motor põe a vírgula no quociente e acrescenta o zero: 15 ÷ 2 dá 7,5 (RF-33, CB-08).

  > Como comprovar: em `motor-divisao.txt`, ver aprovado `15 ÷ 2 places the comma and appends a zero to give 7,5`.

- [x] Numa dízima, o motor para em 2 casas por padrão e o último passo avisa que a conta continua: 10 ÷ 3 dá 3,33 (RF-33, CB-10, CT-19).

  > Como comprovar: em `motor-divisao.txt`, ver aprovados `10 ÷ 3 stops at 2 decimal places with 3,33 and warns` e `max_decimal_places changes where a repeating decimal stops`; em `motor-entrada-e-textos.txt`, ver aprovado `uses 2 decimal places by default`.

- [x] O motor calcula a multiplicação, a soma e a subtração em colunas, inclusive com vírgula: 3,5 × 2,5 dá 8,75, 1.036 + 287 dá 1.323 e 1.000 − 287 dá 713 (RF-34, CT-20).

  > Como comprovar: abrir `motor-outras-operacoes.txt` e ver aprovados os três testes com esses números no nome, sem nenhum `×` de falha.

- [x] Todo passo calculado tem um texto falado em pt-br, e a entrada inválida, como a divisão por zero, é recusada com um código estável (RF-33, RF-34).

  > Como comprovar: abrir `motor-entrada-e-textos.txt` e ver aprovados `every spoken_text_key renders in pt-br without missing params` e `rejects division by zero with division_by_zero`.

- [x] O motor é TypeScript puro, sem React, sem warnings de lint e de tipos, e sem quebrar os testes do app.

  > Como comprovar: rodar a Verificação e ver o ESLint e o `tsc` sem nenhuma mensagem, e os testes de `src/app` iguais ao baseline; procurar `from 'react'` na pasta do motor e não achar nada.
