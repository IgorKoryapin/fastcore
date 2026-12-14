import { Bench } from 'tinybench';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import os from 'node:os';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../..');
const output: any = {
  runtime: { language: 'node', version: process.version, platform: `${os.platform()} ${os.release()}`, arch: os.arch() },
  benchmarks: [],
};

for (const name of ['small', 'medium', 'large']) {
  const raw = await readFile(path.join(root, 'benchmarks/datasets', `${name}.json`), 'utf8');
  const parsed = JSON.parse(raw);
  const bench = new Bench({ time: 1000, iterations: 10 });
  bench.add(`${name}:parse`, () => JSON.parse(raw));
  bench.add(`${name}:stringify`, () => JSON.stringify(parsed));
  await bench.run();
  for (const task of bench.tasks) {
    const result = task.result;
    output.benchmarks.push({
      dataset: name,
      input_bytes: Buffer.byteLength(raw),
      operation: task.name.endsWith(':parse') ? 'parse' : 'serialize',
      library: 'native',
      median_ns: result?.latency?.mean ? result.latency.mean * 1e6 : null,
      p95_ns: result?.latency?.p95 ? result.latency.p95 * 1e6 : null,
      hz: result?.throughput?.mean ?? null,
    });
    console.log(`${task.name}: ${result?.latency?.mean?.toFixed(3)} ms mean`);
  }
}

await mkdir(path.join(root, 'results'), { recursive: true });
await writeFile(path.join(root, 'results/node.json'), JSON.stringify(output, null, 2));
console.log('Saved results/node.json');
