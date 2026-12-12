// pqbias generator driver for @noble/post-quantum (pure JavaScript).
// Contract: ../README.md. Uses only the library's default entry points.
import { readFileSync } from 'node:fs';
import { randomBytes } from 'node:crypto';
import readline from 'node:readline';
import { ml_kem512, ml_kem768, ml_kem1024 } from '@noble/post-quantum/ml-kem.js';
import { ml_dsa44, ml_dsa65, ml_dsa87 } from '@noble/post-quantum/ml-dsa.js';

// The package's "exports" map hides package.json from import/require; read it by path.
const VERSION = JSON.parse(
  readFileSync(new URL('./node_modules/@noble/post-quantum/package.json', import.meta.url), 'utf8'),
).version;
const SOURCE = `noble-post-quantum-${VERSION}`;

const ALGS = {
  'ML-KEM-512': { impl: ml_kem512, kem: true },
  'ML-KEM-768': { impl: ml_kem768, kem: true },
  'ML-KEM-1024': { impl: ml_kem1024, kem: true },
  'ML-DSA-44': { impl: ml_dsa44, kem: false },
  'ML-DSA-65': { impl: ml_dsa65, kem: false },
  'ML-DSA-87': { impl: ml_dsa87, kem: false },
};

const hex = (b) => Buffer.from(b).toString('hex');
function unhex(s) {
  if (typeof s !== 'string' || s.length % 2 || /[^0-9a-fA-F]/.test(s)) throw new Error('bad hex');
  return new Uint8Array(Buffer.from(s, 'hex'));
}

function info() {
  process.stdout.write(JSON.stringify({ source: SOURCE, algs: Object.keys(ALGS) }) + '\n');
}

function gen(name, n) {
  const alg = ALGS[name];
  if (!alg) { process.stderr.write(`unsupported parameter set ${name}\n`); process.exit(2); }
  const lines = [];
  for (let k = 0; k < n; k++) {
    // Default keygen: library draws its own seed (crypto.getRandomValues via @noble/hashes).
    const { secretKey, publicKey } = alg.impl.keygen();
    const row = { source: SOURCE, alg: name, pk: hex(publicKey), priv: hex(secretKey) };
    if (!alg.kem) {
      const msg = new Uint8Array(randomBytes(32));
      row.msg = hex(msg);
      // Default sign call: no options (hedged with library-drawn entropy, empty context).
      row.sig = hex(alg.impl.sign(msg, secretKey));
    }
    lines.push(JSON.stringify(row));
  }
  process.stdout.write(lines.join('\n') + '\n');
}

function probeOne(alg, c) {
  const op = c.op;
  if (op === 'import_pub') {
    // ML-KEM has a validating import (prepare: length + FIPS 203 modulus check).
    // ML-DSA has no public-key import call: verify() takes raw bytes directly.
    if (alg.kem && typeof alg.impl.prepare === 'function') {
      const p = alg.impl.prepare(unhex(c.pk));
      try { return p ? 'accept' : 'reject'; } finally { if (p && typeof p.clean === 'function') p.clean(); }
    }
    return 'unsupported';
  }
  if (op === 'encap') {
    if (!alg.kem) return 'unsupported';
    const r = alg.impl.encapsulate(unhex(c.pk));
    return r && r.cipherText && r.cipherText.length > 0 ? 'accept' : 'reject';
  }
  if (op === 'verify') {
    if (alg.kem) return 'unsupported';
    return alg.impl.verify(unhex(c.sig), unhex(c.msg), unhex(c.pk)) ? 'accept' : 'reject';
  }
  if (op === 'import_priv') {
    // No private-key import in the public API (keys are plain byte arrays; no PKCS#8).
    return 'unsupported';
  }
  return 'unsupported';
}

async function probe(name) {
  const alg = ALGS[name];
  if (!alg) { process.stderr.write(`unsupported parameter set ${name}\n`); process.exit(2); }
  const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
  for await (const line of rl) {
    if (!line.trim()) continue;
    let id = null;
    let result = 'reject';
    try {
      const c = JSON.parse(line);
      id = c.id ?? null;
      result = probeOne(alg, c);
    } catch {
      result = 'reject';
    }
    process.stdout.write(JSON.stringify({ source: SOURCE, alg: name, id, result }) + '\n');
  }
}

const [cmd, a1, a2] = process.argv.slice(2);
if (cmd === 'info') info();
else if (cmd === 'gen') gen(a1, Number.parseInt(a2 ?? '1', 10));
else if (cmd === 'probe') await probe(a1);
else { process.stderr.write('usage: run.sh info | gen <ALG> <N> | probe <ALG>\n'); process.exit(2); }
