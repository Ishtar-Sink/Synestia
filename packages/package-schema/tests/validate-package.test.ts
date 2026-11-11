import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { parse, stringify } from 'yaml';
import { validatePackageDir } from '../src/index.js';

const sampleDir = join(import.meta.dirname, '..', '..', '..', 'fixtures', 'sample-package');
const created: string[] = [];

async function copySample(): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), 'synestia-pkg-'));
  created.push(dir);
  await cp(sampleDir, dir, { recursive: true });
  return dir;
}

async function editYaml(
  file: string,
  change: (data: Record<string, unknown>) => void,
): Promise<void> {
  const data = parse(await readFile(file, 'utf8')) as Record<string, unknown>;
  change(data);
  await writeFile(file, stringify(data));
}

afterEach(async () => {
  await Promise.all(created.splice(0).map((dir) => rm(dir, { recursive: true, force: true })));
});

describe('validatePackageDir', () => {
  it('validates the sample package with the item counts', async () => {
    const result = await validatePackageDir(sampleDir);
    expect(result.issues).toEqual([]);
    expect(result.ok).toBe(true);
    expect(result.counts).toEqual({
      themes: 1,
      topics: 2,
      lessons: 1,
      questions: 2,
      cards: 3,
      essays: 1,
      mockExams: 1,
    });
  });

  it('reports the path and the reason of the single invalid item', async () => {
    const dir = await copySample();
    await editYaml(join(dir, 'questions', 'divisao-001.yaml'), (q) => {
      delete q['answer'];
    });
    const result = await validatePackageDir(dir);
    expect(result.ok).toBe(false);
    expect(result.issues.map((i) => i.path)).toEqual(['questions/divisao-001.yaml#/answer']);
    expect(result.issues[0]?.reason).toContain('answer');
  });

  it('reports a lesson referencing a missing topic', async () => {
    const dir = await copySample();
    await editYaml(join(dir, 'lessons', 'divisao-na-chave.yaml'), (l) => {
      l['topic'] = 'inexistente';
    });
    const result = await validatePackageDir(dir);
    expect(result.ok).toBe(false);
    expect(result.issues).toHaveLength(1);
    expect(result.issues[0]?.path).toBe('lessons/divisao-na-chave.yaml#/topic');
  });

  it('reports a mock exam area without weight', async () => {
    const dir = await copySample();
    await editYaml(join(dir, 'mock-exams', 'simulado-curto.yaml'), (m) => {
      m['area_weights'] = { portugues: 1 };
    });
    const result = await validatePackageDir(dir);
    expect(result.ok).toBe(false);
    expect(result.issues.map((i) => i.path)).toContain(
      'mock-exams/simulado-curto.yaml#/questions/0/area',
    );
  });

  it('reports media whose content is not webp or avif', async () => {
    const dir = await copySample();
    await writeFile(join(dir, 'media', 'tabuada-do-2.webp'), 'not an image at all');
    const result = await validatePackageDir(dir);
    expect(result.ok).toBe(false);
    expect(result.issues.map((i) => i.path)).toContain('media/tabuada-do-2.webp');
  });

  it('reports a file name different from the item id', async () => {
    const dir = await copySample();
    await editYaml(join(dir, 'cards', 'divisao-001.yaml'), (c) => {
      c['id'] = 'outro-id';
    });
    const result = await validatePackageDir(dir);
    expect(result.ok).toBe(false);
    expect(result.issues.map((i) => i.path)).toContain('cards/divisao-001.yaml#/id');
  });
});
