## ML-KEM-512

7000 keys from 14 sources: aws-lc-rs-1.19.0, integritychain-fips203-0.5.0-fips204-0.5.0, kyber-py-1.2.0, kyber-py-1.2.0-round3, libcrux-ml-kem0.0.13-ml-dsa0.0.13, libgcrypt-1.12.4, liboqs-0.13.0-via-oqs-0.11.0, noble-post-quantum-0.8.0, node-crypto-v26.13.0-openssl-4.1.0, openssl-3.6.5, openssl-4.1.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2, rustcrypto-ml-kem0.3-ml-dsa0.1, wolfssl-5.9.4.

### public view

Sources fall into **1 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = integritychain-fips203-0.5.0-fips204-0.5.0 = kyber-py-1.2.0 = kyber-py-1.2.0-round3 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = libgcrypt-1.12.4 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = node-crypto-v26.13.0-openssl-4.1.0 = openssl-3.6.5 = openssl-4.1.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = rustcrypto-ml-kem0.3-ml-dsa0.1 = wolfssl-5.9.4  
  no distinguishing feature

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.061 | n/a (one group) |
| 10 | 0.049 | n/a (one group) |
| 50 | 0.029 | n/a (one group) |

Chance for source top-1 is 0.071. Smallest corrected pairwise p-value: 1.

### private view

