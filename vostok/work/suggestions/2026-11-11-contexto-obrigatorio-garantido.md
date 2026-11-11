---
type: feature
issue: 13
title: "[harness-feature] Garantir que o contexto obrigatório chegue inteiro ao agente e volte depois de uma compactação"
created_at: 2026-11-11T12:23:38Z
---

<!-- Sugestão de recurso novo para o harness Vostok (CLI, skills, regras, templates e
     configuração distribuídos), não do projeto do usuário. Use só dados do harness: troque
     caminhos, nomes, trechos de código e saídas do projeto por exemplos neutros e mascare
     segredos. Valide com `vostok suggest check <arquivo>`. Comentários como este não vão para
     a issue. -->

## Versão

- vostok 0.5.3
- Linux 6.18 (WSL2)
- Ferramenta do agente: Claude Code (a necessidade vale também para Cursor e Codex)

## Problema ou necessidade

O contexto obrigatório (`vostok context load`) é o que faz o agente seguir o harness: regras do agente e do projeto, templates de resposta, persona e catálogo de skills. Hoje a única garantia de que ele chega ao agente é uma instrução em texto no arquivo de roteamento (`AGENTS.md`: "Execute `vostok context load` para carregar o contexto obrigatório"). Nada no harness confere se o agente rodou o comando, se leu a saída ou se o contexto continua na conversa.

Numa sessão longa real, com o Claude Code:

1. O agente rodou `vostok context load` 17 vezes. Em 11 delas descartou a saída (`>/dev/null`) e em 4 filtrou (`| head`, `| wc -c`), para economizar contexto, supondo que as regras já estavam carregadas.
2. A conversa foi compactada 2 vezes. Depois da compactação, o resumo não trouxe as regras, e o agente não rodou o comando de novo. Passou a descumprir uma regra de projeto carregada no contexto obrigatório (como perguntar ao usuário), e o usuário só percebeu pelo comportamento.
3. O `vostok context load --skill <nome>`, que as skills pedem no primeiro passo, traz só o contexto adicional da skill, não o obrigatório. O agente carregar o contexto de uma skill dá a impressão de estar em dia, mas não recupera as regras perdidas.
4. Mesmo sem descarte, a saída inteira (cerca de 35 KB num projeto com 18 skills, dos quais mais da metade é o catálogo) passa do limite de saída inline da ferramenta. O Claude Code grava a saída num arquivo e mostra ao agente só uma prévia de 2 KB; ler o resto depende de o agente abrir o arquivo.

Por que importa: o harness todo parte da premissa de que o agente conhece as regras. Quando elas somem em silêncio, o agente segue trabalhando como se nada tivesse mudado, e uma instrução em texto ("leia a saída", "não descarte") pode ser esquecida ou perdida na mesma compactação que apagou as regras. A garantia precisa vir do harness, de forma determinística, e não da memória do agente.

## Recurso proposto

A forma fica a critério do harness. As necessidades são:

1. **Chegada garantida:** o contexto obrigatório chega inteiro ao agente no início de toda sessão, sem depender de o agente escolher rodar o comando e ler a saída.
2. **Recuperação depois de compactação:** depois de uma compactação (ou de limpar e retomar a conversa), o contexto obrigatório volta sem depender do agente lembrar.
3. **Sem descarte nem filtro:** o agente não consegue descartar, filtrar ou truncar a saída do contexto obrigatório, ou o harness detecta quando isso acontece.
4. **Equilíbrio com o consumo de contexto:** o contexto não é repetido sem necessidade (por exemplo, a cada mensagem ou a cada skill), e o volume que entra em cada recarga é o mínimo que mantém as regras valendo. Um contexto tão grande que a ferramenta corta ou manda para arquivo deixa de ser garantia.
5. **Configurado na inicialização:** a inicialização do harness (`vostok init` / `init-harness`) já deixa isso configurado para a ferramenta em uso (`harness.tool`), versionado no projeto, sem passo manual do usuário. O `vostok update` mantém a configuração em dia.
6. **Outras ferramentas:** investigar os mecanismos equivalentes no Cursor e no Codex (e nas outras de `harness.tool`) e aplicar o mesmo nível de garantia em cada uma; onde a ferramenta não tiver mecanismo, documentar a lacuna e o que o harness faz em troca.

## Exemplo de uso

```text
$ vostok init            # ferramenta: claude-code
...
Contexto obrigatório: carregado pela ferramenta no início da sessão e depois de cada compactação.
```

Numa sessão já em andamento, depois de uma compactação automática, o agente volta a ter as regras do agente e do projeto e os templates de resposta sem rodar nada. Um comando que descarta a saída do contexto obrigatório, como `vostok context load > /dev/null`, é impedido ou sinalizado, com o motivo.

## Alternativas consideradas

- **Contorno usado hoje, local ao projeto (Claude Code):** dois hooks em `.claude/settings.json`, um de início de sessão que roda `vostok context load` e injeta a saída, e um antes de cada comando de shell que nega `vostok context load` com a saída redirecionada, num pipe ou capturada numa variável. Funciona só para o Claude Code, fica fora do harness, não é criado pela inicialização e cada projeto precisaria repetir.
- **Regra de projeto em texto** ("leia a saída e rode de novo depois de compactar"): ajuda, mas é carregada pelo próprio contexto que se perde e não é determinística.
- **Só instrução no `AGENTS.md`:** é o que existe hoje e não evitou o problema.
