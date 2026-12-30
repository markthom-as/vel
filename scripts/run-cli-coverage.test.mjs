import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync, execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const collector = fileURLToPath(new URL('./run-cli-coverage.mjs', import.meta.url));
const shell = execFileSync('sh', ['-c', 'command -v bash'], { encoding: 'utf8' }).trim();

function fixture(t, { bundled = true, pathTools = false, explicit } = {}) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'vel-coverage-fixture-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const bin = path.join(root, 'bin');
  const sysroot = path.join(root, 'rust-toolchain');
  const host = 'x86_64-unknown-linux-gnu';
  const tools = path.join(sysroot, 'lib', 'rustlib', host, 'bin');
  const log = path.join(root, 'cargo-invocations.jsonl');
  fs.mkdirSync(bin);
  fs.mkdirSync(tools, { recursive: true });
  fs.symlinkSync(shell, path.join(bin, 'bash'));
  function executable(directory, name, source = '') {
    const file = path.join(directory, name);
    fs.writeFileSync(file, '#!' + process.execPath + '\n' + source, { mode: 0o700 });
    return file;
  }
  executable(bin, 'cargo-llvm-cov');
  executable(bin, 'rustc', `
    if (process.argv[2] === '--print' && process.argv[3] === 'sysroot') console.log(${JSON.stringify(sysroot)});
    else if (process.argv[2] === '-vV') console.log('host: ${host}\\nLLVM version: 20.1.0');
    else process.exit(2);
  `);
  executable(bin, 'cargo', `
    const fs = require('node:fs');
    const args = process.argv.slice(2);
    const out = args[args.indexOf('--output-path') + 1];
    fs.appendFileSync(${JSON.stringify(log)}, JSON.stringify({ args, cov: process.env.LLVM_COV, profdata: process.env.LLVM_PROFDATA }) + '\\n');
    if (!out || !args.includes('llvm-cov')) process.exit(3);
    fs.writeFileSync(out, 'fictional test output');
  `);
  if (bundled) for (const name of ['llvm-cov', 'llvm-profdata']) executable(tools, name);
  if (pathTools) for (const name of ['llvm-cov', 'llvm-profdata']) executable(bin, name);
  const env = { PATH: bin, HOME: root, ...(explicit?.(executable, root) ?? {}) };
  const result = spawnSync(process.execPath, [collector], { cwd: root, env, encoding: 'utf8', timeout: 10000 });
  const invocations = fs.existsSync(log)
    ? fs.readFileSync(log, 'utf8').trim().split('\n').map(JSON.parse)
    : [];
  return { result, invocations, tools, root, env };
}

function assertCoverageRun({ result, invocations, root }, expected) {
  assert.equal(result.status, 0, result.stderr);
  assert.equal(invocations.length, 2);
  assert.deepEqual(invocations[0].args.slice(0, 5), ['llvm-cov', '-p', 'vel-cli', '--summary-only', '--json']);
  assert.deepEqual(invocations[1].args.slice(0, 5), ['llvm-cov', 'report', '-p', 'vel-cli', '--lcov']);
  if (expected) {
    for (const call of invocations) {
      assert.equal(call.cov, expected[0]);
      assert.equal(call.profdata, expected[1]);
    }
  }
  assert.ok(fs.existsSync(path.join(root, 'target/coverage/vel-cli/llvm-cov-summary.json')));
  assert.ok(fs.existsSync(path.join(root, 'target/coverage/vel-cli/lcov.info')));
}

test('uses LLVM tools in the active Rust sysroot even when absent from PATH', t => {
  const f = fixture(t);
  assertCoverageRun(f, [path.join(f.tools, 'llvm-cov'), path.join(f.tools, 'llvm-profdata')]);
});

test('respects an explicit executable paired override before bundled tools', t => {
  const f = fixture(t, { explicit: (executable, root) => ({
    LLVM_COV: executable(root, 'custom-cov'), LLVM_PROFDATA: executable(root, 'custom-profdata'),
  }) });
  assertCoverageRun(f, [f.env.LLVM_COV, f.env.LLVM_PROFDATA]);
});

test('retains executable PATH fallback when the toolchain does not include LLVM tools', t => {
  assertCoverageRun(fixture(t, { bundled: false, pathTools: true }));
});

test('rejects incomplete explicit override instead of silently mixing tools', t => {
  const f = fixture(t, { explicit: (executable, root) => ({ LLVM_COV: executable(root, 'custom-cov') }) });
  assert.notEqual(f.result.status, 0);
  assert.match(f.result.stderr, /LLVM_COV and LLVM_PROFDATA/);
  assert.equal(f.invocations.length, 0);
});

test('missing tools fail closed without running coverage or fabricating reports', t => {
  const f = fixture(t, { bundled: false });
  assert.notEqual(f.result.status, 0);
  assert.match(f.result.stderr, /llvm-cov\/llvm-profdata are missing/);
  assert.equal(f.invocations.length, 0);
});