Sources fall into **3 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = integritychain-fips203-0.5.0-fips204-0.5.0 = kyber-py-1.2.0 = kyber-py-1.2.0-round3 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = libgcrypt-1.12.4 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = wolfssl-5.9.4  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.dk_check=ok`, `priv.format=expanded`, `priv.p8=n/a`
- node-crypto-v26.13.0-openssl-4.1.0 = rustcrypto-ml-kem0.3-ml-dsa0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.dk_check=n/a`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`
- openssl-3.6.5 = openssl-4.1.0  
  `deriv.seed=fips`, `priv.both_consistent=True`, `priv.container=pkcs8`, `priv.dk_check=ok`, `priv.format=both`, `priv.p8=v0/params-absent/pub-0/attrs-0`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.214 | 1.000 |
| 10 | 0.203 | 1.000 |
| 50 | 0.229 | 1.000 |

Chance for source top-1 is 0.071. Smallest corrected pairwise p-value: 3.62e-216.

### sanity checks

Chi-square p-value of public-seed (rho) bytes against uniform, per source:

- aws-lc-rs-1.19.0: p = 0.332
- integritychain-fips203-0.5.0-fips204-0.5.0: p = 0.184
- kyber-py-1.2.0: p = 0.118
- kyber-py-1.2.0-round3: p = 0.070
- libcrux-ml-kem0.0.13-ml-dsa0.0.13: p = 0.888
- libgcrypt-1.12.4: p = 0.366
- liboqs-0.13.0-via-oqs-0.11.0: p = 0.165
- noble-post-quantum-0.8.0: p = 0.245
- node-crypto-v26.13.0-openssl-4.1.0: p = 0.282
- openssl-3.6.5: p = 0.493
- openssl-4.1.0: p = 0.685
- pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2: p = 0.660
- rustcrypto-ml-kem0.3-ml-dsa0.1: p = 0.075
- wolfssl-5.9.4: p = 0.567

Random forest on raw public-key bytes, 5-fold CV source accuracy: 0.076 +- 0.005 (chance 0.071).

Population audit (duplicate keys, shared rho): 0 finding(s).

## ML-KEM-768

8500 keys from 17 sources: aws-lc-rs-1.19.0, boring-5.6.1, go-stdlib-go1.27.4, integritychain-fips203-0.5.0-fips204-0.5.0, kyber-py-1.2.0, kyber-py-1.2.0-round3, libcrux-ml-kem0.0.13-ml-dsa0.0.13, libgcrypt-1.12.4, liboqs-0.13.0-via-oqs-0.11.0, noble-post-quantum-0.8.0, node-crypto-v26.13.0-openssl-4.1.0, openssl-3.6.5, openssl-4.1.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2, pyca-cryptography-51.0.1, rustcrypto-ml-kem0.3-ml-dsa0.1, wolfssl-5.9.4.

### public view

Sources fall into **1 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = boring-5.6.1 = go-stdlib-go1.27.4 = integritychain-fips203-0.5.0-fips204-0.5.0 = kyber-py-1.2.0 = kyber-py-1.2.0-round3 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = libgcrypt-1.12.4 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = node-crypto-v26.13.0-openssl-4.1.0 = openssl-3.6.5 = openssl-4.1.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = pyca-cryptography-51.0.1 = rustcrypto-ml-kem0.3-ml-dsa0.1 = wolfssl-5.9.4  
  no distinguishing feature

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.059 | n/a (one group) |
| 10 | 0.075 | n/a (one group) |
| 50 | 0.059 | n/a (one group) |

Chance for source top-1 is 0.059. Smallest corrected pairwise p-value: 1.

### private view

Sources fall into **4 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = integritychain-fips203-0.5.0-fips204-0.5.0 = kyber-py-1.2.0 = kyber-py-1.2.0-round3 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = libgcrypt-1.12.4 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = wolfssl-5.9.4  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.dk_check=ok`, `priv.format=expanded`, `priv.p8=n/a`
- boring-5.6.1 = go-stdlib-go1.27.4  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.dk_check=n/a`, `priv.format=seed`, `priv.p8=n/a`
- node-crypto-v26.13.0-openssl-4.1.0 = pyca-cryptography-51.0.1 = rustcrypto-ml-kem0.3-ml-dsa0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.dk_check=n/a`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`
- openssl-3.6.5 = openssl-4.1.0  
  `deriv.seed=fips`, `priv.both_consistent=True`, `priv.container=pkcs8`, `priv.dk_check=ok`, `priv.format=both`, `priv.p8=v0/params-absent/pub-0/attrs-0`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.232 | 1.000 |
| 10 | 0.238 | 1.000 |
| 50 | 0.306 | 1.000 |

Chance for source top-1 is 0.059. Smallest corrected pairwise p-value: 3.61e-216.

### sanity checks

Chi-square p-value of public-seed (rho) bytes against uniform, per source:

- aws-lc-rs-1.19.0: p = 0.704
- boring-5.6.1: p = 0.001
- go-stdlib-go1.27.4: p = 0.606
- integritychain-fips203-0.5.0-fips204-0.5.0: p = 0.440
- kyber-py-1.2.0: p = 0.168
- kyber-py-1.2.0-round3: p = 0.989
- libcrux-ml-kem0.0.13-ml-dsa0.0.13: p = 0.299
- libgcrypt-1.12.4: p = 0.921
- liboqs-0.13.0-via-oqs-0.11.0: p = 0.797
- noble-post-quantum-0.8.0: p = 0.665
- node-crypto-v26.13.0-openssl-4.1.0: p = 0.676
- openssl-3.6.5: p = 0.453
- openssl-4.1.0: p = 0.934
- pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2: p = 0.215
- pyca-cryptography-51.0.1: p = 0.630
- rustcrypto-ml-kem0.3-ml-dsa0.1: p = 0.308
- wolfssl-5.9.4: p = 0.872

Random forest on raw public-key bytes, 5-fold CV source accuracy: 0.062 +- 0.006 (chance 0.059).

Population audit (duplicate keys, shared rho): 0 finding(s).

## ML-KEM-1024

8500 keys from 17 sources: aws-lc-rs-1.19.0, boring-5.6.1, go-stdlib-go1.27.4, integritychain-fips203-0.5.0-fips204-0.5.0, kyber-py-1.2.0, kyber-py-1.2.0-round3, libcrux-ml-kem0.0.13-ml-dsa0.0.13, libgcrypt-1.12.4, liboqs-0.13.0-via-oqs-0.11.0, noble-post-quantum-0.8.0, node-crypto-v26.13.0-openssl-4.1.0, openssl-3.6.5, openssl-4.1.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2, pyca-cryptography-51.0.1, rustcrypto-ml-kem0.3-ml-dsa0.1, wolfssl-5.9.4.

### public view

Sources fall into **1 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = boring-5.6.1 = go-stdlib-go1.27.4 = integritychain-fips203-0.5.0-fips204-0.5.0 = kyber-py-1.2.0 = kyber-py-1.2.0-round3 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = libgcrypt-1.12.4 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = node-crypto-v26.13.0-openssl-4.1.0 = openssl-3.6.5 = openssl-4.1.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = pyca-cryptography-51.0.1 = rustcrypto-ml-kem0.3-ml-dsa0.1 = wolfssl-5.9.4  
  no distinguishing feature

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.060 | n/a (one group) |
| 10 | 0.066 | n/a (one group) |
| 50 | 0.059 | n/a (one group) |

Chance for source top-1 is 0.059. Smallest corrected pairwise p-value: 0.57.

### private view

Sources fall into **4 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = integritychain-fips203-0.5.0-fips204-0.5.0 = kyber-py-1.2.0 = kyber-py-1.2.0-round3 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = libgcrypt-1.12.4 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = wolfssl-5.9.4  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.dk_check=ok`, `priv.format=expanded`, `priv.p8=n/a`
- boring-5.6.1 = go-stdlib-go1.27.4  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.dk_check=n/a`, `priv.format=seed`, `priv.p8=n/a`
- node-crypto-v26.13.0-openssl-4.1.0 = pyca-cryptography-51.0.1 = rustcrypto-ml-kem0.3-ml-dsa0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.dk_check=n/a`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`
- openssl-3.6.5 = openssl-4.1.0  
  `deriv.seed=fips`, `priv.both_consistent=True`, `priv.container=pkcs8`, `priv.dk_check=ok`, `priv.format=both`, `priv.p8=v0/params-absent/pub-0/attrs-0`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.232 | 1.000 |
| 10 | 0.238 | 1.000 |
| 50 | 0.306 | 1.000 |

Chance for source top-1 is 0.059. Smallest corrected pairwise p-value: 3.61e-216.

### sanity checks

Chi-square p-value of public-seed (rho) bytes against uniform, per source:

- aws-lc-rs-1.19.0: p = 0.894
- boring-5.6.1: p = 0.105
- go-stdlib-go1.27.4: p = 0.804
- integritychain-fips203-0.5.0-fips204-0.5.0: p = 0.730
- kyber-py-1.2.0: p = 0.146
- kyber-py-1.2.0-round3: p = 0.805
- libcrux-ml-kem0.0.13-ml-dsa0.0.13: p = 0.494
- libgcrypt-1.12.4: p = 0.191
- liboqs-0.13.0-via-oqs-0.11.0: p = 0.292
- noble-post-quantum-0.8.0: p = 0.001
- node-crypto-v26.13.0-openssl-4.1.0: p = 0.816
- openssl-3.6.5: p = 0.736
- openssl-4.1.0: p = 0.484
- pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2: p = 0.621
- pyca-cryptography-51.0.1: p = 0.947
- rustcrypto-ml-kem0.3-ml-dsa0.1: p = 0.842
- wolfssl-5.9.4: p = 0.734

Random forest on raw public-key bytes, 5-fold CV source accuracy: 0.061 +- 0.008 (chance 0.059).

Population audit (duplicate keys, shared rho): 0 finding(s).

## ML-DSA-44

8000 keys from 16 sources: aws-lc-rs-1.19.0, boring-5.6.1, dilithium-py-1.5.1, dilithium-py-1.5.1-round3, go-stdlib-go1.27.4, integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13, liboqs-0.13.0-via-oqs-0.11.0, noble-post-quantum-0.8.0, node-crypto-v26.13.0-openssl-4.1.0, openssl-3.6.5, openssl-4.1.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2, pyca-cryptography-51.0.1, rustcrypto-ml-kem0.3-ml-dsa0.1, wolfssl-5.9.4.

### public view

Sources fall into **2 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = boring-5.6.1 = dilithium-py-1.5.1 = go-stdlib-go1.27.4 = integritychain-fips203-0.5.0-fips204-0.5.0 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = node-crypto-v26.13.0-openssl-4.1.0 = openssl-3.6.5 = openssl-4.1.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = pyca-cryptography-51.0.1 = rustcrypto-ml-kem0.3-ml-dsa0.1 = wolfssl-5.9.4  
  `sig.verify=fips204-pure-emptyctx`
- dilithium-py-1.5.1-round3  
  `sig.verify=round3`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.125 | 1.000 |
| 10 | 0.130 | 1.000 |
| 50 | 0.113 | 1.000 |

Chance for source top-1 is 0.062. Smallest corrected pairwise p-value: 1.59e-215.

### private view

Sources fall into **7 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = go-stdlib-go1.27.4 = node-crypto-v26.13.0-openssl-4.1.0 = pyca-cryptography-51.0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`
- boring-5.6.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=seed`, `priv.p8=n/a`, `sign.mode=randomized`
- dilithium-py-1.5.1 = integritychain-fips203-0.5.0-fips204-0.5.0 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=expanded`, `priv.p8=n/a`, `sign.mode=randomized`
- dilithium-py-1.5.1-round3  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=r3-expanded`, `priv.p8=n/a`, `sign.mode=round3-deterministic`
- openssl-3.6.5 = openssl-4.1.0  
  `deriv.seed=fips`, `priv.both_consistent=True`, `priv.container=pkcs8`, `priv.format=both`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`
