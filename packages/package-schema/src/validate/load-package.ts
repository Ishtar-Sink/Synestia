import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { parse } from 'yaml';
import { type PackageIssue } from './types.js';

export const ITEM_FOLDERS = {
  themes: 'theme',
  lessons: 'lesson',
  questions: 'question',
  cards: 'card',
  essays: 'essay',
  'mock-exams': 'mock-exam',
} as const;

export type ItemKind = (typeof ITEM_FOLDERS)[keyof typeof ITEM_FOLDERS];

export interface LoadedItem {
  kind: ItemKind;
  path: string;
  data: unknown;
}

export interface LoadedMedia {
  path: string;
  bytes: Uint8Array;
}

export interface LoadedPackage {
  manifest: unknown;
  items: LoadedItem[];
  media: LoadedMedia[];
  issues: PackageIssue[];
}

async function listFiles(dir: string): Promise<string[]> {
  const entries = await readdir(dir, { withFileTypes: true });
  return entries
    .filter((e) => e.isFile())
    .map((e) => e.name)
    .sort();
}

async function listFolders(dir: string): Promise<string[]> {
  const entries = await readdir(dir, { withFileTypes: true });
  return entries.map((e) => (e.isDirectory() ? `${e.name}/` : e.name)).sort();
}

async function loadManifest(dir: string, issues: PackageIssue[]): Promise<unknown> {
  try {
    return JSON.parse(await readFile(join(dir, 'manifest.json'), 'utf8')) as unknown;
  } catch (error) {
    issues.push({ path: 'manifest.json', reason: `manifesto ilegível: ${String(error)}` });
    return undefined;
  }
}

async function loadFolder(
  dir: string,
  folder: string,
  kind: ItemKind,
  pkg: LoadedPackage,
): Promise<void> {
  let names: string[];
  try {
    names = await listFiles(join(dir, folder));
  } catch {
    return;
  }
  for (const name of names) {
    const path = `${folder}/${name}`;
    if (!name.endsWith('.yaml')) {
      pkg.issues.push({ path, reason: 'extensão inválida, esperado .yaml' });
      continue;
    }
    try {
      const data = parse(await readFile(join(dir, path), 'utf8')) as unknown;
      pkg.items.push({ kind, path, data });
    } catch (error) {
      pkg.issues.push({ path, reason: `YAML inválido: ${String(error)}` });
    }
  }
}

async function loadMedia(dir: string, pkg: LoadedPackage): Promise<void> {
  let names: string[];
  try {
    names = await listFiles(join(dir, 'media'));
  } catch {
    return;
  }
  for (const name of names) {
    const path = `media/${name}`;
    pkg.media.push({ path, bytes: await readFile(join(dir, path)) });
  }
}

function reportStrangers(top: string[], pkg: LoadedPackage): void {
  const allowed = new Set<string>([
    'manifest.json',
    'media/',
    ...Object.keys(ITEM_FOLDERS).map((f) => `${f}/`),
  ]);
  for (const entry of top) {
    if (!allowed.has(entry)) {
      pkg.issues.push({ path: entry, reason: 'arquivo ou pasta fora da estrutura do pacote' });
    }
  }
}

export async function loadPackage(dir: string): Promise<LoadedPackage> {
  const pkg: LoadedPackage = { manifest: undefined, items: [], media: [], issues: [] };
  pkg.manifest = await loadManifest(dir, pkg.issues);
  for (const [folder, kind] of Object.entries(ITEM_FOLDERS)) {
    await loadFolder(dir, folder, kind, pkg);
  }
  await loadMedia(dir, pkg);
  reportStrangers(await listFolders(dir), pkg);
  return pkg;
}
