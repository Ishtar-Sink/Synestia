import { Ajv2020, type ErrorObject, type ValidateFunction } from 'ajv/dist/2020.js';
import addFormats from 'ajv-formats';
import { schemas } from '../schemas.js';
import { checkReferences } from './check-references.js';
import { type ItemKind, loadPackage, type LoadedPackage } from './load-package.js';
import { type PackageCounts, type PackageIssue, type ValidationResult } from './types.js';

let compiled: Ajv2020 | undefined;

function getAjv(): Ajv2020 {
  if (compiled) return compiled;
  const ajv = new Ajv2020({ allErrors: true, strict: true });
  addFormats.default(ajv);
  for (const schema of Object.values(schemas)) ajv.addSchema(schema);
  compiled = ajv;
  return ajv;
}

function errorPath(error: ErrorObject): string {
  const params = error.params as Record<string, unknown>;
  const extra =
    params['missingProperty'] ?? params['additionalProperty'] ?? params['unevaluatedProperty'];
  return typeof extra === 'string' ? `${error.instancePath}/${extra}` : error.instancePath;
}

function toIssues(file: string, errors: ErrorObject[] | null | undefined): PackageIssue[] {
  return (errors ?? []).map((error) => ({
    path: `${file}#${errorPath(error)}`,
    reason: error.message ?? 'inválido',
  }));
}

function validateWith(schemaId: string, file: string, data: unknown): PackageIssue[] {
  const validate: ValidateFunction | undefined = getAjv().getSchema(schemaId);
  if (!validate) throw new Error(`schema ausente: ${schemaId}`);
  return validate(data) ? [] : toIssues(file, validate.errors);
}

function countItems(pkg: LoadedPackage): PackageCounts {
  const count = (kind: ItemKind): number => pkg.items.filter((i) => i.kind === kind).length;
  const topics = pkg.items
    .filter((i) => i.kind === 'theme')
    .reduce((sum, i) => {
      const list = (i.data as { topics?: unknown } | null)?.topics;
      return sum + (Array.isArray(list) ? list.length : 0);
    }, 0);
  return {
    themes: count('theme'),
    topics,
    lessons: count('lesson'),
    questions: count('question'),
    cards: count('card'),
    essays: count('essay'),
    mockExams: count('mock-exam'),
  };
}

export async function validatePackageDir(dir: string): Promise<ValidationResult> {
  const pkg = await loadPackage(dir);
  const issues: PackageIssue[] = [...pkg.issues];
  if (pkg.manifest !== undefined) {
    issues.push(...validateWith('manifest.schema.json', 'manifest.json', pkg.manifest));
  }
  for (const item of pkg.items) {
    issues.push(...validateWith(`${item.kind}.schema.json`, item.path, item.data));
  }
  issues.push(...checkReferences(pkg));
  return { ok: issues.length === 0, issues, counts: countItems(pkg) };
}
