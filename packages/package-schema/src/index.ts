export const SCHEMA_VERSION = '1.0.0';

export { schemas, type SchemaName } from './schemas.js';
export type { Card } from './generated/card.schema.js';
export type { Essay } from './generated/essay.schema.js';
export type { Lesson } from './generated/lesson.schema.js';
export type { Manifest } from './generated/manifest.schema.js';
export type { MockExam } from './generated/mock-exam.schema.js';
export type { Question } from './generated/question.schema.js';
export type { Theme } from './generated/theme.schema.js';
export { validatePackageDir } from './validate/validate-package.js';
export type { PackageCounts, PackageIssue, ValidationResult } from './validate/types.js';
