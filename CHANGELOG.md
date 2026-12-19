# Changelog

## [0.1.62](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.61...cryptanalysis-v0.1.62) (2026-12-19)


### Features

* **cuda:** Blackwell sm_120 PDP2ht linearized half-trace 2-decomposition kernel for Koblitz curves ([59deddb](https://github.com/isogeny-labs/cryptanalysis/commit/59deddb6d0acaea49e58957b185566a2946ac929))
* **cuda:** Blackwell sm_120 PDP2ht linearized half-trace 2-decomposition kernel for Koblitz curves ([77313e3](https://github.com/isogeny-labs/cryptanalysis/commit/77313e3f258b5f6acbc722b58af5591b05e7caa3))
* **ecc2k130:** CUDA engines for Zhang's L[1/2] ECDLP on ECC2K-130 ([ae299f1](https://github.com/isogeny-labs/cryptanalysis/commit/ae299f112b24fcd3066ad0bd89791bb5dfd7f3d7))
* **ecc2k130:** CUDA engines for Zhang's L[1/2] ECDLP on ECC2K-130 ([b28870a](https://github.com/isogeny-labs/cryptanalysis/commit/b28870af64f83cfb44be129c529b3e5f9bc8a847))
* **ecdlp-ic:** add Rust ATJCS Hasse-jet & Catalecticant Pure-IC solver ([065d100](https://github.com/isogeny-labs/cryptanalysis/commit/065d100e47967101ba20c386120cb0e987e98891))
* **graeffe-membership:** replay-check stage (re-runs the panel from the frozen streams and compares every verdict and counter with the published rows) ([390b244](https://github.com/isogeny-labs/cryptanalysis/commit/390b24438758291e6bd8aba0b31547faf5d248be))
* **highgenus:** specialised k=2 product for odd extension fields behind --fast-fq-mul ([a0cab89](https://github.com/isogeny-labs/cryptanalysis/commit/a0cab890aa9c1550fbf8a0b4801a664165acb3e6))
* **suite:** Zhang sphere-sum search-layer instrument for the ECC2K-130 family, Stage A protocol frozen ([e334483](https://github.com/isogeny-labs/cryptanalysis/commit/e334483aeb59b22b3bf9d8d48c814636d1aab0bd))
* **suite:** ZS-1a instrument, minimal common-weight table length H_min(B, h), protocol frozen ([c71fcb5](https://github.com/isogeny-labs/cryptanalysis/commit/c71fcb5601f38c9f0f89adb2a4d6a73099088685))
* **zhang:** map the L[1/2] sphere-sum constant and score every lever against sqrt 6 ([edd2c19](https://github.com/isogeny-labs/cryptanalysis/commit/edd2c19e96534fed141056c83b95719875a7fc01))
* **zs2:** the s = d grid runs, and amendment A3 extends it to correlated forms ([3ffabfc](https://github.com/isogeny-labs/cryptanalysis/commit/3ffabfc88fcbe90859355b8a6e5824c58b72e3ae))
* **zs2:** the scale-group instrument, and amendment A1 on the control ([0ab1d49](https://github.com/isogeny-labs/cryptanalysis/commit/0ab1d49a5b647bd76b2cee2ea7a14d3ee1ca7bf1))
* **zs2:** the scale-group product does not concentrate - H0 confirmed, H1 and H2 refuted ([ca1c790](https://github.com/isogeny-labs/cryptanalysis/commit/ca1c790fc126ce892e2bc9c575149255c682ddef))


### Bug Fixes

* **graeffe-membership:** the replay check re-runs the rho reference too, so its rows are compared instead of reported as a sentinel ([36d72d7](https://github.com/isogeny-labs/cryptanalysis/commit/36d72d72ee004eaed4c9026d190448a444a81100))
* **pcc:** re-chain this study's two ledger entries onto main's tip ([bb85763](https://github.com/isogeny-labs/cryptanalysis/commit/bb85763545710f4e8857fcce56e4fb7acd0907a6))
* six confirmed correctness defects from the 2026-12-12 audit ([c91c39b](https://github.com/isogeny-labs/cryptanalysis/commit/c91c39b9d051826e04a9976d15d72fc294da39e1))
* **test_wide_ffi:** run off-curve predicate checks before caw_free(k1) ([9c85015](https://github.com/isogeny-labs/cryptanalysis/commit/9c850157fc10eb8351638e4acc116ba11c6af0a4))


### Performance

* **cuda:** 32-bit binomial fold in PDP2ht batch kernel ([52c05f8](https://github.com/isogeny-labs/cryptanalysis/commit/52c05f837410d8d9e9b6ab650fb2e9b873eb43ff))
* **cuda:** 32-bit binomial fold in PDP2ht batch kernel ([0d92930](https://github.com/isogeny-labs/cryptanalysis/commit/0d92930a78411a5b569c1846af6eb2ccc9021188))
* **cuda:** branchless GF(2^n) reduction specializations in PDP2ht batch kernel ([f88eec5](https://github.com/isogeny-labs/cryptanalysis/commit/f88eec5df37badc909dd7d29e25cd0eb2d858e4a))
* **cuda:** branchless GF(2^n) reduction specializations in PDP2ht batch kernel ([13948e6](https://github.com/isogeny-labs/cryptanalysis/commit/13948e6c35d67d92146e2ee5efd338a681c041de))
* **cuda:** PDP2ht batch workspace in dynamic smem sized by l, 5 blocks/SM at n=29 ([2d03890](https://github.com/isogeny-labs/cryptanalysis/commit/2d03890c5615ee091ca2502d23ba3d7ef5301458))
* **cuda:** PDP2ht batch workspace in dynamic smem sized by l, 5 blocks/SM at n=29 ([ec08446](https://github.com/isogeny-labs/cryptanalysis/commit/ec08446eb917a8d78ec62cb6caacdc1d8e3284c4))
* **cuda:** PDP2ht persistent grid + 5-blocks/SM occupancy, 1.08x on sm_120 ([d0f63c7](https://github.com/isogeny-labs/cryptanalysis/commit/d0f63c7bd9864e9b46fb500fa9a54a9c6996797b))
* **cuda:** PDP2ht persistent grid + 5-blocks/SM occupancy, 1.08x on sm_120 ([f90f380](https://github.com/isogeny-labs/cryptanalysis/commit/f90f380c8567cf866662b8293e36ad835e7cce6a))
* **cuda:** single dual-RHS RREF for both eps in PDP2ht batch setup ([fcf190a](https://github.com/isogeny-labs/cryptanalysis/commit/fcf190a290f55615b7850e77717627f022e121d8))
* **cuda:** single dual-RHS RREF for both eps in PDP2ht batch setup ([1c1b547](https://github.com/isogeny-labs/cryptanalysis/commit/1c1b5470dec902f25de10dfb55974733cbb0c550))
* **cuda:** split 64-bit reduction extraction to 32-bit funnel shift (K12) ([2c75ead](https://github.com/isogeny-labs/cryptanalysis/commit/2c75eadfb0c2a8796da909f8e13dde633aa0a0e9))
* **ecc2k130:** 1.22x-1.69x ecdlp-rr131 Gram and fused kernels (103.5 Gmul/s at k=0) ([8f3d9d0](https://github.com/isogeny-labs/cryptanalysis/commit/8f3d9d0c776e3c21bd028dcc77653578d1a07c3d))
* **ecc2k130:** 1.22x-1.69x ecdlp-rr131 Gram and fused kernels (103.5 Gmul/s at k=0) ([413e293](https://github.com/isogeny-labs/cryptanalysis/commit/413e293081dd170dd70c2aba8a0b82567bb59228))
* **ecc2k130:** 1.58x-3.93x ecdlp-net131 --sphere-solve via batched multi-bucket GPU launches ([9cd365c](https://github.com/isogeny-labs/cryptanalysis/commit/9cd365c65eeff908374508920294f3ca293b85cf))
* **ecc2k130:** 1.58x-3.94x ecdlp-net131 --sphere-solve via batched multi-bucket GPU launches ([722090e](https://github.com/isogeny-labs/cryptanalysis/commit/722090e1b9a55dde9b988c85e9171f4c60c90ffb))
* **ecc2k130:** 6.5x-6.9x ecdlp-gauss131 via zero-stack shared-memory plan and batched phasor recurrence ([edc6a97](https://github.com/isogeny-labs/cryptanalysis/commit/edc6a97e178608c3dfa1bf852345c7ac773cf154))
* **ecc2k130:** 6.5x-6.9x ecdlp-gauss131 via zero-stack shared-memory plan and batched phasor recurrence ([f1bd1c4](https://github.com/isogeny-labs/cryptanalysis/commit/f1bd1c46e549eeaa247f6557f03024ece57c8558))
* **f4:** 1.22x f4_gf2_decide_batch echelon via owned-index state and a 48-register cap ([03789f4](https://github.com/isogeny-labs/cryptanalysis/commit/03789f474b68ede2d42b37ce8ca032897d75af60))
* **f4:** 1.22x f4_gf2_decide_batch echelon via owned-index state and a 48-register cap ([dea3d44](https://github.com/isogeny-labs/cryptanalysis/commit/dea3d448617447647fb85c86dd5404a99fc34f99))
* **f4:** 1.45x F4 GPU decide stage via pinned staging, 5 blocks/SM, and persistent host packing ([7055459](https://github.com/isogeny-labs/cryptanalysis/commit/7055459b4bee2b1f80be8168c85adbed38d2616b))
* **f4:** 1.45x F4 GPU decide stage via pinned staging, 5 blocks/SM, and persistent host packing ([07bb3c4](https://github.com/isogeny-labs/cryptanalysis/commit/07bb3c4c77a18d90765fef9b90e88277bf01f7be))
* **pdp2ht:** CLMUL field mul + chain target init in Koblitz E2E (gen 4-15x, cold 1.7-3.2x) ([01a4a29](https://github.com/isogeny-labs/cryptanalysis/commit/01a4a29e2c63f1533e1333882e1558c7338ee4db))
* **pdp2ht:** CLMUL field multiplication + chain target init in Koblitz E2E ([76281f8](https://github.com/isogeny-labs/cryptanalysis/commit/76281f81ac1586d85e5d3918b998e63c06ed4355))
* **pdp2ht:** compile-time-NB byte-table application (K43) ([54b0d9d](https://github.com/isogeny-labs/cryptanalysis/commit/54b0d9d2623fca63fb84715ceb610d05a7954537))
* **pdp2ht:** compile-time-NB byte-table application (K43) — 1.0788x on n29 cold kernel ([4fff1af](https://github.com/isogeny-labs/cryptanalysis/commit/4fff1aff706ab7660dad506320214ab8e07bdb38))

## [0.1.61](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.60...cryptanalysis-v0.1.61) (2026-12-10)


### Features

* **papers:** genus-3 cover obstruction for prime-field ECDLP ([6186595](https://github.com/isogeny-labs/cryptanalysis/commit/618659567697ba47dae60cc848cbfd8a0530658e))

## [0.1.60](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.59...cryptanalysis-v0.1.60) (2026-12-09)


### Features

* **ecdlp:** cube-root / preprocessing tradeoff for prime-field interval ECDLP ([691cfab](https://github.com/isogeny-labs/cryptanalysis/commit/691cfab3074e1ea876e2de7c1949f287de074161))
* **ecdlp:** cube-root / preprocessing tradeoff for prime-field interval ECDLP ([d7fe67a](https://github.com/isogeny-labs/cryptanalysis/commit/d7fe67aa5bac529373dd4ffb8cc47b8679c73382))

## [0.1.59](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.58...cryptanalysis-v0.1.59) (2026-12-09)


### Features

* **cryptanalysis:** invariant-subspace technique-panel lane ([8c02765](https://github.com/isogeny-labs/cryptanalysis/commit/8c0276588846e7c905da146b4a5508cc8a0c78a7))
* **cryptanalysis:** invariant-subspace technique-panel lane ([a7b6605](https://github.com/isogeny-labs/cryptanalysis/commit/a7b6605947c52d7756f3be6a7b40d2b6e6570ccc))

## [0.1.58](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.57...cryptanalysis-v0.1.58) (2026-12-09)


### Features

* **cryptanalysis:** truncated-differential technique-panel lane ([fe7a6b1](https://github.com/isogeny-labs/cryptanalysis/commit/fe7a6b1edb4786f3fcd03a6102b41792a4fb3049))
* **cryptanalysis:** truncated-differential technique-panel lane ([a0ee072](https://github.com/isogeny-labs/cryptanalysis/commit/a0ee072702e928874724d575d4b44eb73c12e00e))

## [0.1.57](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.56...cryptanalysis-v0.1.57) (2026-12-09)


### Features

* **cryptanalysis:** 3DES (EDE3) as a sym_ir Primitive + cipher-registry entry ([2cbae45](https://github.com/isogeny-labs/cryptanalysis/commit/2cbae45519a9e15c2b13871ef15ab474a6c73c70))
* **cryptanalysis:** AEGIS-128L state update as a sym_ir Primitive + cipher-registry entry ([b3f66ce](https://github.com/isogeny-labs/cryptanalysis/commit/b3f66ce54cdffaff2432a8d2b4001e3806836a65))
* **cryptanalysis:** AEGIS-256 state update as a sym_ir Primitive + cipher-registry entry ([9814c47](https://github.com/isogeny-labs/cryptanalysis/commit/9814c47d34d2d6ebc8e17d75d28a7e25edce2303))
* **cryptanalysis:** AES round function as a sym_ir Primitive + cipher-registry entry ([822ac4d](https://github.com/isogeny-labs/cryptanalysis/commit/822ac4d85769b2fbf90b9d1ffba9aba4524eb624))
* **cryptanalysis:** algebraic/linearisation (XSL) technique-panel lane ([676ad1e](https://github.com/isogeny-labs/cryptanalysis/commit/676ad1ec8953dc7f133af699e3687dc9f72b15cd))
* **cryptanalysis:** ArxOp::Mul — modular multiplication mod 2^word_bits (IR extension) ([0130f79](https://github.com/isogeny-labs/cryptanalysis/commit/0130f79a1b5ace75cfc6518e2792555291e4c06c))
* **cryptanalysis:** Blowfish as a sym_ir Primitive + cipher-registry entry ([866af7d](https://github.com/isogeny-labs/cryptanalysis/commit/866af7dd4d155dd8357c559aaeec1e6ee9e25468))
* **cryptanalysis:** CAST5 as a sym_ir Primitive + cipher-registry entry ([ed6e15a](https://github.com/isogeny-labs/cryptanalysis/commit/ed6e15a30286a73309bc0331cb789a0f772acf4a))
* **cryptanalysis:** Grain v1 as a sym_ir Primitive + cipher-registry entry ([481b183](https://github.com/isogeny-labs/cryptanalysis/commit/481b183427aad46f8fa93452715713b1b0c3969d))
* **cryptanalysis:** IDEA as a sym_ir Primitive + cipher-registry entry ([736e4e0](https://github.com/isogeny-labs/cryptanalysis/commit/736e4e0ca8475199e6e029e716db30c27abf4fce))
* **cryptanalysis:** Lucifer as a sym_ir Primitive + cipher-registry entry ([63a43d9](https://github.com/isogeny-labs/cryptanalysis/commit/63a43d9971cd6109ebb1fca89db4b65aec932015))
* **cryptanalysis:** MARS as a sym_ir Primitive + cipher-registry entry ([dd7306a](https://github.com/isogeny-labs/cryptanalysis/commit/dd7306adc83b7fc4a8e16492e9ac4acbf0a92619))
* **cryptanalysis:** RC4 as a sym_ir Primitive + cipher-registry entry ([93df047](https://github.com/isogeny-labs/cryptanalysis/commit/93df0474ae47381281a5e55e2b51890d78bda89f))
* **cryptanalysis:** RC6 as a sym_ir Primitive + cipher-registry entry ([d976160](https://github.com/isogeny-labs/cryptanalysis/commit/d9761607b7cc747087b1586f854dd5f2008d9602))
* **cryptanalysis:** SAFER-K-64 as a sym_ir Primitive + cipher-registry entry ([4aa19dd](https://github.com/isogeny-labs/cryptanalysis/commit/4aa19dd9e1bbf490390341c742dca7266eab9c20))
* **cryptanalysis:** Salsa20 as a sym_ir Primitive + cipher-registry entry ([b260cce](https://github.com/isogeny-labs/cryptanalysis/commit/b260cce135c60c6d4f5a1b72b47d7068746c5efc))
* **cryptanalysis:** slide-attack structure detection as a sym_techniques panel technique ([fe4d20d](https://github.com/isogeny-labs/cryptanalysis/commit/fe4d20dd1c87f749a25045b2cb6e65b1b3e42972))
* **cryptanalysis:** TEA as a sym_ir Primitive + cipher-registry entry ([c70b03f](https://github.com/isogeny-labs/cryptanalysis/commit/c70b03f54eab1f1c81c70ae411ed81ade8f53e55))
* **cryptanalysis:** ThreeFish-1024 as a sym_ir Primitive + cipher-registry entry ([25c2d14](https://github.com/isogeny-labs/cryptanalysis/commit/25c2d144fca44fa9aeaf800c23aa010eaf6a379d))
* **cryptanalysis:** ThreeFish-512 as a sym_ir Primitive + cipher-registry entry ([873cd15](https://github.com/isogeny-labs/cryptanalysis/commit/873cd156d5d10636d1a5d946602fb0138f8d9011))
* **cryptanalysis:** Trivium as a sym_ir Primitive + cipher-registry entry ([9415fbb](https://github.com/isogeny-labs/cryptanalysis/commit/9415fbb6c2aa7fc04f47ebc448319cc69b13b178))
* **cryptanalysis:** Twofish as a sym_ir Primitive + cipher-registry entry ([b23ba3a](https://github.com/isogeny-labs/cryptanalysis/commit/b23ba3a65d0cc40716ab830ad55ea34670a92417))
* **cryptanalysis:** XTEA as a sym_ir Primitive + cipher-registry entry ([79540c4](https://github.com/isogeny-labs/cryptanalysis/commit/79540c487b0294d9dfbd93a47aa32fd4fa0dbbc7))

## [0.1.56](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.55...cryptanalysis-v0.1.56) (2026-12-08)


### Features

* **cryptanalysis:** ArxOp::MulMod65537 — IDEA modular multiplication (IR extension) ([2cd682a](https://github.com/isogeny-labs/cryptanalysis/commit/2cd682a602566e72f0b388283344bb142ec5e64b))
* **cryptanalysis:** ArxOp::MulMod65537 — IDEA modular multiplication (IR extension) ([d7a7dea](https://github.com/isogeny-labs/cryptanalysis/commit/d7a7dea821e3938912fa74a1d49429aa9d0271c0))
* **cryptanalysis:** RC5 as a sym_ir Primitive + cipher-registry entry ([48bbe05](https://github.com/isogeny-labs/cryptanalysis/commit/48bbe05aa694edaa4e1470e988cd0f530cb4c05c))
* **cryptanalysis:** RC5 as a sym_ir Primitive + cipher-registry entry ([fba08e6](https://github.com/isogeny-labs/cryptanalysis/commit/fba08e66e2c08d2bdea2c767e1fc67525b749cd2))
* **cryptanalysis:** ThreeFish-256 as a sym_ir Primitive + cipher-registry entry ([398635b](https://github.com/isogeny-labs/cryptanalysis/commit/398635b5c6e1580500afa5060403fca98229958e))
* **cryptanalysis:** ThreeFish-256 as a sym_ir Primitive + cipher-registry entry ([e1c3ebb](https://github.com/isogeny-labs/cryptanalysis/commit/e1c3ebb38bff6c32c62da9327fc82aec8cf52dbe))

## [0.1.55](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.54...cryptanalysis-v0.1.55) (2026-12-08)


### Features

* **cryptanalysis:** dynamic rotation ops — ArxOp::RotlKey / RotlReg (IR extension) ([96be560](https://github.com/isogeny-labs/cryptanalysis/commit/96be560b96e9bb36cbe197bc62fab23c0035ea06))
* **cryptanalysis:** RC5 as a sym_ir Primitive + cipher-registry entry ([44b849c](https://github.com/isogeny-labs/cryptanalysis/commit/44b849c25a13a046e1c03f114a4e95dafa4ce5db))

## [0.1.54](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.53...cryptanalysis-v0.1.54) (2026-12-08)


### Features

* **cryptanalysis:** dynamic rotation ops — ArxOp::RotlKey / RotlReg (IR extension) ([dba081c](https://github.com/isogeny-labs/cryptanalysis/commit/dba081c870acc239e11804e533289ff5e12d3dac))
* **cryptanalysis:** Layer::SboxLookup — non-square S-box layers (first sym_ir vocabulary extension) ([c7a0bbb](https://github.com/isogeny-labs/cryptanalysis/commit/c7a0bbbc551e73589061b9dbc25e964e23cf8566))
* **cryptanalysis:** Layer::SboxLookup — non-square S-box layers (first sym_ir vocabulary extension) ([ef8c78e](https://github.com/isogeny-labs/cryptanalysis/commit/ef8c78eca4af2c0c5f5ad62b9e35c0610ab33904))

## [0.1.53](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.52...cryptanalysis-v0.1.53) (2026-12-08)


### Features

* **cryptanalysis:** Layer::SboxLookup — non-square S-box layers (IR extension) ([953d494](https://github.com/isogeny-labs/cryptanalysis/commit/953d49428e8ff185c3c44575d20a032078f119fc))

## [0.1.52](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.51...cryptanalysis-v0.1.52) (2026-12-08)


### Features

* **cryptanalysis:** SEED reduced-round arm + WP6 panel instance ([40db1ba](https://github.com/isogeny-labs/cryptanalysis/commit/40db1ba67d6a814c3974bacb8c9ec547cc972bf5))

## [0.1.51](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.50...cryptanalysis-v0.1.51) (2026-12-08)


### Features

* **cryptanalysis:** reduced-round arms + WP6 panel instances for ARIA-128, Kuznyechik, Magma, HIGHT ([6332e02](https://github.com/isogeny-labs/cryptanalysis/commit/6332e025f08b1e7a37fbc36d06b4cda7760360b6))
* **cryptanalysis:** reduced-round arms + WP6 panel instances for ARIA-128, Kuznyechik, Magma, HIGHT ([2c13499](https://github.com/isogeny-labs/cryptanalysis/commit/2c1349996883a3e2704ab3c1e492e0289ee8b74a))
* **cryptanalysis:** SEED as a sym_ir Primitive + cipher-registry entry ([469dc4f](https://github.com/isogeny-labs/cryptanalysis/commit/469dc4f644e6bd94248c52c10258a0fe3f05cd28))

## [0.1.50](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.49...cryptanalysis-v0.1.50) (2026-12-08)


### Features

* **cryptanalysis:** HIGHT as a sym_ir Primitive + cipher-registry entry ([e9d37be](https://github.com/isogeny-labs/cryptanalysis/commit/e9d37be85ad8e9a32e1cb5c9897db7269b893ec0))

## [0.1.49](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.48...cryptanalysis-v0.1.49) (2026-12-08)


### Features

* **cryptanalysis:** GOST Magma as a sym_ir Primitive + cipher-registry entry ([2775687](https://github.com/isogeny-labs/cryptanalysis/commit/2775687c74666fad295e367aff5d7f984cc858f6))
* **cryptanalysis:** GOST Magma as a sym_ir Primitive + cipher-registry entry ([976166b](https://github.com/isogeny-labs/cryptanalysis/commit/976166b930e545b3326dbc1999c16882c0c5a9c7))

## [0.1.48](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.47...cryptanalysis-v0.1.48) (2026-12-08)


### Features

* **cryptanalysis:** ARIA-128 as a sym_ir Primitive + cipher-registry entry ([035f2a6](https://github.com/isogeny-labs/cryptanalysis/commit/035f2a6243cf5c1a6c90d900d873517383bd6d56))
* **cryptanalysis:** ARIA-128 as a sym_ir Primitive + cipher-registry entry ([266cac3](https://github.com/isogeny-labs/cryptanalysis/commit/266cac329fc8b91415e175d94a2958bd51f74fa8))
* **cryptanalysis:** Kuznyechik as a sym_ir Primitive + cipher-registry entry ([57b0f45](https://github.com/isogeny-labs/cryptanalysis/commit/57b0f4504cefa4fe08a8cdd47efd2214d85e3303))
* **cryptanalysis:** Kuznyechik as a sym_ir Primitive + cipher-registry entry ([7c7a08a](https://github.com/isogeny-labs/cryptanalysis/commit/7c7a08a61770232b2de2c154c608f71051d52ecf))
* **cryptanalysis:** Kuznyechik as a sym_ir Primitive + cipher-registry entry ([dfc5ca0](https://github.com/isogeny-labs/cryptanalysis/commit/dfc5ca0dfd133d95006fd3e5a206e1deb0c29f51))

## [0.1.47](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.46...cryptanalysis-v0.1.47) (2026-12-08)


### Features

* **cryptanalysis:** ARIA as a sym_ir Primitive + cipher-registry entry ([1509dc8](https://github.com/isogeny-labs/cryptanalysis/commit/1509dc837591145b1c6ae3c18322c3acd33a0d28))
* **cryptanalysis:** division_property width-9 support + MISTY1/KASUMI panel instances ([1ba25f4](https://github.com/isogeny-labs/cryptanalysis/commit/1ba25f4164e8337f157324580e6617f91176bcf0))
* **cryptanalysis:** division_property width-9 support + MISTY1/KASUMI panel instances ([7db7767](https://github.com/isogeny-labs/cryptanalysis/commit/7db77673526cf38182b6ac8ced7878231b2195ca))

## [0.1.46](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.45...cryptanalysis-v0.1.46) (2026-12-08)


### Features

* **cryptanalysis:** WP6 panel instances + reduced-round arms for the five new ciphers ([fb18850](https://github.com/isogeny-labs/cryptanalysis/commit/fb188506fa73fdb387acbd15e33de89866deab3a))

## [0.1.45](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.44...cryptanalysis-v0.1.45) (2026-12-08)


### Features

* **cryptanalysis:** KASUMI as a sym_ir Primitive + cipher-registry entry ([abbe33d](https://github.com/isogeny-labs/cryptanalysis/commit/abbe33d63c65aed5dfc5a737bb049b1053fd2e6d))

## [0.1.44](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.43...cryptanalysis-v0.1.44) (2026-12-08)


### Features

* **cryptanalysis:** KASUMI as a sym_ir Primitive + cipher-registry entry ([4980717](https://github.com/isogeny-labs/cryptanalysis/commit/49807179b2af9011927624c2295fdd12d4399a20))
* **cryptanalysis:** MISTY1 as a sym_ir Primitive + cipher-registry entry ([306df8f](https://github.com/isogeny-labs/cryptanalysis/commit/306df8faac3b128470c5642e3deef751d62f3732))
* **cryptanalysis:** MISTY1 as a sym_ir Primitive + cipher-registry entry ([668838d](https://github.com/isogeny-labs/cryptanalysis/commit/668838d14ac536ca83f3669467c2c8e33cae477e))

## [0.1.43](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.42...cryptanalysis-v0.1.43) (2026-12-08)


### Features

* **cryptanalysis:** MISTY1 as a sym_ir Primitive + cipher-registry entry ([221b569](https://github.com/isogeny-labs/cryptanalysis/commit/221b5690d73ef732f4d2bdd9b716c30d1bbce375))
* **cryptanalysis:** Skipjack as a sym_ir Primitive + cipher-registry entry ([a63b413](https://github.com/isogeny-labs/cryptanalysis/commit/a63b41363cd16407e96e218d3b9349bf4f552479))

## [0.1.42](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.41...cryptanalysis-v0.1.42) (2026-12-08)


### Features

* **cryptanalysis:** Skipjack as a sym_ir Primitive + cipher-registry entry ([990c4a2](https://github.com/isogeny-labs/cryptanalysis/commit/990c4a2b202f6a8f9ab2a81747a22777ab71d155))

## [0.1.41](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.40...cryptanalysis-v0.1.41) (2026-12-08)


### Features

* **cryptanalysis:** FEAL-8 as a sym_ir Primitive + cipher-registry entry ([5dc52bd](https://github.com/isogeny-labs/cryptanalysis/commit/5dc52bd925c0d4d1b9ea646e9bba24c1afc2f9b9))
* **cryptanalysis:** SQUARE as a sym_ir Primitive + cipher-registry entry ([bef0881](https://github.com/isogeny-labs/cryptanalysis/commit/bef08815e4081a679f98747388c4d6a13391b6f1))

## [0.1.40](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.39...cryptanalysis-v0.1.40) (2026-12-08)


### Features

* **cryptanalysis:** FEAL-8 as a sym_ir Primitive + cipher-registry entry ([de28f79](https://github.com/isogeny-labs/cryptanalysis/commit/de28f79577d983574559447a8bcbeb8db3613ac2))

## [0.1.39](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.38...cryptanalysis-v0.1.39) (2026-12-08)


### Features

* **cryptanalysis:** MD-adapters for RIPEMD-160 and Tiger — length-extension/Joux/differential-bias reach the rest of the MD zoo ([81a7bf0](https://github.com/isogeny-labs/cryptanalysis/commit/81a7bf05d06026c26a447f13f5cd33edbc26db44))

## [0.1.38](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.37...cryptanalysis-v0.1.38) (2026-12-08)


### Features

* **cryptanalysis:** ISD decoding attacks (Prange, Lee-Brickell, Stern) — work PR for [#2422](https://github.com/isogeny-labs/cryptanalysis/issues/2422) ([14d3ab3](https://github.com/isogeny-labs/cryptanalysis/commit/14d3ab3a51763815eddc32eab70a2db89918159a))
* **cryptanalysis:** ISD decoding attacks (Prange, Lee-Brickell, Stern) for binary codes ([d72b9df](https://github.com/isogeny-labs/cryptanalysis/commit/d72b9dfe9b34dc90cae13bf3be93027277e54b38))

## [0.1.37](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.36...cryptanalysis-v0.1.37) (2026-12-08)


### Features

* **cryptanalysis:** ISD decoding attacks (Prange, Lee-Brickell, Stern) for the code-based PQ schemes ([09e7969](https://github.com/isogeny-labs/cryptanalysis/commit/09e7969fbc66c7031750f59c409b7b95c7485399))

## [0.1.36](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.35...cryptanalysis-v0.1.36) (2026-12-08)


### Bug Fixes

* avoid forced inline on ARM target-feature function ([09059fe](https://github.com/isogeny-labs/cryptanalysis/commit/09059fece93b2c219723fc3d334b019130ca9030))

## [0.1.35](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.34...cryptanalysis-v0.1.35) (2026-12-08)


### Bug Fixes

* use runner rustup in CLI release ([57d71af](https://github.com/isogeny-labs/cryptanalysis/commit/57d71afa9b65e59513030bc4dc582007e04101d4))

## [0.1.34](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.33...cryptanalysis-v0.1.34) (2026-12-07)


### Features

* mirror plane quartic Picard transfer ([6fcaef9](https://github.com/isogeny-labs/cryptanalysis/commit/6fcaef9e63c5d55796e405a3141082112e66a705))

## [0.1.33](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.32...cryptanalysis-v0.1.33) (2026-12-07)


### Features

* add Rust access to fixed IC checkpoints ([42bb371](https://github.com/isogeny-labs/cryptanalysis/commit/42bb371370e87314070ff34a0619db3ccf100392))
* support native ECC2K-130 checkpoint basis ([c104971](https://github.com/isogeny-labs/cryptanalysis/commit/c10497162467f62efd89fd004eff508c2cffb91b))

## [0.1.32](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.31...cryptanalysis-v0.1.32) (2026-12-07)


### Bug Fixes

* continue fixed IC collection by default ([a09bc9c](https://github.com/isogeny-labs/cryptanalysis/commit/a09bc9cc81a504df53849fbd73ab4450773a88fa))
* continue fixed IC collection by default ([ffc5f66](https://github.com/isogeny-labs/cryptanalysis/commit/ffc5f66929d568376c586b67f0a59a10cd1d9b55))

## [0.1.31](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.30...cryptanalysis-v0.1.31) (2026-12-07)


### Bug Fixes

* allow fixed IC pair construction to complete ([547f29a](https://github.com/isogeny-labs/cryptanalysis/commit/547f29a0b7241d53d0a1bcc901f97da61a9fe12c))
* let fixed IC finish pair construction by default ([f7c37e1](https://github.com/isogeny-labs/cryptanalysis/commit/f7c37e1ab2774dc59e9803be52e4eebf1310fcbd))

## [0.1.30](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.29...cryptanalysis-v0.1.30) (2026-12-07)


### Features

* parallelize fixed IC pair construction ([9f5050a](https://github.com/isogeny-labs/cryptanalysis/commit/9f5050a8fc68d750747b50e38ada7f590891e6ef))
* parallelize fixed IC pair construction ([40f6905](https://github.com/isogeny-labs/cryptanalysis/commit/40f6905f84a0bbca2ba2ced2f2ef735945f89a1d))

## [0.1.29](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.28...cryptanalysis-v0.1.29) (2026-12-07)


### Bug Fixes

* route named index-calculus profiles through run ([4f17157](https://github.com/isogeny-labs/cryptanalysis/commit/4f1715712125e8378058c1af4240e7de508a5077))
* route named index-calculus profiles through run ([c8e2e4a](https://github.com/isogeny-labs/cryptanalysis/commit/c8e2e4acfb33cf80d0574af82c9f4557e763e9e0))

## [0.1.28](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.27...cryptanalysis-v0.1.28) (2026-12-07)


### Features

* stream live progress for fixed index calculus ([a9d072f](https://github.com/isogeny-labs/cryptanalysis/commit/a9d072f953594e4568e2fd25987357bd7ba49530))
* stream live progress for fixed index calculus ([834c2c1](https://github.com/isogeny-labs/cryptanalysis/commit/834c2c15f0b38d49bc0ab8a2f847de954e29a327))

## [0.1.27](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.26...cryptanalysis-v0.1.27) (2026-12-07)


### Bug Fixes

* default fixed IC to the ECC2K-130 profile ([7fc85fa](https://github.com/isogeny-labs/cryptanalysis/commit/7fc85fa53a5b7733a42c3bc8ce5b66ca2d1db37f))

## [0.1.26](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.25...cryptanalysis-v0.1.26) (2026-12-07)


### Bug Fixes

* build and install the complete CLI with make ([4c92cd8](https://github.com/isogeny-labs/cryptanalysis/commit/4c92cd8a75d15e283b9909dc174acbba66ef4ecb))
* build and install the complete CLI with make ([6b9d743](https://github.com/isogeny-labs/cryptanalysis/commit/6b9d74371e49a7583b91264f426558dd2b5c8d09))


### Performance

* limit wide division to possible quotient bits ([37b579c](https://github.com/isogeny-labs/cryptanalysis/commit/37b579c0c7345de6c3279b13ab1a1deb72314324))
* limit wide division to possible quotient bits ([842a7a2](https://github.com/isogeny-labs/cryptanalysis/commit/842a7a2e5a3ec3caf5e3daeff287137076899490))
* reduce work in finite-field elimination ([acca758](https://github.com/isogeny-labs/cryptanalysis/commit/acca758efeb905e0e993b503f8d1b5185bb7a7b9))
* reduce work in finite-field elimination ([41925ed](https://github.com/isogeny-labs/cryptanalysis/commit/41925ed0b6a754abfb0029a087f2ca4a06594e1a))

## [0.1.25](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.24...cryptanalysis-v0.1.25) (2026-11-29)


### Features

* extract exact bitangent recovery ([4b2acf8](https://github.com/isogeny-labs/cryptanalysis/commit/4b2acf8b8bf365b4503551ae687e96bc2bda5445))


### Bug Fixes

* report checkpoint refusal cleanly ([115283f](https://github.com/isogeny-labs/cryptanalysis/commit/115283f09919267db90b47b1b5977cfbd15f5b9d))

## [0.1.24](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.23...cryptanalysis-v0.1.24) (2026-11-29)


### Features

* audit Aronhold completion ambiguity ([617db93](https://github.com/isogeny-labs/cryptanalysis/commit/617db93ed987fd8d84e138a6152881d7bd45844e))

## [0.1.23](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.22...cryptanalysis-v0.1.23) (2026-11-29)


### Features

* verify P-224 marking descent receipts ([1aa2180](https://github.com/isogeny-labs/cryptanalysis/commit/1aa21804db9f95ada11bf7bb99f9234be9edfc67))

## [0.1.22](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.21...cryptanalysis-v0.1.22) (2026-11-29)


### Features

* add NIST transfer verification handoffs ([a7cff26](https://github.com/isogeny-labs/cryptanalysis/commit/a7cff26d5bdf5e8b4fcbd3cccb0c29c0e88c95ad))

## [0.1.21](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.20...cryptanalysis-v0.1.21) (2026-11-29)


### Features

* export PKM systems without solving ([c782856](https://github.com/isogeny-labs/cryptanalysis/commit/c7828569cef235c693df750c55f5e7632d8b66ab))

## [0.1.20](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.19...cryptanalysis-v0.1.20) (2026-11-29)


### Features

* refuse unsupported PKM heights before construction ([98dd158](https://github.com/isogeny-labs/cryptanalysis/commit/98dd1580501913131eb8f604baaf6fc8d9b7fcb6))

## [0.1.19](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.18...cryptanalysis-v0.1.19) (2026-11-28)


### Features

* add mixed-edge S3 descent presentation ([306d7b2](https://github.com/isogeny-labs/cryptanalysis/commit/306d7b23503a801ba16d9a8b10d0cab639dc9943))
* compress leaf-product S3 lift ([3a5f084](https://github.com/isogeny-labs/cryptanalysis/commit/3a5f084622b4cd2a973ffcb6b912d1b90a78a53a))


### Bug Fixes

* restore shared PCC parity ([c7ea77b](https://github.com/isogeny-labs/cryptanalysis/commit/c7ea77b4017cc39701001174bf6503797beb79d1))

## [0.1.18](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.17...cryptanalysis-v0.1.18) (2026-11-23)


### Bug Fixes

* **build:** repair main C/Rust merge artifacts so cryptanalysis-sys and ca-ic build ([24de683](https://github.com/isogeny-labs/cryptanalysis/commit/24de6836afbae8fb1adc8cc42a096a7f45694fbb))
* **build:** repair the C and Rust merge artifacts on main ([4b9ebd1](https://github.com/isogeny-labs/cryptanalysis/commit/4b9ebd163648dbf1b3112e196e7cbdcd7edfc96f))

## [0.1.17](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.16...cryptanalysis-v0.1.17) (2026-11-23)


### Features

* **research:** compose CT315 cost and CT317 group replay on same raw panel ([a740f85](https://github.com/isogeny-labs/cryptanalysis/commit/a740f8560cd6c34fcb759bc1c02fc8390e8c89a2))


### Bug Fixes

* **ct319:** bind every cold wall/RSS and invocation to CT304 capture bytes ([284c8c5](https://github.com/isogeny-labs/cryptanalysis/commit/284c8c5addbd86a5f134a761b0a447bb4d57064e))
* **ct321:** match existing CT318 synthetic source curve identity ([c088ec9](https://github.com/isogeny-labs/cryptanalysis/commit/c088ec986b7c3240b7ae6ef3fcc70a9fa465cf4a))
* **ct321:** preserve random-range callback signature in publish fixture ([049e84c](https://github.com/isogeny-labs/cryptanalysis/commit/049e84ce60bd7aea6263e4d4030cc9856afffa87))
* **ct324:** derive Hash for canonical distinguished-point table keys ([57d04c0](https://github.com/isogeny-labs/cryptanalysis/commit/57d04c03017a070092cba48874cea27f47f3fad2))
* **ct324:** omit private post-reveal scalars from public cold-panel evidence ([adec294](https://github.com/isogeny-labs/cryptanalysis/commit/adec2949a8c8de82118ac0a77327ef54a41cd7b4))

## [0.1.16](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.15...cryptanalysis-v0.1.16) (2026-11-22)


### Features

* **prime-orbit-ic:** Aut-equivariant signed multi-orbit box (wsum) collector on Generic/J1728/J0 ([851f544](https://github.com/isogeny-labs/cryptanalysis/commit/851f54459eb2268f697881c5f24a2763652ac14f))

## [0.1.15](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.14...cryptanalysis-v0.1.15) (2026-11-22)


### Performance

* document R7 measured regression and unresolved native gate ([0860c0f](https://github.com/isogeny-labs/cryptanalysis/commit/0860c0f10aa3c3a3ccc95ee3e2fe8857e3c98c0d))
* document rejected short-row SpMV specialization (no kernel change) ([3eedc70](https://github.com/isogeny-labs/cryptanalysis/commit/3eedc70b433a1f86501a3cd7fb58e9c1018a6fe7))
* document rejected Shoup branchless reduction R5 with frozen profile and paired null results ([fe23256](https://github.com/isogeny-labs/cryptanalysis/commit/fe23256a3fc2f5d78df1eb5d5ded7d4e78a10876))
* preregister R7 aligned coefficient-cursor diagnostic ([a057a38](https://github.com/isogeny-labs/cryptanalysis/commit/a057a38425e59443d5838dd44d8e0069d612c738))
* preserve all 60 paired timing records for Shoup R5 null result ([848b83c](https://github.com/isogeny-labs/cryptanalysis/commit/848b83cbac90b2002141df107719e17c3831f97c))
* preserve all 60 R7 paired CPU and wall ratios ([3466cd8](https://github.com/isogeny-labs/cryptanalysis/commit/3466cd88b621c8b7ce2b847b26764c326f1069c0))
* record R6 rejected two-chain light-row nonunit diagnostic ([d97ae7a](https://github.com/isogeny-labs/cryptanalysis/commit/d97ae7a0908aecc715869c59da147b01034d67c7))
* record rejected four-chain sparse Lanczos gather (no source change) ([731fe58](https://github.com/isogeny-labs/cryptanalysis/commit/731fe58dc08e85d975f7e059ebdbf4dc83a0e8b7))
* reject aligned light-row coefficient cursor (R7 paired diagnostic) ([ec83940](https://github.com/isogeny-labs/cryptanalysis/commit/ec83940a0163eb7f8bfa329e721a5cd960409b12))
* reject hoisted-bound sparse Lanczos gather (120-run diagnostic) ([efb1fc7](https://github.com/isogeny-labs/cryptanalysis/commit/efb1fc795252b88536d75650a8fa3220f4c4539e))
* reject Shoup branchless correction (R5 120-run null) ([82e6d03](https://github.com/isogeny-labs/cryptanalysis/commit/82e6d030ce946deeaec56592d14eec0fae3d138e))
* reject two-chain light-row nonunit accumulator (R6 paired profiling) ([3e79364](https://github.com/isogeny-labs/cryptanalysis/commit/3e7936483e2956dd9902462420be182f1383676b))
* reject two-term light-row nonunit unroll (R8 paired diagnostic) ([3779998](https://github.com/isogeny-labs/cryptanalysis/commit/37799986fe7476ec11bae5ed38d6bbbf5fdc5685))
* retain all R6 paired CPU and whole-process timing samples ([3c997e9](https://github.com/isogeny-labs/cryptanalysis/commit/3c997e9f4d3986b31b41372a2c399455c1858791))
* Round 1–3 ECDLP/IC/isogeny/field arithmetic speedups ([e5b41e3](https://github.com/isogeny-labs/cryptanalysis/commit/e5b41e32788097a36fca4ddaf437bdfa9e758323))
* Round 10 FastCurve BigUint bridges for CM/graph ([1b81e3f](https://github.com/isogeny-labs/cryptanalysis/commit/1b81e3f707906a8d51075409dfb2ed1d994dddaf))
* Round 11 FastCurve Pollard rho for isogeny attack ([992d1b4](https://github.com/isogeny-labs/cryptanalysis/commit/992d1b47349a819feca3edef67f0652358a2459b))
* Round 12 FastCurve multi-target GLS rho ([d2c25e9](https://github.com/isogeny-labs/cryptanalysis/commit/d2c25e9d996ee3dd9f31053869fc0c2f60caed80))
* Round 14 Jacobi Legendre, Tonelli mont, Zp op fast path ([1b8b086](https://github.com/isogeny-labs/cryptanalysis/commit/1b8b086a04b6090e028fecbcdff044faff95f4c4))
* Round 15 lazy Montgomery REDC for Zp chains ([19d3687](https://github.com/isogeny-labs/cryptanalysis/commit/19d3687b676adde9d57e07ce47e7f9d3d3a5e69c))
* Round 16 dual interleaved Pollard-Brent factorize ([e0440b4](https://github.com/isogeny-labs/cryptanalysis/commit/e0440b4bd2ef443322d47100677195f3d4e98541))
* Round 17 sliding-window w=4 EC scalar mul ([ea4f4c2](https://github.com/isogeny-labs/cryptanalysis/commit/ea4f4c2efd88de1e813667094ac1fe5fcb65319f))
* Round 18 lazy REDC Montgomery pow ladder ([0a84bfa](https://github.com/isogeny-labs/cryptanalysis/commit/0a84bfa29c5ee78078f0d9cbd1f98f68a6b603a9))
* Round 19 lazy REDC Jacobian EC arithmetic ([a8744ac](https://github.com/isogeny-labs/cryptanalysis/commit/a8744ac75b2830a4ee2015825ac1d1d6d052f253))
* Round 20 fused Kaliski Montgomery inverse ([8db9bc6](https://github.com/isogeny-labs/cryptanalysis/commit/8db9bc6fc13873c6321ada9adae1d6629d5d4d13))
* Round 21 fused native-EC kangaroo hops ([1a3bc25](https://github.com/isogeny-labs/cryptanalysis/commit/1a3bc25829a46e8375c7fcaae3490bf43725e737))
* Round 22 shared-addend Mestre BSGS ([66258de](https://github.com/isogeny-labs/cryptanalysis/commit/66258def039120cf36598b73901fc4fa67c9adcd))
* Round 25 hashed 7-base Miller–Rabin ([6ae6a83](https://github.com/isogeny-labs/cryptanalysis/commit/6ae6a834c7243f2f8c1d70440f414f537fb6a09d))
* Round 29 SoA affine addend tables for EC rho/kangaroo ([6d82ee5](https://github.com/isogeny-labs/cryptanalysis/commit/6d82ee5d145558d971c1ce486ffa5cdf80b9f8a2))
* Round 36 Cheon orbit lanes 8 ([a9cd4e9](https://github.com/isogeny-labs/cryptanalysis/commit/a9cd4e91a292e0476d995389036d90849342d7de))
* Round 4 Barrett ca_mulmod, kangaroo mod, and test gates ([14d8c2b](https://github.com/isogeny-labs/cryptanalysis/commit/14d8c2b456a2e8939e94f78e5956722fba021d81))
* Round 5 route remaining u128 mods through Barrett ([07852ae](https://github.com/isogeny-labs/cryptanalysis/commit/07852ae4a7d9d2084f6b3e62b976afcb872d087c))
* Round 6 Lemire residues in the linear IC sieve ([150a255](https://github.com/isogeny-labs/cryptanalysis/commit/150a255371d5416591fe3cb168e5a9a4146e1f35))
* Round 7 AArch64 ecc2k 4-lane NEON+PMULL ([099a221](https://github.com/isogeny-labs/cryptanalysis/commit/099a22145513ef0b1da3d1df7c33f2a6cc3b84fd))
* Round 8 IC sieve 32-bit inv and wider trial scans ([0b90fee](https://github.com/isogeny-labs/cryptanalysis/commit/0b90fee3b90358348499861ed7dbc7c2360c4f25))
* Round 9 dual-chain Lanczos vdot and sieve lim filter ([41108c3](https://github.com/isogeny-labs/cryptanalysis/commit/41108c389c46dc9d52e2b97b39d52b3ad72e29b7))
* Rounds 1–12 ECDLP/IC/isogeny/field arithmetic speedups ([80c9f4d](https://github.com/isogeny-labs/cryptanalysis/commit/80c9f4dd9db89fca90bead8083389660448a3a40))

## [0.1.14](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.13...cryptanalysis-v0.1.14) (2026-11-18)


### Features

* add native ECC2K-130 index-calculus preflight ([b7abc1e](https://github.com/isogeny-labs/cryptanalysis/commit/b7abc1edf35daa60d676e24f74c12e5124d01733))


### Bug Fixes

* **ct200:** accept only audited duplicate PCC keep entry in policy drift ([d830a5e](https://github.com/isogeny-labs/cryptanalysis/commit/d830a5ee937143daeee71a6619d416e7b296274d))

## [0.1.13](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.12...cryptanalysis-v0.1.13) (2026-11-18)


### Features

* certify nine-point xedni plane relations ([31c6e60](https://github.com/isogeny-labs/cryptanalysis/commit/31c6e6016c295407c9940b37c7282291ae21e45a))
* **ct192:** bind explicit direction and source group metadata to raw 96-packet records ([87b400a](https://github.com/isogeny-labs/cryptanalysis/commit/87b400adc2b5541e4004c5d825516c13966fd60d))
* **ct192:** exact CT125 source derivative and public-48 guarded admission ([29d4301](https://github.com/isogeny-labs/cryptanalysis/commit/29d430116ad84cce4f43c4f8c7419c96df7ebf6f))
* **ct192:** native-eligible scalar-blind 48-operand N2_actual and D_padd paired panel ([2b4f8c4](https://github.com/isogeny-labs/cryptanalysis/commit/2b4f8c4be64042b2b80d3ecf06c6ace002f9038c))


### Bug Fixes

* **ct190:** pin real CT175 cold-request expression ([28b78f3](https://github.com/isogeny-labs/cryptanalysis/commit/28b78f3b62bb5866d7182c7833cd1e48c5eaebc3))
* **ct192:** audit package identity separately from dependency declarations ([7945795](https://github.com/isogeny-labs/cryptanalysis/commit/7945795be4541121350241e55bf7173e2714ec11))
* **ct192:** correct literal Git blob NUL and source newline escapes ([9a51079](https://github.com/isogeny-labs/cryptanalysis/commit/9a51079551902fbb7f7d6c0336a2f27e8eb3d354))
* **ct192:** emit real module path newlines in materialized Rust ([cfac2b2](https://github.com/isogeny-labs/cryptanalysis/commit/cfac2b213a43cfd1d93c275e186659feba13ba9a))
* **ct192:** use unambiguous Rust CLI admission predicates ([e8bd7de](https://github.com/isogeny-labs/cryptanalysis/commit/e8bd7de6d52eb0edd30ea5b2eab978288a9ae343))
* **ct193:** check target Jacobian class as well as doubled norm in pre-norm probe ([e8ffd96](https://github.com/isogeny-labs/cryptanalysis/commit/e8ffd96063a708e7542f1aa0276a8f6106c45b7d))
* **ct193:** remove mistaken positive mutation duplicating final check ([e7bfdd4](https://github.com/isogeny-labs/cryptanalysis/commit/e7bfdd4a9b08af450046b182e4fb0daac18302df))
* **CT194:** input-opaque operand per timed primitive repetition ([b46fa91](https://github.com/isogeny-labs/cryptanalysis/commit/b46fa915025fb39f2ee2ede63d9b1b8b7ad51860))
* restore suite build after binary subtract merge ([9b75b92](https://github.com/isogeny-labs/cryptanalysis/commit/9b75b92519d575a1e72d6085055baea6053add75))

## [0.1.12](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.11...cryptanalysis-v0.1.12) (2026-11-17)


### Bug Fixes

* **ct187:** prevent plan mode execution flag bypass ([84b51b2](https://github.com/isogeny-labs/cryptanalysis/commit/84b51b22e801ccc5acc0c43fc15abc77330b2b0e))

## [0.1.11](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.10...cryptanalysis-v0.1.11) (2026-11-17)


### Features

* **ct182:** add independent versioned counterbalanced v2 panel adjudication with strict legacy child checks ([8745412](https://github.com/isogeny-labs/cryptanalysis/commit/87454126a73744f75d0c0bc384b3035e55815226))


### Bug Fixes

* **ct178:** require total wall budget and truncate each native child allowance ([d873cfc](https://github.com/isogeny-labs/cryptanalysis/commit/d873cfcf115317427caf870e6b8c0dc7ceca1a64))
* **ct179:** bind recorded child command and match lossless pipe rendering ([317b2a6](https://github.com/isogeny-labs/cryptanalysis/commit/317b2a6961a3c1fca7b8b626346f8ba96046821e))
* **ct180:** encode actual JSONL newline in mutation tests ([2374402](https://github.com/isogeny-labs/cryptanalysis/commit/237440225c06ef1e82dab7a47906b15746da847d))
* **ct180:** reject impossible nested cold-process timing transcripts ([bbf6e83](https://github.com/isogeny-labs/cryptanalysis/commit/bbf6e83e43aaca66e1f6a37f55c614cafb7128cc))
* **ct185:** use defined pinned-reader environment variable ([0d4ce55](https://github.com/isogeny-labs/cryptanalysis/commit/0d4ce551d166358aad6c33a6452ea784dfc4d2dd))

## [0.1.10](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.9...cryptanalysis-v0.1.10) (2026-11-17)


### Features

* **ct175:** measure one native public packet in a fresh process without preflight warmup ([dba326f](https://github.com/isogeny-labs/cryptanalysis/commit/dba326fdd3d0f06d38f55f755cae578a0c3a5dce))


### Bug Fixes

* **ct175:** exclude rustc child-process probe from cold sample wall time ([2b89f4a](https://github.com/isogeny-labs/cryptanalysis/commit/2b89f4a7c2d1613e6896656eb0d727f9bd0e4696))
* **ct176:** pin actual Git blob bytes and preserve raw process failures ([61679d1](https://github.com/isogeny-labs/cryptanalysis/commit/61679d1e1a3f2cafe1bbe32727e0d1086170700b))
* **ct176:** terminal refusal matches incomplete-panel exit status ([4564b89](https://github.com/isogeny-labs/cryptanalysis/commit/4564b8944b0a47a1aa086dcfb812864bac720c5f))

## [0.1.9](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.8...cryptanalysis-v0.1.9) (2026-11-17)


### Features

* **ct172:** add scalar-blind exact native replay for 48 frozen public packets ([c1ca4df](https://github.com/isogeny-labs/cryptanalysis/commit/c1ca4df47acf4695b0e06c67e5871b64bf7f8f72))


### Bug Fixes

* **ct172:** bind CT125 and frozen fixture at correct sibling source root ([d213e40](https://github.com/isogeny-labs/cryptanalysis/commit/d213e409f156c7e729e299c259f1f5bbc592a284))
* **ct172:** correct exact-head Actions ref expression ([eff1dd5](https://github.com/isogeny-labs/cryptanalysis/commit/eff1dd5b6aae9982daffdbbac9fb5d72a13c3e08))
* **ct172:** make CLI gate explicit and type-safe ([b984778](https://github.com/isogeny-labs/cryptanalysis/commit/b9847782f39ff54005c62c51ac2a0fabe84b448b))

## [0.1.8](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.7...cryptanalysis-v0.1.8) (2026-11-17)


### Bug Fixes

* **ct170:** bind all three frozen census partitions, not just point totals ([215ef6e](https://github.com/isogeny-labs/cryptanalysis/commit/215ef6eb5715c8ce42524d31d6c9e3c186a812d4))
* **ct171:** bind source guard to actual frozen fixture Git blob ([8b221fe](https://github.com/isogeny-labs/cryptanalysis/commit/8b221feab72e9210f1ce01a4b556164bfca92887))
* **ct171:** bind source guard to actual frozen fixture Git blob ([13f33d1](https://github.com/isogeny-labs/cryptanalysis/commit/13f33d1856cd99a15a527775faf20a130d171ba2))

## [0.1.7](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.6...cryptanalysis-v0.1.7) (2026-11-16)


### Bug Fixes

* **ct168:** exclude harness-only public Q construction from cold timing ([40568e4](https://github.com/isogeny-labs/cryptanalysis/commit/40568e4d6ef43a26f87ca5431fe357b7bde7ded1))
* **ct168:** fail closed on truncated census, typed values and schema spoofing ([76a8077](https://github.com/isogeny-labs/cryptanalysis/commit/76a80779735476d0a48bc632b6b0fe85b9ceb2e9))
* **ct168:** isolate public-Q timed solvers from known verifier scalar ([c06d255](https://github.com/isogeny-labs/cryptanalysis/commit/c06d2552139400ecb3fb78124aff8c12f390ffe0))
* **ct168:** preserve exact 22-digit integer Frobenius traces in frozen JSON ([69daaa9](https://github.com/isogeny-labs/cryptanalysis/commit/69daaa9c4f8ecfc5f7e559f9b53557e0356630d9))

## [0.1.6](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.5...cryptanalysis-v0.1.6) (2026-11-16)


### Features

* **ic:** native batched binary subtraction and frontier controls ([b96d797](https://github.com/isogeny-labs/cryptanalysis/commit/b96d797fd56019a7fa42e81b4bc9e035b1cd18dd))

## [0.1.5](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.4...cryptanalysis-v0.1.5) (2026-11-16)


### Bug Fixes

* **artifacts:** retain PCC ledger as the Git trust witness ([148d8b6](https://github.com/isogeny-labs/cryptanalysis/commit/148d8b66c6c6b36e15db469c5745085643c5dd0d))
* **artifacts:** sync canonical source and enforce native parity ([f7dfc2a](https://github.com/isogeny-labs/cryptanalysis/commit/f7dfc2a55917a22780052384c33d91829c41196f))
* **ci:** correct log proof classification and projection controls ([d9ee51f](https://github.com/isogeny-labs/cryptanalysis/commit/d9ee51f20644b412a909dffec37c94907e7eba86))
* **ci:** pin PCC trust and ledger checks to the tested merge base ([5dfcf82](https://github.com/isogeny-labs/cryptanalysis/commit/5dfcf82e698db8d895452c7089f566d3e68d1337))
* **ci:** retain claim history and harden projection controls ([a6ee96c](https://github.com/isogeny-labs/cryptanalysis/commit/a6ee96c4b0410097a72fc4405dd21ab7e5aca1db))
* **ct157:** reject boolean/float aliases in 695-record parity [pcc:unverified] ([7a77cf0](https://github.com/isogeny-labs/cryptanalysis/commit/7a77cf046af8a80cbe8f3516260be66575d86233))
* **ct159:** type-preserving native C169/C13/D pricing evidence audit ([8f26796](https://github.com/isogeny-labs/cryptanalysis/commit/8f267962f8d6992c5dda622fd4735a96fcd80b9b))
* **ct159:** typed finite JSON and ABBA public identity price guards ([658dca5](https://github.com/isogeny-labs/cryptanalysis/commit/658dca512276c426d5e04c291193a49717824170))
* **grumpy:** bound automatic floating step conversion ([c539cd1](https://github.com/isogeny-labs/cryptanalysis/commit/c539cd11aed992bf80b501b76296b9751c55485b))
* **grumpy:** validate checkpoint counters before resume and iteration ([443641b](https://github.com/isogeny-labs/cryptanalysis/commit/443641b50c4a33fb128ea2b4319095cf7b46ab4a))

## [0.1.4](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.3...cryptanalysis-v0.1.4) (2026-11-16)


### Bug Fixes

* sync canonical finite benchmark arithmetic and chart bounds ([854d70d](https://github.com/isogeny-labs/cryptanalysis/commit/854d70df60629a011ee587d608c6d02278521ecb))
* validate GPU checkpoint metadata and cumulative counter capacity ([91b7bc0](https://github.com/isogeny-labs/cryptanalysis/commit/91b7bc037911edb27f288498058c2d5cde057b7d))

## [0.1.3](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.2...cryptanalysis-v0.1.3) (2026-11-14)


### Features

* **cli:** ca m4gb runs the external M4GB Gröbner solver ([e082a0e](https://github.com/isogeny-labs/cryptanalysis/commit/e082a0e0008ac1becd1228ceb349d6fb8dde4e8a))
* **cli:** ca m4gb runs the external M4GB Groebner solver ([955f31d](https://github.com/isogeny-labs/cryptanalysis/commit/955f31d60a75de1c24c3ff663b67fd3e3201528e))


### Performance

* WALL-only pass over precomp/BSGS/grumpy, linalg, kangaroo/Cheon/Pohlig/modarith, ec_tau and the Rust suite ([0d69fc5](https://github.com/isogeny-labs/cryptanalysis/commit/0d69fc5526c02c4071db896d8800be74929f4ff7))

## [0.1.2](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.1...cryptanalysis-v0.1.2) (2026-11-07)


### Bug Fixes

* **release:** trust the dimpase tap before installing Sage prerequisites ([e19dc2b](https://github.com/isogeny-labs/cryptanalysis/commit/e19dc2b5081ced0f7cdea916e87bca25c8c9ab64))
* **release:** trust the dimpase tap before installing Sage prerequisites ([4d96b51](https://github.com/isogeny-labs/cryptanalysis/commit/4d96b51e7e1d785dac872dd3592f1a5c81028e36))

## [0.1.1](https://github.com/isogeny-labs/cryptanalysis/compare/cryptanalysis-v0.1.0...cryptanalysis-v0.1.1) (2026-11-07)


### Features

* add exact factoring and weighted profiles to both tensor entry points ([238d5bb](https://github.com/isogeny-labs/cryptanalysis/commit/238d5bb6061429ce464b60b6fcf7637064667fb4))
* **icx:** audit xedni across curve families ([9150563](https://github.com/isogeny-labs/cryptanalysis/commit/91505638351f8b61d9cefdafb51881b28fce3f50))
* integrate native hashed ECDL tensor pipeline ([d6b0adc](https://github.com/isogeny-labs/cryptanalysis/commit/d6b0adc4937158e8077ac6ccf9352f4f4d735769))
* mirror bounded finite-size ECDLP backends and validation ([57e8809](https://github.com/isogeny-labs/cryptanalysis/commit/57e88095b9dc70cf0ecfdb1103bf3e28b6bb0642))


### Bug Fixes

* **ci:** expose native proof compiler failures without discarding raw diagnostics ([58c893d](https://github.com/isogeny-labs/cryptanalysis/commit/58c893d84030ceeb2a85a23aec226eec79e78bf4))
* fit tensor report to store policy and extend recursion controls ([76e7138](https://github.com/isogeny-labs/cryptanalysis/commit/76e7138f455732888bfc2ee86d243052279e6d2a))
* **hecke:** retain interrupted cost measurements and cancel alarms ([2ed698e](https://github.com/isogeny-labs/cryptanalysis/commit/2ed698efcae1e0a84ca1283f6a16c6da8a25fa07))
* **lean:** elaborate zero-tuple witness controls without free-variable or cast simplification errors ([73b455c](https://github.com/isogeny-labs/cryptanalysis/commit/73b455cdbed119c3189fd92fab5ac7f6a897e565))
* pick up the deduplicated usage audit ([a9cdf34](https://github.com/isogeny-labs/cryptanalysis/commit/a9cdf34dd062984e7002606c1b3b03a3d79df331))
* pick up the deduplicated usage audit ([1a102a8](https://github.com/isogeny-labs/cryptanalysis/commit/1a102a81104959f543c2e2fe62850a38b5358ccd))
* preserve caller randomness during tensor certificate replay ([b2908f1](https://github.com/isogeny-labs/cryptanalysis/commit/b2908f13f8cba94b0257551d443fc98d71668efa))
* **proof:** replace circular xedni bound with a witness successor ([adbee08](https://github.com/isogeny-labs/cryptanalysis/commit/adbee087156a61bd2026e3947b9cf95d86ccf9d6))
* reject ambiguous tensor receipts and bound input reads ([9c43bb1](https://github.com/isogeny-labs/cryptanalysis/commit/9c43bb1d8d31d7564e4d640c6bfb6683e72fd2af))


### Performance

* reuse square-root setup for hashed-ECDL enumeration ([b02b919](https://github.com/isogeny-labs/cryptanalysis/commit/b02b919d4eec0691dd00438d0e0d9ca7f26fedce))
