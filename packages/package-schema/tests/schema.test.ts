import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { Ajv2020 } from 'ajv/dist/2020.js';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { schemas } from '../src/index.js';

const sampleDir = join(import.meta.dirname, '..', '..', '..', 'fixtures', 'sample-package');

function buildAjv(): Ajv2020 {
  const ajv = new Ajv2020({ allErrors: true, strict: true });
  for (const schema of Object.values(schemas)) ajv.addSchema(schema);
  return ajv;
}

function readYaml(relative: string): Record<string, unknown> {
  return parse(readFileSync(join(sampleDir, relative), 'utf8')) as Record<string, unknown>;
}

function clone<T>(value: T): T {
  return structuredClone(value);
}

function isValid(schemaId: string, data: unknown): boolean {
  const validate = buildAjv().getSchema(schemaId);
  if (!validate) throw new Error(`schema ausente: ${schemaId}`);
  return validate(data) as boolean;
}

describe('package schema v1', () => {
  it('accepts every file of the sample package', () => {
    const ajv = buildAjv();
    const manifest = JSON.parse(readFileSync(join(sampleDir, 'manifest.json'), 'utf8')) as unknown;
    expect(ajv.getSchema('manifest.schema.json')?.(manifest)).toBe(true);
    const folders: [string, string][] = [
      ['themes', 'theme.schema.json'],
      ['lessons', 'lesson.schema.json'],
      ['questions', 'question.schema.json'],
      ['cards', 'card.schema.json'],
      ['essays', 'essay.schema.json'],
      ['mock-exams', 'mock-exam.schema.json'],
    ];
    for (const [folder, schemaId] of folders) {
      for (const file of readdirSync(join(sampleDir, folder))) {
        const validate = ajv.getSchema(schemaId);
        const ok = validate?.(readYaml(`${folder}/${file}`));
        expect(ok, `${folder}/${file}: ${JSON.stringify(validate?.errors)}`).toBe(true);
      }
    }
  });

  it('rejects a question without answer', () => {
    const question = clone(readYaml('questions/divisao-001.yaml'));
    delete question['answer'];
    expect(isValid('question.schema.json', question)).toBe(false);
  });

  it('rejects a question with four options', () => {
    const question = clone(readYaml('questions/divisao-001.yaml'));
    (question['options'] as unknown[]).pop();
    expect(isValid('question.schema.json', question)).toBe(false);
  });

  it('rejects a question with two hints', () => {
    const question = clone(readYaml('questions/divisao-001.yaml'));
    (question['hints'] as unknown[]).pop();
    expect(isValid('question.schema.json', question)).toBe(false);
  });

  it('rejects an unknown lesson block type', () => {
    const lesson = clone(readYaml('lessons/divisao-na-chave.yaml'));
    (lesson['blocks'] as Record<string, unknown>[])[0] = { type: 'video', body: 'x' };
    expect(isValid('lesson.schema.json', lesson)).toBe(false);
  });

  it('rejects provenance outside the four values', () => {
    const card = clone(readYaml('cards/divisao-001.yaml'));
    card['provenance'] = 'copied';
    expect(isValid('card.schema.json', card)).toBe(false);
  });

  it('rejects a manifest with another schema_version', () => {
    const manifest = JSON.parse(readFileSync(join(sampleDir, 'manifest.json'), 'utf8')) as Record<
      string,
      unknown
    >;
    manifest['schema_version'] = '2.0.0';
    expect(isValid('manifest.schema.json', manifest)).toBe(false);
  });

  it('rejects column arithmetic with a dot as decimal separator', () => {
    const lesson = clone(readYaml('lessons/divisao-na-chave.yaml'));
    const block = (lesson['blocks'] as Record<string, unknown>[]).find(
      (b) => b['type'] === 'column_arithmetic',
    );
    if (!block) throw new Error('bloco ausente');
    block['left'] = '2.5';
    expect(isValid('lesson.schema.json', lesson)).toBe(false);
  });
});
