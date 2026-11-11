#!/usr/bin/env bash
# Hook SessionStart (startup, resume, clear, compact): injeta o contexto obrigatório do
# harness. Assim as regras voltam à conversa mesmo depois de uma compactação, sem depender
# de o agente lembrar de rodar `vostok context load` ([project/interaction-06]).
cd "${CLAUDE_PROJECT_DIR:-$(dirname "$0")/../..}" || exit 0

if ! output="$(vostok context load 2>&1)"; then
  echo "Falha ao carregar o contexto obrigatório pelo hook SessionStart. Rode \`vostok context load\` e leia a saída inteira antes de seguir."
  echo
  echo "$output"
  exit 0
fi

echo "Contexto obrigatório do harness, carregado pelo hook SessionStart. Ele já vale para esta sessão: não é preciso rodar \`vostok context load\` de novo agora."
echo
echo "$output"
