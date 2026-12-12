# pqbias probe report

## ML-DSA-44

15 libraries, 16 cases. A = accept, R = reject, - = no such operation.

| case | required | g1 | g2 | g3 | g4 | g5 | g6 | g7 | g8 | g9 | g10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `d1` verify a valid signature (control) | A | A | A | A | A | A | A | A | A | A | A |
| `d2` verify a signature made with context 'x' under the empty context | R | R | R | R | R | R | R | R | R | R | R |
| `d3` verify with two hint indices swapped (non-canonical hint order) | R | R | R | R | R | R | R | R | R | R | R |
| `d4` verify with a non-zero byte in the unused hint padding | R | R | R | R | R | R | R | R | R | R | R |
| `d5` verify a signature one byte short | R | R | R | R | R | R | R | R | R | R | R |
| `d6` import a public key one byte short | R | R | R | - | R | R | R | R | R | R | R |
| `p1` import PKCS#8 seed |  | A | - | - | A | - | - | A | A | A | A |
| `p2` import PKCS#8 expandedKey |  | A | - | - | R | - | - | A | A | R | A |
| `p3` import PKCS#8 both |  | A | - | - | R | - | - | A | A | R | A |
| `p4` import PKCS#8 both where the seed belongs to another key |  | R | - | - | R | - | - | R | R | R | A |
| `p5` import PKCS#8 expandedKey with a corrupted public-key hash |  | R | - | - | R | - | - | R | R | R | A |
| `p6` import PKCS#8 expandedKey with an out-of-range secret coefficient |  | R | - | - | R | - | - | R | R | R | R |
| `p7` import PKCS#8 with a bare seed (no inner tag, pre-standard) |  | R | - | - | R | - | - | A | A | R | R |
| `p8` import raw seed |  | A | A | - | A | R | - | A | - | A | A |
| `p9` import raw expanded key |  | A | - | - | - | A | A | - | - | A | A |
| `p10` import raw expanded key with a corrupted public-key hash |  | R | - | - | - | A | A | - | - | A | A |

**10 group(s)** with identical answers:

- g1: aws-lc-rs-1.19.0
- g2: boring-5.6.1
- g3: dilithium-py-1.5.1, noble-post-quantum-0.8.0
- g4: go-stdlib-go1.27.4, pyca-cryptography-51.0.1
- g5: integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13
- g6: liboqs-0.13.0-via-oqs-0.11.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2
- g7: node-crypto-v26.13.0-openssl-4.1.0
- g8: openssl-3.6.5, openssl-4.1.0
- g9: rustcrypto-ml-kem0.3-ml-dsa0.1
- g10: wolfssl-5.9.4

## ML-DSA-65

15 libraries, 16 cases. A = accept, R = reject, - = no such operation.

| case | required | g1 | g2 | g3 | g4 | g5 | g6 | g7 | g8 | g9 | g10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `d1` verify a valid signature (control) | A | A | A | A | A | A | A | A | A | A | A |
| `d2` verify a signature made with context 'x' under the empty context | R | R | R | R | R | R | R | R | R | R | R |
| `d3` verify with two hint indices swapped (non-canonical hint order) | R | R | R | R | R | R | R | R | R | R | R |
| `d4` verify with a non-zero byte in the unused hint padding | R | R | R | R | R | R | R | R | R | R | R |
| `d5` verify a signature one byte short | R | R | R | R | R | R | R | R | R | R | R |
| `d6` import a public key one byte short | R | R | R | - | R | R | R | R | R | R | R |
| `p1` import PKCS#8 seed |  | A | - | - | A | - | - | A | A | A | A |
| `p2` import PKCS#8 expandedKey |  | A | - | - | R | - | - | A | A | R | A |
| `p3` import PKCS#8 both |  | A | - | - | R | - | - | A | A | R | A |
| `p4` import PKCS#8 both where the seed belongs to another key |  | R | - | - | R | - | - | R | R | R | A |
| `p5` import PKCS#8 expandedKey with a corrupted public-key hash |  | R | - | - | R | - | - | R | R | R | A |
| `p6` import PKCS#8 expandedKey with an out-of-range secret coefficient |  | R | - | - | R | - | - | R | R | R | R |
| `p7` import PKCS#8 with a bare seed (no inner tag, pre-standard) |  | R | - | - | R | - | - | A | A | R | R |
| `p8` import raw seed |  | A | A | - | A | R | - | A | - | A | A |
| `p9` import raw expanded key |  | A | - | - | - | A | A | - | - | A | A |
| `p10` import raw expanded key with a corrupted public-key hash |  | R | - | - | - | A | A | - | - | A | A |

