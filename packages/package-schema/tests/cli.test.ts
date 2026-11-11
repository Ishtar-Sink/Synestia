import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { parse, stringify } from 'yaml';
import { runCli } from '../src/cli.js';

const sampleDir = join(import.meta.dirname, '..', '..', '..', 'fixtures', 'sample-package');
const created: string[] = [];

function memoryIo(): { out: string[]; err: string[]; io: Parameters<typeof runCli>[1] } {
  const out: string[] = [];
  const err: string[] = [];
  return { out, err, io: { out: (l) => out.push(l), err: (l) => err.push(l) } };
}

afterEach(async () => {
  await Promise.all(created.splice(0).map((dir) => rm(dir, { recursive: true, force: true })));
});

describe('runCli', () => {
  it('exits with 0 and prints the counts for a valid package', async () => {
    const { out, io } = memoryIo();
    const code = await runCli([sampleDir], io);
    expect(code).toBe(0);
    expect(out).toEqual([
      `pacote válido: ${sampleDir}`,
      'temas: 1, tópicos: 2, lições: 1, questões: 2, cartões: 3, propostas: 1, simulados: 1',
    ]);
  });

  it('exits with 1 and prints one line per issue', async () => {
    const dir = await mkdtemp(join(tmpdir(), 'synestia-cli-'));
    created.push(dir);
    await cp(sampleDir, dir, { recursive: true });
    const file = join(dir, 'questions', 'divisao-001.yaml');
    const question = parse(await readFile(file, 'utf8')) as Record<string, unknown>;
    delete question['answer'];
    await writeFile(file, stringify(question));
    const { out, err, io } = memoryIo();
    const code = await runCli([dir], io);
    expect(code).toBe(1);
    const lines = [...out, ...err];
    expect(lines[0]).toBe('pacote inválido: 1 problema(s)');
    expect(lines).toHaveLength(2);
    expect(lines[1]).toMatch(/^questions\/divisao-001\.yaml#\/answer: /);
  });
});
