import { readFileSync } from 'node:fs';
import { join } from 'node:path';

export type SchemaName =
  'common' | 'manifest' | 'theme' | 'lesson' | 'question' | 'card' | 'essay' | 'mock-exam';

const NAMES: SchemaName[] = [
  'common',
  'manifest',
  'theme',
  'lesson',
  'question',
  'card',
  'essay',
  'mock-exam',
];

const schemaDir = join(import.meta.dirname, '..', 'schema', 'v1');

function readSchema(name: SchemaName): Record<string, unknown> {
  return JSON.parse(readFileSync(join(schemaDir, `${name}.schema.json`), 'utf8')) as Record<
    string,
    unknown
  >;
}

export const schemas = Object.fromEntries(NAMES.map((name) => [name, readSchema(name)])) as Record<
  SchemaName,
  Record<string, unknown>
>;
