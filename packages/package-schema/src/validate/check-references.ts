import { type LoadedItem, type LoadedMedia, type LoadedPackage } from './load-package.js';
import { type PackageIssue } from './types.js';

type Rec = Record<string, unknown>;

function asRec(value: unknown): Rec {
  return typeof value === 'object' && value !== null ? (value as Rec) : {};
}

function fileId(path: string): string {
  return (path.split('/').pop() ?? path).replace(/\.yaml$/, '');
}

function checkFileNames(items: LoadedItem[]): PackageIssue[] {
  return items
    .filter(
      (i) => typeof asRec(i.data)['id'] === 'string' && asRec(i.data)['id'] !== fileId(i.path),
    )
    .map((i) => ({
      path: `${i.path}#/id`,
      reason: `o nome do arquivo deve ser igual ao id "${String(asRec(i.data)['id'])}"`,
    }));
}

function topicIds(items: LoadedItem[]): Set<string> {
  const ids = new Set<string>();
  for (const theme of items.filter((i) => i.kind === 'theme')) {
    const topics = asRec(theme.data)['topics'];
    if (!Array.isArray(topics)) continue;
    for (const topic of topics) {
      const id = asRec(topic)['id'];
      if (typeof id === 'string') ids.add(id);
    }
  }
  return ids;
}

function checkTopics(items: LoadedItem[]): PackageIssue[] {
  const known = topicIds(items);
  return items
    .filter((i) => i.kind === 'lesson' || i.kind === 'question' || i.kind === 'card')
    .filter((i) => {
      const topic = asRec(i.data)['topic'];
      return typeof topic === 'string' && !known.has(topic);
    })
    .map((i) => ({
      path: `${i.path}#/topic`,
      reason: `tópico "${String(asRec(i.data)['topic'])}" não existe em nenhum tema`,
    }));
}

function checkMockExams(items: LoadedItem[]): PackageIssue[] {
  const questionIds = new Set(
    items.filter((i) => i.kind === 'question').map((i) => fileId(i.path)),
  );
  const issues: PackageIssue[] = [];
  for (const exam of items.filter((i) => i.kind === 'mock-exam')) {
    const weights = asRec(asRec(exam.data)['area_weights']);
    const entries = asRec(exam.data)['questions'];
    if (!Array.isArray(entries)) continue;
    entries.forEach((entry, index) => {
      const { question, area } = asRec(entry);
      if (typeof question === 'string' && !questionIds.has(question)) {
        issues.push({
          path: `${exam.path}#/questions/${String(index)}/question`,
          reason: `questão "${question}" não existe no pacote`,
        });
      }
      if (typeof area === 'string' && !(area in weights)) {
        issues.push({
          path: `${exam.path}#/questions/${String(index)}/area`,
          reason: `área "${area}" sem peso em area_weights`,
        });
      }
    });
  }
  return issues;
}

function mediaSources(items: LoadedItem[]): { path: string; src: string; index: number }[] {
  const found: { path: string; src: string; index: number }[] = [];
  for (const lesson of items.filter((i) => i.kind === 'lesson')) {
    const blocks = asRec(lesson.data)['blocks'];
    if (!Array.isArray(blocks)) continue;
    blocks.forEach((block, index) => {
      const src = asRec(block)['src'];
      if (asRec(block)['type'] === 'media' && typeof src === 'string') {
        found.push({ path: lesson.path, src, index });
      }
    });
  }
  return found;
}

function checkMediaReferences(items: LoadedItem[], media: LoadedMedia[]): PackageIssue[] {
  const existing = new Set(media.map((m) => m.path));
  return mediaSources(items)
    .filter((m) => !existing.has(m.src))
    .map((m) => ({
      path: `${m.path}#/blocks/${String(m.index)}/src`,
      reason: `mídia "${m.src}" não existe em media/`,
    }));
}

function ascii(bytes: Uint8Array, from: number, to: number): string {
  return Buffer.from(bytes.subarray(from, to)).toString('latin1');
}

function isWebp(bytes: Uint8Array): boolean {
  return bytes.length >= 12 && ascii(bytes, 0, 4) === 'RIFF' && ascii(bytes, 8, 12) === 'WEBP';
}

function isAvif(bytes: Uint8Array): boolean {
  return bytes.length >= 12 && ascii(bytes, 4, 12) === 'ftypavif';
}

function checkMediaContent(media: LoadedMedia[]): PackageIssue[] {
  return media
    .filter((m) => !isWebp(m.bytes) && !isAvif(m.bytes))
    .map((m) => ({ path: m.path, reason: 'o conteúdo não é WebP nem AVIF' }));
}

export function checkReferences(pkg: LoadedPackage): PackageIssue[] {
  return [
    ...checkFileNames(pkg.items),
    ...checkTopics(pkg.items),
    ...checkMockExams(pkg.items),
    ...checkMediaReferences(pkg.items, pkg.media),
    ...checkMediaContent(pkg.media),
  ];
}
