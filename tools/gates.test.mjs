// The two solver-side gates, run with a solver that is missing or useless.
//
// CI has neither kissat nor drat-trim, so it cannot run these gates. What it can
// check is the direction they fail in: a run that compared nothing must not
// report agreement. Both did, and exited 0.

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const TOOLS = dirname(fileURLToPath(import.meta.url));
const AGREE = /agree on every instance/;

/** differential.sh in a tree of its own, beside stand-ins for the three tools. */
function differential(t, { kissat }) {
  const root = mkdtempSync(join(tmpdir(), 'refute-gates-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'tools'));
  mkdirSync(join(root, 'target', 'release'), { recursive: true });
  for (const name of ['differential.sh', 'instances.py']) {
    copyFileSync(join(TOOLS, name), join(root, 'tools', name));
  }
  const script = (path, body) => {
    writeFileSync(path, `#!/bin/sh\n${body}\n`);
    chmodSync(path, 0o755);
    return path;
  };
  script(join(root, 'target', 'release', 'refute'), 'echo "s VERIFIED"');
  const dratTrim = script(
    join(root, 'drat-trim'),
    'if [ "$3" = -L ]; then : > "$4"; fi\necho "s VERIFIED"',
  );
  const solver = join(root, 'kissat');
  if (kissat !== null) {
    script(solver, kissat);
  }
  // From a directory that is not the repository, which is where the instances
  // used to go missing.
  const run = spawnSync('bash', [join(root, 'tools', 'differential.sh')], {
    cwd: tmpdir(),
    encoding: 'utf8',
    env: { ...process.env, KISSAT: solver, DRAT_TRIM: dratTrim },
  });
  assert.equal(run.error, undefined);
  return run;
}

test('differential.sh: eight instances solved and agreed on is agreement', (t) => {
  const run = differential(t, { kissat: ': > "$4"\nexit 20' });
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, AGREE);
  assert.equal(run.stdout.match(/ yes$/gm)?.length, 8);
});

test('differential.sh: a missing solver is not agreement', (t) => {
  const run = differential(t, { kissat: null });
  assert.notEqual(run.status, 0);
  assert.doesNotMatch(run.stdout, AGREE);
});

test('differential.sh: one skipped instance is not agreement on every one', (t) => {
  const run = differential(t, {
    kissat: 'case "$3" in *pigeonhole_8x7*) exit 1 ;; esac\n: > "$4"\nexit 20',
  });
  assert.notEqual(run.status, 0);
  assert.doesNotMatch(run.stdout, AGREE);
});

test('fuzz.py: a run that compared nothing does not pass', () => {
  // Node is not a solver, and answers neither 10 nor 20 when called as one.
  const run = spawnSync(
    'python3',
    [
      join(TOOLS, 'fuzz.py'),
      '--cases',
      '3',
      '--kissat',
      process.execPath,
      '--drat-trim',
      process.execPath,
      '--refute',
      process.execPath,
    ],
    { encoding: 'utf8' },
  );
  assert.equal(run.error, undefined);
  assert.match(run.stdout, /^comparisons +0\r?$/m);
  assert.notEqual(run.status, 0);
});