- rustcrypto-ml-kem0.3-ml-dsa0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=deterministic`
- wolfssl-5.9.4  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=expanded`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.445 | 1.000 |
| 10 | 0.435 | 1.000 |
| 50 | 0.475 | 1.000 |

Chance for source top-1 is 0.062. Smallest corrected pairwise p-value: 1.59e-216.

### sanity checks

Chi-square p-value of public-seed (rho) bytes against uniform, per source:

- aws-lc-rs-1.19.0: p = 0.938
- boring-5.6.1: p = 0.773
- dilithium-py-1.5.1: p = 0.319
- dilithium-py-1.5.1-round3: p = 0.584
- go-stdlib-go1.27.4: p = 0.468
- integritychain-fips203-0.5.0-fips204-0.5.0: p = 0.720
- libcrux-ml-kem0.0.13-ml-dsa0.0.13: p = 0.528
- liboqs-0.13.0-via-oqs-0.11.0: p = 0.960
- noble-post-quantum-0.8.0: p = 0.892
- node-crypto-v26.13.0-openssl-4.1.0: p = 0.780
- openssl-3.6.5: p = 0.999
- openssl-4.1.0: p = 0.786
- pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2: p = 0.986
- pyca-cryptography-51.0.1: p = 0.898
- rustcrypto-ml-kem0.3-ml-dsa0.1: p = 0.652
- wolfssl-5.9.4: p = 0.913

