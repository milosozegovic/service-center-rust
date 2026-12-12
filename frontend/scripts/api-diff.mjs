// node scripts/api-diff.mjs openapi.json: the Rust app's types against the PHP version's api-schema.ts, block by block.
// Until every operation is in Rust, api-schema.ts stays the PHP version's (ideas/014); each phase brings its blocks to
// no difference, or records why. Doc comments are left out: their wording follows each codebase's comments.
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [document] = process.argv.slice(2);
const target = 'src/app/core/api/api-schema.ts';
const dir = mkdtempSync(join(tmpdir(), 'api-diff-'));
const generated = join(dir, 'api-schema.ts');

try {
  execFileSync(
    'npx',
    [
      'openapi-typescript',
      document,
      '-o',
      generated,
      '--root-types',
      '--root-types-no-schema-prefix',
    ],
    {
      stdio: 'ignore',
    },
  );
  execFileSync('npx', ['prettier', '--write', generated, '--config', '.prettierrc'], {
    stdio: 'ignore',
  });

  const php = blocks(readFileSync(target, 'utf8'));
  const rust = blocks(readFileSync(generated, 'utf8'));
  let same = 0;
  let differ = 0;

  for (const [key, text] of rust) {
    if (!php.has(key)) {
      console.log(`\n${key}: not in the PHP version's types\n${text}`);
      differ++;
    } else if (php.get(key) !== text) {
      writeFileSync(join(dir, 'php'), php.get(key) + '\n');
      writeFileSync(join(dir, 'rust'), text + '\n');
      const diff = spawnSync('diff', [
        '-u',
        '--label',
        `php ${key}`,
        '--label',
        `rust ${key}`,
        join(dir, 'php'),
        join(dir, 'rust'),
      ]);
      console.log(`\n${diff.stdout}`);
      differ++;
    } else {
      same++;
    }
  }

  console.log(`\n${same} blocks match the PHP version's, ${differ} differ.`);
  process.exitCode = differ ? 1 : 0;
} finally {
  rmSync(dir, { recursive: true, force: true });
  rmSync(document, { force: true });
}

/** The paths, operations, schemas and responses, by section and name, each with the doc comment above it. */
function blocks(source) {
  const sections = [
    [/^export interface paths \{$/, 'paths', 2],
    [/^export interface operations \{$/, 'operations', 2],
    [/^ {2}schemas: \{$/, 'schemas', 4],
    [/^ {2}responses: \{$/, 'responses', 4],
  ];
  const found = new Map();
  let section = null;
  let comment = [];
  let current = null;

  for (const line of source.split('\n')) {
    const start = sections.find(([pattern]) => pattern.test(line));
    if (start) {
      section = { name: start[1], indent: start[2] };
      continue;
    }
    if (!section) continue;

    const indent = line.length - line.trimStart().length;
    const closes = indent === section.indent && /^\s*\};?$/.test(line);
    if (current && (indent > section.indent || closes)) {
      current.push(line);
      continue;
    }
    current = null;

    if (indent < section.indent) {
      section = null;
      comment = [];
      continue;
    }

    const trimmed = line.trim();
    if (trimmed.startsWith('/**') || trimmed.startsWith('*')) {
      comment.push(line);
      continue;
    }

    const key = /^(?:'([^']+)'|([\w$-]+))\??:/.exec(trimmed);
    if (key) {
      current = [...comment, line];
      comment = [];
      found.set(`${section.name} ${key[1] ?? key[2]}`, current);
    }
  }

  const code = (lines) => lines.filter((line) => !/^\s*(\/\*\*|\*)/.test(line)).join('\n');

  return new Map([...found].map(([key, lines]) => [key, code(lines)]));
}
