import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';

const LIMIT_KB = 170;
const DIST = new URL('../dist/', import.meta.url);
const manifest = JSON.parse(readFileSync(new URL('.vite/manifest.json', DIST), 'utf8'));

const forbidden = [];
const args = process.argv.slice(2);
for (let i = 0; i < args.length; i += 1) {
  if (args[i] === '--forbid-text' && args[i + 1]) forbidden.push(args[(i += 1)]);
}

const entry = Object.keys(manifest).find((key) => manifest[key].isEntry);
if (!entry) {
  console.error('entry not found in manifest');
  process.exit(1);
}

// Só os imports estáticos contam: o resto carrega sob demanda.
const seen = new Set();
const queue = [entry];
while (queue.length > 0) {
  const key = queue.shift();
  if (seen.has(key)) continue;
  seen.add(key);
  queue.push(...(manifest[key].imports ?? []));
}

let totalBytes = 0;
let failed = false;
const files = [...seen].map((key) => manifest[key].file).filter((file) => file.endsWith('.js'));
for (const file of files) {
  const content = readFileSync(new URL(file, DIST));
  const size = gzipSync(content).length;
  totalBytes += size;
  console.log(`chunk ${file} ${(size / 1024).toFixed(1)} KB`);
  for (const text of forbidden) {
    if (content.includes(text)) {
      console.log(`forbidden text found in ${file}: ${text}`);
      failed = true;
    }
  }
}

const totalKb = totalBytes / 1024;
console.log(`total ${totalKb.toFixed(1)} KB (limit ${String(LIMIT_KB)} KB)`);
for (const text of forbidden) {
  if (!failed) console.log(`forbidden text absent: ${text}`);
}
if (totalKb > LIMIT_KB) {
  console.log('budget: exceeded');
  process.exit(1);
}
console.log('budget: ok');
if (failed) process.exit(1);