Random forest on raw public-key bytes, 5-fold CV source accuracy: 0.065 +- 0.007 (chance 0.062).

Population audit (duplicate keys, shared rho): 0 finding(s).

## ML-DSA-65

8000 keys from 16 sources: aws-lc-rs-1.19.0, boring-5.6.1, dilithium-py-1.5.1, dilithium-py-1.5.1-round3, go-stdlib-go1.27.4, integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13, liboqs-0.13.0-via-oqs-0.11.0, noble-post-quantum-0.8.0, node-crypto-v26.13.0-openssl-4.1.0, openssl-3.6.5, openssl-4.1.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2, pyca-cryptography-51.0.1, rustcrypto-ml-kem0.3-ml-dsa0.1, wolfssl-5.9.4.

### public view

Sources fall into **2 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = boring-5.6.1 = dilithium-py-1.5.1 = go-stdlib-go1.27.4 = integritychain-fips203-0.5.0-fips204-0.5.0 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = node-crypto-v26.13.0-openssl-4.1.0 = openssl-3.6.5 = openssl-4.1.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = pyca-cryptography-51.0.1 = rustcrypto-ml-kem0.3-ml-dsa0.1 = wolfssl-5.9.4  
  `sig.len=fips204`, `sig.verify=fips204-pure-emptyctx`
