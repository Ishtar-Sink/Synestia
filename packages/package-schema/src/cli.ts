#!/usr/bin/env node
import { realpathSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { validatePackageDir } from './validate/validate-package.js';

export interface CliIo {
  out: (line: string) => void;
  err: (line: string) => void;
}

export async function runCli(argv: string[], io: CliIo): Promise<number> {
  const dir = argv[0];
  if (dir === undefined) {
    io.err('uso: synestia-validate-package <pasta>');
    return 2;
  }
  const result = await validatePackageDir(dir);
  if (result.ok) {
    const c = result.counts;
    io.out(`pacote válido: ${dir}`);
    io.out(
      `temas: ${String(c.themes)}, tópicos: ${String(c.topics)}, lições: ${String(c.lessons)}, ` +
        `questões: ${String(c.questions)}, cartões: ${String(c.cards)}, ` +
        `propostas: ${String(c.essays)}, simulados: ${String(c.mockExams)}`,
    );
    return 0;
  }
  io.out(`pacote inválido: ${String(result.issues.length)} problema(s)`);
  for (const issue of result.issues) io.out(`${issue.path}: ${issue.reason}`);
  return 1;
}

const entry = process.argv[1];
if (entry !== undefined && realpathSync(entry) === fileURLToPath(import.meta.url)) {
  process.exit(
    await runCli(process.argv.slice(2), {
      out: (line) => {
        console.log(line);
      },
      err: (line) => {
        console.error(line);
      },
    }),
  );
}