**10 group(s)** with identical answers:

- g1: aws-lc-rs-1.19.0
- g2: boring-5.6.1
- g3: dilithium-py-1.5.1, noble-post-quantum-0.8.0
- g4: go-stdlib-go1.27.4, pyca-cryptography-51.0.1
- g5: integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13
- g6: liboqs-0.13.0-via-oqs-0.11.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2
- g7: node-crypto-v26.13.0-openssl-4.1.0
- g8: openssl-3.6.5, openssl-4.1.0
- g9: rustcrypto-ml-kem0.3-ml-dsa0.1
- g10: wolfssl-5.9.4

## ML-DSA-87

15 libraries, 16 cases. A = accept, R = reject, - = no such operation.

| case | required | g1 | g2 | g3 | g4 | g5 | g6 | g7 | g8 | g9 | g10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `d1` verify a valid signature (control) | A | A | A | A | A | A | A | A | A | A | A |
| `d2` verify a signature made with context 'x' under the empty context | R | R | R | R | R | R | R | R | R | R | R |
| `d3` verify with two hint indices swapped (non-canonical hint order) | R | R | R | R | R | R | R | R | R | R | R |
| `d4` verify with a non-zero byte in the unused hint padding | R | R | R | R | R | R | R | R | R | R | R |
| `d5` verify a signature one byte short | R | R | R | R | R | R | R | R | R | R | R |
| `d6` import a public key one byte short | R | R | R | - | R | R | R | R | R | R | R |
| `p1` import PKCS#8 seed |  | A | - | - | A | - | - | A | A | A | A |
| `p2` import PKCS#8 expandedKey |  | A | - | - | R | - | - | A | A | R | A |
| `p3` import PKCS#8 both |  | A | - | - | R | - | - | A | A | R | A |
| `p4` import PKCS#8 both where the seed belongs to another key |  | R | - | - | R | - | - | R | R | R | A |
| `p5` import PKCS#8 expandedKey with a corrupted public-key hash |  | R | - | - | R | - | - | R | R | R | A |
| `p6` import PKCS#8 expandedKey with an out-of-range secret coefficient |  | R | - | - | R | - | - | R | R | R | R |
| `p7` import PKCS#8 with a bare seed (no inner tag, pre-standard) |  | R | - | - | R | - | - | A | A | R | R |
| `p8` import raw seed |  | A | A | - | A | R | - | A | - | A | A |
| `p9` import raw expanded key |  | A | - | - | - | A | A | - | - | A | A |
| `p10` import raw expanded key with a corrupted public-key hash |  | R | - | - | - | A | A | - | - | A | A |

**10 group(s)** with identical answers:

- g1: aws-lc-rs-1.19.0
- g2: boring-5.6.1
- g3: dilithium-py-1.5.1, noble-post-quantum-0.8.0
- g4: go-stdlib-go1.27.4, pyca-cryptography-51.0.1
- g5: integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13
- g6: liboqs-0.13.0-via-oqs-0.11.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2
- g7: node-crypto-v26.13.0-openssl-4.1.0
- g8: openssl-3.6.5, openssl-4.1.0
- g9: rustcrypto-ml-kem0.3-ml-dsa0.1
- g10: wolfssl-5.9.4

## ML-KEM-1024

16 libraries, 15 cases. A = accept, R = reject, - = no such operation.