- dilithium-py-1.5.1-round3  
  `sig.len=round3`, `sig.verify=round3`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.126 | 1.000 |
| 10 | 0.105 | 1.000 |
| 50 | 0.138 | 1.000 |

Chance for source top-1 is 0.062. Smallest corrected pairwise p-value: 1.75e-215.

### private view

Sources fall into **7 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = go-stdlib-go1.27.4 = node-crypto-v26.13.0-openssl-4.1.0 = pyca-cryptography-51.0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`
- boring-5.6.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=seed`, `priv.p8=n/a`, `sign.mode=randomized`
- dilithium-py-1.5.1 = integritychain-fips203-0.5.0-fips204-0.5.0 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=expanded`, `priv.p8=n/a`, `sign.mode=randomized`
- dilithium-py-1.5.1-round3  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=r3-expanded`, `priv.p8=n/a`, `sign.mode=round3-deterministic`
- openssl-3.6.5 = openssl-4.1.0  
  `deriv.seed=fips`, `priv.both_consistent=True`, `priv.container=pkcs8`, `priv.format=both`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`
- rustcrypto-ml-kem0.3-ml-dsa0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=deterministic`
- wolfssl-5.9.4  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=expanded`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.445 | 1.000 |
| 10 | 0.435 | 1.000 |
| 50 | 0.475 | 1.000 |

Chance for source top-1 is 0.062. Smallest corrected pairwise p-value: 1.59e-216.

### sanity checks

Chi-square p-value of public-seed (rho) bytes against uniform, per source:

- aws-lc-rs-1.19.0: p = 0.343
- boring-5.6.1: p = 0.419
- dilithium-py-1.5.1: p = 0.308
- dilithium-py-1.5.1-round3: p = 0.330
- go-stdlib-go1.27.4: p = 0.356
- integritychain-fips203-0.5.0-fips204-0.5.0: p = 0.525
- libcrux-ml-kem0.0.13-ml-dsa0.0.13: p = 0.200
- liboqs-0.13.0-via-oqs-0.11.0: p = 0.489
- noble-post-quantum-0.8.0: p = 0.506
- node-crypto-v26.13.0-openssl-4.1.0: p = 0.068
- openssl-3.6.5: p = 0.652
- openssl-4.1.0: p = 0.252
- pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2: p = 0.246
- pyca-cryptography-51.0.1: p = 0.849
- rustcrypto-ml-kem0.3-ml-dsa0.1: p = 0.813
- wolfssl-5.9.4: p = 0.623

Random forest on raw public-key bytes, 5-fold CV source accuracy: 0.058 +- 0.006 (chance 0.062).

Population audit (duplicate keys, shared rho): 0 finding(s).

## ML-DSA-87

8000 keys from 16 sources: aws-lc-rs-1.19.0, boring-5.6.1, dilithium-py-1.5.1, dilithium-py-1.5.1-round3, go-stdlib-go1.27.4, integritychain-fips203-0.5.0-fips204-0.5.0, libcrux-ml-kem0.0.13-ml-dsa0.0.13, liboqs-0.13.0-via-oqs-0.11.0, noble-post-quantum-0.8.0, node-crypto-v26.13.0-openssl-4.1.0, openssl-3.6.5, openssl-4.1.0, pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2, pyca-cryptography-51.0.1, rustcrypto-ml-kem0.3-ml-dsa0.1, wolfssl-5.9.4.

### public view

Sources fall into **2 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = boring-5.6.1 = dilithium-py-1.5.1 = go-stdlib-go1.27.4 = integritychain-fips203-0.5.0-fips204-0.5.0 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = node-crypto-v26.13.0-openssl-4.1.0 = openssl-3.6.5 = openssl-4.1.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2 = pyca-cryptography-51.0.1 = rustcrypto-ml-kem0.3-ml-dsa0.1 = wolfssl-5.9.4  
  `sig.len=fips204`, `sig.verify=fips204-pure-emptyctx`
- dilithium-py-1.5.1-round3  
  `sig.len=round3`, `sig.verify=round3`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.130 | 1.000 |
| 10 | 0.138 | 1.000 |
| 50 | 0.163 | 1.000 |

Chance for source top-1 is 0.062. Smallest corrected pairwise p-value: 1.75e-215.

### private view

Sources fall into **7 group(s)** that can be told apart (chi-square, Bonferroni-corrected, alpha = 0.01):

- aws-lc-rs-1.19.0 = go-stdlib-go1.27.4 = node-crypto-v26.13.0-openssl-4.1.0 = pyca-cryptography-51.0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`
- boring-5.6.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=seed`, `priv.p8=n/a`, `sign.mode=randomized`
- dilithium-py-1.5.1 = integritychain-fips203-0.5.0-fips204-0.5.0 = libcrux-ml-kem0.0.13-ml-dsa0.0.13 = liboqs-0.13.0-via-oqs-0.11.0 = noble-post-quantum-0.8.0 = pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=expanded`, `priv.p8=n/a`, `sign.mode=randomized`
- dilithium-py-1.5.1-round3  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=raw`, `priv.format=r3-expanded`, `priv.p8=n/a`, `sign.mode=round3-deterministic`
- openssl-3.6.5 = openssl-4.1.0  
  `deriv.seed=fips`, `priv.both_consistent=True`, `priv.container=pkcs8`, `priv.format=both`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`
