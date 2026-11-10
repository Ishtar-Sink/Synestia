# Synestia

Ferramenta de estudos com tutor, que roda na sua máquina. Você escolhe um tema, novo ou esquecido há anos, e aprende em passos pequenos: o tutor pergunta em vez de entregar a resposta pronta, não pula a conta intermediária e acompanha o que já ficou firme e o que ainda precisa voltar.

Faz parte do ecossistema [Ishtar Sink](https://github.com/Ishtar-Sink): código aberto (AGPL-3.0), pensado para autohospedagem, sem conta, sem plano pago e sem telemetria. O seu progresso fica em arquivos JSON e Markdown na sua pasta, legíveis e editáveis.

> **Em desenvolvimento.** Este repositório ainda não tem código. O que está descrito abaixo é o que a ferramenta deve fazer.

## O que ele faz

- **Tutor socrático.** Cada problema é quebrado em perguntas curtas: o que está sendo pedido, em linguagem do dia a dia; qual é o passo de base; e a sua tentativa no primeiro passo, com ajuda se você travar. A resposta final vem por último.
- **Sem pular etapas.** Nenhuma explicação supõe que você já sabe fazer o passo do meio. Se a solução depende de algo mais básico, o tutor desce até lá e mostra como se faz.
- **Ajuda em níveis antes do gabarito.** Toda questão tem três dicas, em ordem: traduzir o enunciado, mostrar qual é a base que resolve e, por fim, a resolução linha por linha.
- **Caderno de erros.** Onde você travou fica registrado com o motivo, para que o mesmo tropeço não passe despercebido.
- **Revisão espaçada.** O que você errou volta depois de 1, 3 e 7 dias, até fixar.
- **Missão do dia e contagem regressiva** quando o estudo tem uma data-alvo, como uma prova.
- **Comandos de estudo no Claude Code**, como `/aula` (sessão guiada sobre a meta do dia) e `/simulado` (bateria cronometrada com diagnóstico), que leem e atualizam o seu progresso.

## Primeiro tema

O primeiro tema é a preparação para um vestibular, começando pela matemática do ensino fundamental feita à mão (tabuada, divisão na chave, frações e porcentagem) e chegando ao conteúdo da prova, com redação e simulados a partir de provas anteriores. A ideia é que outros temas entrem depois, inclusive assuntos que você está aprendendo pela primeira vez.

## Como funciona

- **Tutor:** o [Claude Code](https://claude.com/claude-code), guiado por um `CLAUDE.md` que define o comportamento pedagógico, e por comandos em `.claude/commands/`.
- **Painel local:** uma aplicação web em Python com a missão do dia, os exercícios interativos, os flashcards da revisão espaçada e a contagem regressiva.
- **Estado em arquivos:** `estado/progresso.json` guarda o domínio de 0 a 5 de cada tópico e o histórico de erros; `estado/caderno_de_erros.md` guarda onde e por que você travou. O tutor e o painel leem e escrevem os mesmos arquivos.

O que você conversa com o tutor passa pela API da Anthropic, porque é o Claude que conduz as aulas. O progresso e os arquivos do tema ficam na sua máquina.

## Sobre o nome

Synestia é o anel de rocha vaporizada que se formou depois da colisão que deu origem à Lua. A Lua não surgiu pronta: foi se condensando dele aos poucos, grão por grão. O Synestia forma o conhecimento do mesmo jeito, camada por camada, cada uma presa à anterior.

## Licença

[AGPL-3.0](LICENSE).
