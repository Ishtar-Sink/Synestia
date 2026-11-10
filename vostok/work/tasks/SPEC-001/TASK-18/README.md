# TASK-18: Fórmulas com KaTeX

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 3
- **Dependências:** TASK-05

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Fórmulas com KaTeX
- **Tipo:** tarefa
- **Descrição:** `MathFormula` com HTML e MathML, carregado só nas telas com fórmula, e o plugin do `Prose`.
- **Critérios de aceite:**
  - [ ] O `MathFormula` renderiza fórmulas com KaTeX em HTML e MathML, em linha e em bloco (RF-38).
  - [ ] O KaTeX só é carregado nas telas com fórmula e fica fora do pacote da primeira tela (RF-38, CT-23).
  - [ ] O `MathProse` estende o `Prose` da Vega com `$...$` e `$$...$$`, sem afrouxar a sanitização, e mantém os blocos de código comuns.
  - [ ] Os estados da fórmula estão cobertos: o TeX aparece enquanto o KaTeX carrega e quando ele falha, e um TeX inválido aparece em tom neutro.
  - [ ] A 360 px, uma fórmula longa rola dentro do próprio bloco, sem rolagem horizontal da página, e as telas passam no axe nos dois temas.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-05
