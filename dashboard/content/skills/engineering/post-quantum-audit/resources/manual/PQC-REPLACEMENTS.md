+++
title = "PQC-REPLACEMENTS"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "post-quantum-audit"
+++

# Post-Quantum Replacements and Priority Rubric

Use this reference to map each verified cryptographic finding to its priority tier and concrete post-quantum replacement.

## 1. Priority ranking rubric

Rank findings by **real-world risk and urgency**, not merely algorithm name. A classical key exchange protecting sensitive long-term data outranks a legacy hash used for an HTTP ETag.

| Tier | Criteria | Typical Examples |
| :--- | :--- | :--- |
| **P0 Critical** | Harvest-Now-Decrypt-Later (HNDL) confidentiality exposure, classically broken primitives in security paths, or long-lived root/firmware trust anchors | External TLS/VPN/API key exchange (`ECDH`, `X25519`, `DH`, RSA KEX); RSA/ECIES data-at-rest key wrapping; `MD5`/`SHA-1` for passwords, signatures, auth tokens, or collision-sensitive integrity; 10+ year root CA or firmware signing keys (`RSA`/`ECDSA`) |
| **P1 High** | Quantum-vulnerable authentication and signatures without immediate HNDL ciphertext capture | `RSA`, `ECDSA`, `Ed25519`, `Ed448`, or `DSA` for JWTs (`RS256`/`ES256`/`PS256`/`EdDSA`), TLS leaf certs, SSH user/host auth, mTLS, webhook/API request signing, SAML assertions |
| **P2 Medium** | Grover-weakened 128-bit symmetric encryption, legacy MAC/KDF hashes not broken by collisions, or dependency/config locks blocking crypto agility | `AES-128-GCM`, `AES-128-CBC`, `AES-128-CTR`, JWE `A128GCM`, TLS `TLS_AES_128_GCM_SHA256`; `HMAC-SHA1`, `PBKDF2-HMAC-SHA1`; pinned crypto libraries or TLS configs disallowing hybrid PQ negotiation |
| **P3 Low** | Non-cryptographic hash uses, protocol-mandated legacy compatibility with no direct exploit path, or isolated test fixtures | `MD5`/`SHA-1` for cache keys, ETags, non-adversarial dedup, UUIDv3/v5; test-only RSA/ECC certificates or mock keys (unless shared with production defaults) |

### Tie-breakers within a tier

1. External/untrusted network boundary before internal service-to-service traffic.
2. Long data retention or long key lifetime before ephemeral sessions.
3. Unauthenticated symmetric modes (for example `AES-128-CBC` or `AES-128-ECB`) before authenticated modes (`AES-128-GCM`).
4. Production runtime code before build scripts, configs, and test fixtures.

## 2. Algorithm-to-replacement mapping

Always match the replacement to **both the vulnerable primitive and its purpose**.

