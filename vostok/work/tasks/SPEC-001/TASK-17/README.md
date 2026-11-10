# TASK-17: Conta armada e Treinar contas

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 4
- **Dependências:** TASK-03

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Conta armada e Treinar contas
- **Tipo:** historia
- **Descrição:** `ColumnArithmetic` com texto equivalente, tabuada sob demanda e a tela de entrada livre.
- **Critérios de aceite:**
  - [ ] Cada passo da conta armada mostra o algarismo ativo destacado e tem o texto equivalente lido pelo leitor de tela, anunciado ao avançar (RF-35, CT-21).
  - [ ] A grade mostra as marcas do motor (traço, resto, riscado e vírgula), e o divisor e o quociente parcial ficam na chave (RF-35).
  - [ ] A tabuada do divisor fica fechada e abre sob demanda, só na divisão (RF-37).
  - [ ] A tela "Treinar contas" aceita uma conta digitada e a conduz pelos passos do motor (RF-36, CT-22).
  - [ ] A divisão por zero é explicada em tom informativo, sem abrir passos (CB-09, CT-22).
  - [ ] A tela tem os estados vazio (com texto explicativo), carregando e de conta não entendida (persona, RF-68).
  - [ ] A tela funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violações do axe.
  - [ ] Typecheck e lint do app sem erro nem warning, e os testes da base e do motor continuam passando.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-03
