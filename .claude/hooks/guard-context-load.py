#!/usr/bin/env python3
# Hook PreToolUse (Bash): nega `vostok context load` com a saída descartada ou filtrada.
# O contexto obrigatório do harness só vale se o agente lê a saída inteira
# ([project/interaction-06]). Redirecionar (>, >>, &>), mandar para um pipe (|) ou
# capturar numa variável ($(...), crases) esconde as regras do agente.
import json
import re
import sys

# Só na posição de comando (início, depois de um separador ou dentro de $(...) e crases):
# a frase citada num texto, como em `echo "..."` ou `grep "..."`, não conta.
COMMAND_PATTERN = re.compile(r"(?:^|[;&|(`\n])\s*(vostok\s+context\s+load\b)")
# Separadores que encerram o comando: o que vem depois já é outro comando.
SEPARATOR_PATTERN = re.compile(r"&&|\|\||;|\n")
# Junta o stderr no stdout, sem descartar nada.
HARMLESS_REDIRECT = "2>&1"


def find_violation(command: str) -> str | None:
    for match in COMMAND_PATTERN.finditer(command):
        before = command[: match.start(1)]
        tail = command[match.end() :]
        separator = SEPARATOR_PATTERN.search(tail)
        segment = tail[: separator.start()] if separator else tail
        segment = segment.replace(HARMLESS_REDIRECT, "")
        if ">" in segment:
            return "a saída é redirecionada"
        if "|" in segment:
            return "a saída vai para um pipe"
        # Dentro de $(...) aberto ou entre crases, a saída vira valor e não chega ao agente.
        open_subshell = before.rfind("$(")
        inside_subshell = open_subshell >= 0 and ")" not in before[open_subshell:]
        inside_backticks = before.count("`") % 2 == 1
        if inside_subshell or inside_backticks:
            return "a saída é capturada numa variável"
    return None


def main() -> None:
    payload = json.load(sys.stdin)
    command = payload.get("tool_input", {}).get("command", "")
    reason = find_violation(command)
    if reason is None:
        return
    print(
        json.dumps(
            {
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "deny",
                    "permissionDecisionReason": (
                        f"Bloqueado: no `vostok context load`, {reason}. O contexto obrigatório "
                        "precisa ser lido inteiro ([project/interaction-06]). Rode o comando sem "
                        "redirecionar, filtrar ou capturar a saída; se ela for salva em arquivo "
                        "por ser longa, leia o arquivo inteiro."
                    ),
                }
            },
            ensure_ascii=False,
        )
    )


if __name__ == "__main__":
    main()
