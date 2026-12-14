import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../..');
for (const name of ['small', 'medium', 'large']) {
  const source = await readFile(path.join(root, 'benchmarks/datasets', `${name}.json`), 'utf8');
  const value = JSON.parse(source);
  const roundTrip = JSON.parse(JSON.stringify(value));
  if (JSON.stringify(value) !== JSON.stringify(roundTrip)) throw new Error(`Round-trip mismatch: ${name}`);
  console.log(`OK ${name}.json`);
}