| case | required | g1 | g2 | g3 | g4 | g5 | g6 | g7 | g8 | g9 | g10 | g11 | g12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `k1` encapsulate to a valid key (control) | A | A | A | A | A | A | A | A | A | A | A | A | A |
| `k2` encapsulate to a key with a coefficient equal to q | R | R | R | R | R | R | A | R | R | R | A | R | R |
| `k3` encapsulate to a key with a coefficient of 4095 | R | R | R | R | R | R | A | R | R | R | A | R | R |
| `k4` encapsulate to a key one byte short | R | R | R | R | R | R | R | R | R | R | R | R | R |
| `k5` encapsulate to a key one byte long | R | R | R | R | R | R | R | R | R | R | R | R | R |
| `p1` import PKCS#8 seed |  | - | - | R | - | - | - | - | A | A | - | A | A |
| `p2` import PKCS#8 expandedKey |  | - | - | R | - | - | - | - | A | A | - | R | R |
| `p3` import PKCS#8 both |  | - | - | R | - | - | - | - | A | A | - | R | R |
| `p4` import PKCS#8 both where the seed belongs to another key |  | - | - | R | - | - | - | - | R | R | - | R | R |
| `p5` import PKCS#8 expandedKey with a corrupted public-key hash |  | - | - | R | - | - | - | - | R | R | - | R | R |
| `p6` import PKCS#8 expandedKey with an out-of-range secret coefficient |  | - | - | R | - | - | - | - | R | R | - | R | R |
| `p7` import PKCS#8 with a bare seed (no inner tag, pre-standard) |  | - | - | R | - | - | - | - | A | A | - | R | R |
| `p8` import raw seed |  | - | A | A | R | - | - | A | A | - | - | A | A |
| `p9` import raw expanded key |  | A | - | - | A | - | - | A | - | - | A | - | A |
| `p10` import raw expanded key with a corrupted public-key hash |  | A | - | - | R | - | - | A | - | - | A | - | R |

**12 group(s)** with identical answers:

- g1: aws-lc-rs-1.19.0
- g2: boring-5.6.1
- g3: go-stdlib-go1.27.4
- g4: integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13, wolfssl-5.9.4
- g5: kyber-py-1.2.0, noble-post-quantum-0.8.0
- g6: libgcrypt-1.12.4. Departs from the standard on k2, k3.
- g7: liboqs-0.13.0-via-oqs-0.11.0
- g8: node-crypto-v26.13.0-openssl-4.1.0
- g9: openssl-3.6.5, openssl-4.1.0
- g10: pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2. Departs from the standard on k2, k3.
- g11: pyca-cryptography-51.0.1
- g12: rustcrypto-ml-kem0.3-ml-dsa0.1

## ML-KEM-512

13 libraries, 15 cases. A = accept, R = reject, - = no such operation.

| case | required | g1 | g2 | g3 | g4 | g5 | g6 | g7 | g8 | g9 |
|---|---|---|---|---|---|---|---|---|---|---|
| `k1` encapsulate to a valid key (control) | A | A | A | A | A | A | A | A | A | A |
| `k2` encapsulate to a key with a coefficient equal to q | R | R | R | R | A | R | R | R | A | R |
| `k3` encapsulate to a key with a coefficient of 4095 | R | R | R | R | A | R | R | R | A | R |
| `k4` encapsulate to a key one byte short | R | R | R | R | R | R | R | R | R | R |
| `k5` encapsulate to a key one byte long | R | R | R | R | R | R | R | R | R | R |
| `p1` import PKCS#8 seed |  | - | - | - | - | - | A | A | - | A |
| `p2` import PKCS#8 expandedKey |  | - | - | - | - | - | A | A | - | R |
| `p3` import PKCS#8 both |  | - | - | - | - | - | A | A | - | R |
| `p4` import PKCS#8 both where the seed belongs to another key |  | - | - | - | - | - | R | R | - | R |
| `p5` import PKCS#8 expandedKey with a corrupted public-key hash |  | - | - | - | - | - | R | R | - | R |
| `p6` import PKCS#8 expandedKey with an out-of-range secret coefficient |  | - | - | - | - | - | R | R | - | R |
| `p7` import PKCS#8 with a bare seed (no inner tag, pre-standard) |  | - | - | - | - | - | A | A | - | R |
| `p8` import raw seed |  | - | R | - | - | A | A | - | - | A |
| `p9` import raw expanded key |  | A | A | - | - | A | - | - | A | A |
| `p10` import raw expanded key with a corrupted public-key hash |  | A | R | - | - | A | - | - | A | R |

