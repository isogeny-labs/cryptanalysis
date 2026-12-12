// pqbias generator driver for Node's built-in node:crypto (OpenSSL backend).
// Contract: ../README.md. No npm dependencies, no non-default options.
import crypto from 'node:crypto';
import readline from 'node:readline';

const SOURCE = `node-crypto-${process.version}-openssl-${process.versions.openssl}`;

const ALGS = {
  'ML-KEM-512': { node: 'ml-kem-512', oid: [2, 16, 840, 1, 101, 3, 4, 4, 1], kem: true, pk: 800, seed: 64 },
  'ML-KEM-768': { node: 'ml-kem-768', oid: [2, 16, 840, 1, 101, 3, 4, 4, 2], kem: true, pk: 1184, seed: 64 },
  'ML-KEM-1024': { node: 'ml-kem-1024', oid: [2, 16, 840, 1, 101, 3, 4, 4, 3], kem: true, pk: 1568, seed: 64 },
  'ML-DSA-44': { node: 'ml-dsa-44', oid: [2, 16, 840, 1, 101, 3, 4, 3, 17], kem: false, pk: 1312, seed: 32 },
  'ML-DSA-65': { node: 'ml-dsa-65', oid: [2, 16, 840, 1, 101, 3, 4, 3, 18], kem: false, pk: 1952, seed: 32 },
  'ML-DSA-87': { node: 'ml-dsa-87', oid: [2, 16, 840, 1, 101, 3, 4, 3, 19], kem: false, pk: 2592, seed: 32 },
};

function supported(name) {
  try { crypto.generateKeyPairSync(ALGS[name].node); return true; } catch { return false; }
}

// --- minimal DER helpers (SPKI = SEQ { SEQ { OID }, BIT STRING { 0x00 || raw } }) ---
function derLen(n) {
  if (n < 0x80) return Buffer.from([n]);
  const b = [];
  for (let x = n; x > 0; x >>= 8) b.unshift(x & 0xff);
  return Buffer.from([0x80 | b.length, ...b]);
}
function tlv(tag, content) { return Buffer.concat([Buffer.from([tag]), derLen(content.length), content]); }
function oidDer(arcs) {
  const out = [40 * arcs[0] + arcs[1]];
  for (const a of arcs.slice(2)) {
    const b = [];
    let x = a;
    do { b.unshift(x & 0x7f); x >>= 7; } while (x > 0);
    for (let i = 0; i < b.length - 1; i++) b[i] |= 0x80;
    out.push(...b);
  }
  return tlv(0x06, Buffer.from(out));
}
function spkiFromRaw(alg, raw) {
  return tlv(0x30, Buffer.concat([tlv(0x30, oidDer(alg.oid)), tlv(0x03, Buffer.concat([Buffer.from([0]), raw]))]));
}

function rawPublic(publicKey) {
  try { return publicKey.export({ format: 'raw-public' }); } catch { /* fall through */ }
  // Strip SPKI: raw key is the BIT STRING content after its leading 0 byte.
  const der = publicKey.export({ format: 'der', type: 'spki' });
  let i = 0;
  const readTL = () => {
    const tag = der[i++];
    let len = der[i++];
    if (len & 0x80) { const n = len & 0x7f; len = 0; for (let k = 0; k < n; k++) len = (len << 8) | der[i++]; }
    return { tag, len };
  };
  readTL(); // outer SEQUENCE
  const alg = readTL(); i += alg.len; // AlgorithmIdentifier
  const bs = readTL();
  if (bs.tag !== 0x03) throw new Error('SPKI: expected BIT STRING');
  return der.subarray(i + 1, i + bs.len);
}

const hex = (b) => Buffer.from(b).toString('hex');
function unhex(s) {
  if (typeof s !== 'string' || s.length % 2 || /[^0-9a-fA-F]/.test(s)) throw new Error('bad hex');
  return Buffer.from(s, 'hex');
}

function info() {
  const algs = Object.keys(ALGS).filter(supported);
  process.stdout.write(JSON.stringify({ source: SOURCE, algs }) + '\n');
}

function gen(name, n) {
  const alg = ALGS[name];
  if (!alg || !supported(name)) { process.stderr.write(`unsupported parameter set ${name}\n`); process.exit(2); }
  const lines = [];
  for (let k = 0; k < n; k++) {
    const { publicKey, privateKey } = crypto.generateKeyPairSync(alg.node);
    const row = {
      source: SOURCE,
      alg: name,
      pk: hex(rawPublic(publicKey)),
      priv: hex(privateKey.export({ format: 'der', type: 'pkcs8' })),
    };
    if (!alg.kem) {
      const msg = crypto.randomBytes(32);
      row.msg = hex(msg);
      row.sig = hex(crypto.sign(null, msg, privateKey));
    }
    lines.push(JSON.stringify(row));
  }
  process.stdout.write(lines.join('\n') + '\n');
}

function importPub(alg, raw) {
  return crypto.createPublicKey({ key: spkiFromRaw(alg, raw), format: 'der', type: 'spki' });
}

function probeOne(name, alg, c) {
  const op = c.op;
  if (op === 'import_pub') {
    const k = importPub(alg, unhex(c.pk));
    return k ? 'accept' : 'reject';
  }
  if (op === 'encap') {
    if (!alg.kem) return 'unsupported';
    if (typeof crypto.encapsulate !== 'function') return 'unsupported';
    const k = importPub(alg, unhex(c.pk));
    const r = crypto.encapsulate(k);
    return r && r.ciphertext && r.ciphertext.length > 0 ? 'accept' : 'reject';
  }
  if (op === 'verify') {
    if (alg.kem) return 'unsupported';
    const k = importPub(alg, unhex(c.pk));
    return crypto.verify(null, unhex(c.msg), k, unhex(c.sig)) ? 'accept' : 'reject';
  }
  if (op === 'import_priv') {
    const priv = unhex(c.priv);
    if (priv.length > 0 && priv[0] === 0x30) {
      const k = crypto.createPrivateKey({ key: priv, format: 'der', type: 'pkcs8' });
      return k && k.asymmetricKeyType === alg.node ? 'accept' : 'reject';
    }
    if (priv.length === alg.seed) {
      // Node's only raw private import is the seed form.
      const k = crypto.createPrivateKey({ key: priv, format: 'raw-seed', asymmetricKeyType: alg.node });
      return k ? 'accept' : 'reject';
    }
    return 'unsupported'; // no raw expanded-key import in node:crypto
  }
  return 'unsupported';
}

async function probe(name) {
  const alg = ALGS[name];
  if (!alg || !supported(name)) { process.stderr.write(`unsupported parameter set ${name}\n`); process.exit(2); }
  const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
  for await (const line of rl) {
    if (!line.trim()) continue;
    let id = null;
    let result = 'reject';
    try {
      const c = JSON.parse(line);
      id = c.id ?? null;
      result = probeOne(name, alg, c);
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