- rustcrypto-ml-kem0.3-ml-dsa0.1  
  `deriv.seed=fips`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=seed`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=deterministic`
- wolfssl-5.9.4  
  `deriv.seed=no-seed`, `priv.both_consistent=n/a`, `priv.container=pkcs8`, `priv.format=expanded`, `priv.p8=v0/params-absent/pub-0/attrs-0`, `sign.mode=randomized`

| batch size | source top-1 | group top-1 |
|---|---|---|
| 1 | 0.445 | 1.000 |
| 10 | 0.435 | 1.000 |
| 50 | 0.475 | 1.000 |

Chance for source top-1 is 0.062. Smallest corrected pairwise p-value: 1.59e-216.

### sanity checks

Chi-square p-value of public-seed (rho) bytes against uniform, per source:

- aws-lc-rs-1.19.0: p = 0.442
- boring-5.6.1: p = 0.784
- dilithium-py-1.5.1: p = 0.023
- dilithium-py-1.5.1-round3: p = 0.708
- go-stdlib-go1.27.4: p = 0.165
- integritychain-fips203-0.5.0-fips204-0.5.0: p = 0.367
- libcrux-ml-kem0.0.13-ml-dsa0.0.13: p = 0.699
- liboqs-0.13.0-via-oqs-0.11.0: p = 0.099
- noble-post-quantum-0.8.0: p = 0.892
- node-crypto-v26.13.0-openssl-4.1.0: p = 0.197
- openssl-3.6.5: p = 0.646
- openssl-4.1.0: p = 0.904
- pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2: p = 0.236
- pyca-cryptography-51.0.1: p = 0.516
- rustcrypto-ml-kem0.3-ml-dsa0.1: p = 0.993
- wolfssl-5.9.4: p = 0.778

Random forest on raw public-key bytes, 5-fold CV source accuracy: 0.064 +- 0.006 (chance 0.062).

Population audit (duplicate keys, shared rho): 0 finding(s).