**9 group(s)** with identical answers:

- g1: aws-lc-rs-1.19.0
- g2: integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13, wolfssl-5.9.4
- g3: kyber-py-1.2.0, noble-post-quantum-0.8.0
- g4: libgcrypt-1.12.4. Departs from the standard on k2, k3.
- g5: liboqs-0.13.0-via-oqs-0.11.0
- g6: node-crypto-v26.13.0-openssl-4.1.0
- g7: openssl-3.6.5, openssl-4.1.0
- g8: pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2. Departs from the standard on k2, k3.
- g9: rustcrypto-ml-kem0.3-ml-dsa0.1

## ML-KEM-768

16 libraries, 15 cases. A = accept, R = reject, - = no such operation.

| case | required | g1 | g2 | g3 | g4 | g5 | g6 | g7 | g8 | g9 | g10 | g11 | g12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `k1` encapsulate to a valid key (control) | A | A | A | A | A | A | A | A | A | A | A | A | A |
| `k2` encapsulate to a key with a coefficient equal to q | R | R | R | R | R | R | A | R | R | R | A | R | R |
| `k3` encapsulate to a key with a coefficient of 4095 | R | R | R | R | R | R | A | R | R | R | A | R | R |
| `k4` encapsulate to a key one byte short | R | R | R | R | R | R | R | R | R | R | R | R | R |
| `k5` encapsulate to a key one byte long | R | R | R | R | R | R | R | R | R | R | R | R | R |
| `p1` import PKCS#8 seed |  | - | - | R | - | - | - | - | A | A | - | A | A |
| `p2` import PKCS#8 expandedKey |  | - | - | R | - | - | - | - | A | A | - | R | R |
| `p3` import PKCS#8 both |  | - | - | R | - | - | - | - | A | A | - | R | R |
| `p4` import PKCS#8 both where the seed belongs to another key |  | - | - | R | - | - | - | - | R | R | - | R | R |
| `p5` import PKCS#8 expandedKey with a corrupted public-key hash |  | - | - | R | - | - | - | - | R | R | - | R | R |
| `p6` import PKCS#8 expandedKey with an out-of-range secret coefficient |  | - | - | R | - | - | - | - | R | R | - | R | R |
| `p7` import PKCS#8 with a bare seed (no inner tag, pre-standard) |  | - | - | R | - | - | - | - | A | A | - | R | R |
| `p8` import raw seed |  | - | A | A | R | - | - | A | A | - | - | A | A |
| `p9` import raw expanded key |  | A | - | - | A | - | - | A | - | - | A | - | A |
| `p10` import raw expanded key with a corrupted public-key hash |  | A | - | - | R | - | - | A | - | - | A | - | R |

**12 group(s)** with identical answers:

- g1: aws-lc-rs-1.19.0
- g2: boring-5.6.1
- g3: go-stdlib-go1.27.4
- g4: integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13, wolfssl-5.9.4
- g5: kyber-py-1.2.0, noble-post-quantum-0.8.0
- g6: libgcrypt-1.12.4. Departs from the standard on k2, k3.
- g7: liboqs-0.13.0-via-oqs-0.11.0
- g8: node-crypto-v26.13.0-openssl-4.1.0
- g9: openssl-3.6.5, openssl-4.1.0
- g10: pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2. Departs from the standard on k2, k3.
- g11: pyca-cryptography-51.0.1
- g12: rustcrypto-ml-kem0.3-ml-dsa0.1