| Vulnerable Primitive | Purpose / Role | Quantum & Classical Threat | Recommended Replacement | Standards & Parameter Notes |
| :--- | :--- | :--- | :--- | :--- |
| **RSA** (OAEP, PKCS#1 v1.5, KEX) | Key transport, key wrapping, public-key encryption | Shor's algorithm (breaks factorization); HNDL risk on recorded ciphertexts | **ML-KEM-768** (standard) or **ML-KEM-1024** (CNSA 2.0 / high security); use **hybrid** (`X25519MLKEM768`) during transition | NIST FIPS 203; pair KEM shared secret with HKDF-SHA-256/384 and AES-256-GCM for payload encryption |
| **ECC** (`ECDH`, `X25519`, `X448`, `P-256`/`384`/`521`) | Key agreement, TLS KEX, ECIES, encrypted messaging | Shor's algorithm (breaks ECDLP); HNDL risk on recorded traffic | **ML-KEM-768** (hybrid `X25519MLKEM768` or `SecP256r1MLKEM768` for TLS 1.3 / SSH) or **ML-KEM-1024** | NIST FIPS 203; SSH `mlkem768x25519-sha256` (OpenSSH 9.9+), age hybrid ML-KEM-768+X25519 |
| **DH / DHE / FFDHE** | Key agreement, TLS/IKEv2/SSH key exchange | Shor's algorithm (breaks finite-field DLP); HNDL risk | **ML-KEM-768** (hybrid `X25519MLKEM768`) or **ML-KEM-1024** | NIST FIPS 203; remove static `dhparam` files and classical-only FFDHE groups |
| **RSA** (PSS, PKCS#1 v1.5, `RS256`, `PS256`) | Digital signatures (JWT, TLS certs, code signing, SSH, SAML) | Shor's algorithm (forges signatures once CRQC exists) | **ML-DSA-65** (general) or **ML-DSA-87** (CNSA 2.0 / 256-bit); **SLH-DSA** or **LMS/XMSS** for conservative long-lived root/firmware signing | NIST FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA), SP 800-208 (LMS/XMSS); check signature/key size budgets in headers and JWTs |
| **ECC** (`ECDSA`, `Ed25519`, `Ed448`, `ES256`/`384`/`512`) | Digital signatures and authentication | Shor's algorithm (breaks ECDLP, recovers signing key from public key) | **ML-DSA-65** (general) or **ML-DSA-87** (high assurance); **SLH-DSA** for conservative roots | NIST FIPS 204 / FIPS 205; use composite/dual signatures when backward-compatible verification is needed |
| **DSA** | Legacy digital signatures | Classically weak/deprecated and broken by Shor's algorithm | **ML-DSA-65** or **ML-DSA-87** | NIST FIPS 204; remove DSA immediately regardless of quantum timeline |
| **AES-128** (`GCM`, `CBC`, `CTR`, `ECB`, `A128GCM`) | Symmetric encryption, TLS bulk cipher, JWE, at-rest storage | Grover's algorithm reduces effective key-search margin; non-AEAD modes (`CBC`/`ECB`) also carry classical padding/malleability risks | **AES-256-GCM** (or **AES-256-GCM-SIV** for nonce-misuse resistance, or **ChaCha20-Poly1305**) | NIST SP 800-38D + CNSA 2.0 (256-bit symmetric keys); upgrade KDFs/DEKs to 32 bytes |
| **3DES / DES / RC4 / Blowfish** (if found) | Legacy symmetric encryption | Classically broken today (small block/key sizes or biases) | **AES-256-GCM** | Treat as **P0 Critical** when protecting real secrets |
| **SHA-1 / MD5** | Digital signature digest, certificate fingerprint, tamper-evident integrity | Classically broken (practical collisions exist today) | **SHA-256** or **SHA-384** (CNSA 2.0) or **SHA-3-256** / **BLAKE3** | Pair with `ML-DSA` for signing; CNSA 2.0 specifies `SHA-384` or `SHA-512` |
| **SHA-1 / MD5** | Password hashing | Classically broken (fast unsalted/weak hashing enables offline cracking) | **Argon2id** (or **scrypt** where Argon2id is unavailable) | OWASP password storage guidance; never replace password MD5/SHA-1 with plain SHA-256 |
| **SHA-1 / MD5** | `HMAC-SHA1`, `PBKDF2-HMAC-SHA1`, TOTP/HOTP | HMAC resists raw collisions, but SHA-1 is deprecated and short for PQ targets | **HMAC-SHA-256** / **HMAC-SHA-384**, **HKDF-SHA-256** / **HKDF-SHA-384**, or **Argon2id** (for passwords) | Note RFC 6238 TOTP client compatibility constraints if third-party authenticators require SHA-1 |
| **SHA-1 / MD5** | Non-cryptographic checksum, cache key, ETag, UUIDv3/v5 | No cryptographic threat if input is non-adversarial | **SHA-256**, **BLAKE3**, or fast non-crypto hash (`xxHash`) | Classify as **P3 Low** unless an attacker can exploit collisions to poison caches or bypass dedup |

## 3. Practical migration considerations to include in notes

Call out concrete engineering constraints observed in the codebase rather than generic advice:

- **Hybrid transition:** For TLS 1.3, SSH, VPNs, and encrypted storage, recommend hybrid KEMs (`X25519MLKEM768`) while PQC standards and libraries mature, preserving classical security if a lattice flaw emerges.
- **Size budgets:** `ML-KEM-768` public keys are 1,184 bytes (ciphertexts 1,088 bytes); `ML-DSA-65` public keys are 1,952 bytes and signatures are 3,309 bytes. Flag places with tight size limits (HTTP headers, cookies, JWTs in `Authorization` headers, DNS TXT records, UDP/MTU-bound packets, fixed-size database columns).
- **Crypto agility:** Note hardcoded algorithm strings, unversioned ciphertext blobs, or fixed key lengths that block rolling key/algorithm upgrades without downtime.
- **Third-party protocol boundaries:** Distinguish algorithms controlled by the codebase from external APIs, identity providers, or hardware modules that constrain the rollout timeline.

