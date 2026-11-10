### Concluída quando

- [ ] Cada passo da conta armada mostra o algarismo ativo destacado e tem o texto equivalente lido pelo leitor de tela, anunciado ao avançar (RF-35, CT-21).

  > Como comprovar: abrir `column-arithmetic-tests.txt` e ver `✓` em `marks the active digits of the step`, `exposes the spoken text as the figure caption` e `announces each step in a polite live region`.

- [ ] A grade mostra as marcas do motor (traço, resto, riscado e vírgula), e o divisor e o quociente parcial ficam na chave (RF-35).

  > Como comprovar: ver `✓` em `draws the marks of each cell` e `shows the divisor and the partial quotient on a division` em `column-arithmetic-tests.txt`.

- [ ] A tabuada do divisor fica fechada e abre sob demanda, só na divisão (RF-37).

  > Como comprovar: ver `✓` em `starts closed and opens on demand` e `offers the divisor table only on a division`, e a tabuada aberta no print `treinar-contas-passos-360.png`.

- [ ] A tela "Treinar contas" aceita uma conta digitada e a conduz pelos passos do motor (RF-36, CT-22).

  > Como comprovar: ver `✓` em `walks through 15 ÷ 2,5 with the engine steps` e conferir no print `treinar-contas-passos-360.png` a divisão na chave com "Passo 3 de N".

- [ ] A divisão por zero é explicada em tom informativo, sem abrir passos (CB-09, CT-22).

  > Como comprovar: ver `✓` em `explains division by zero without opening steps` e o print `treinar-contas-divisao-por-zero-1280.png` com o aviso azul e nenhuma grade.

- [ ] A tela tem os estados vazio (com texto explicativo), carregando e de conta não entendida (persona, RF-68).

  > Como comprovar: ver os prints `treinar-contas-vazio-360.png` e `treinar-contas-carregando-360.png` e `✓` em `explains an expression it cannot read`.

- [ ] A tela funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violações do axe.

  > Como comprovar: o comando de print termina sem falha (ele confere axe e largura) e os prints de 360 e 1280 px, claro e escuro, mostram a conta inteira sem corte lateral.

- [ ] Typecheck e lint do app sem erro nem warning, e os testes da base e do motor continuam passando.

  > Como comprovar: rodar a Verificação e ver código de saída 0, e o baseline sem linha a menos.
