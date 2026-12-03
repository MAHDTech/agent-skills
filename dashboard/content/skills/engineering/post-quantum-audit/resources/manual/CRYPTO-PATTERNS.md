+++
title = "CRYPTO-PATTERNS"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "post-quantum-audit"
+++

# Cryptographic Detection Patterns

Use these search patterns to locate quantum-vulnerable and legacy cryptographic primitives across source code, configs, certificates, and dependency manifests. Always open the surrounding lines at each match to verify actual usage, key size, and security purpose.

## 1. Universal high-signal regex sweeps

Run case-insensitive searches (`rg -i`) across the repository, excluding build and dependency directories unless auditing vendored code:

```bash
# Asymmetric: RSA, ECC, DH, DSA
rg -in '\b(rsa|rs256|rs384|rs512|ps256|ps384|ps512|pkcs1|oaep|ecdsa|ecdh|ed25519|ed448|x25519|x448|es256|es384|es512|secp256r1|secp256k1|secp384r1|secp521r1|prime256v1|p-256|p-384|p-521|curve25519|diffie|ffdhe|dhparam|ecies)\b'

# Legacy hashes: SHA-1 and MD5
rg -in '\b(sha-?1|sha1with|hmac-?sha-?1|md5|md5with|hmac-?md5|ripemd)\b'

# Symmetric 128-bit and legacy ciphers
rg -in '\b(aes[-_ ]?128|a128gcm|a128kw|a128cbc|aes128|3des|tripledes|des-ede|rc4|blowfish)\b'

# Embedded keys, certificates, and PEM headers
rg -in 'BEGIN (RSA |EC |DSA |ENCRYPTED |OPENSSH )?(PRIVATE|PUBLIC) KEY|BEGIN CERTIFICATE|BEGIN DH PARAMETERS'
```

Also search for bare `AES` calls where key size is inferred from key length (16 bytes = AES-128) or omitted in favor of a library default:

```bash
rg -in '\b(aes|cipher|subtle\.encrypt|subtle\.generateKey|createCipheriv|NewCipher|AES\.new|Cipher\.getInstance)\b'
```

## 2. Language and ecosystem cues

### Rust

- **Crates to inspect in `Cargo.toml` / `Cargo.lock`:** `rsa`, `ring`, `aws-lc-rs`, `openssl`, `rustls`, `p256`, `p384`, `k256`, `ecdsa`, `ed25519-dalek`, `x25519-dalek`, `sha1`, `md-5`, `md5`, `aes`, `aes-gcm`, `jsonwebtoken`, `ssh-key`, `pgp`, `age`.
- **Code symbols:** `RsaPrivateKey`, `RsaPublicKey`, `Oaep`, `Pkcs1v15Encrypt`, `Pkcs1v15Sign`, `Aes128`, `Aes128Gcm`, `Aes128Cbc`, `Sha1::`, `Md5::`, `EphemeralSecret`, `SigningKey`, `VerifyingKey`, `TLS13_AES_128_GCM_SHA256`, `X25519`, `SECP256R1`.
- **Check:** Whether `rustls` enables a hybrid PQ provider (for example `aws-lc-rs` with `X25519MLKEM768`) or pins classical-only `kx_groups`.

### Go

- **Packages:** `crypto/rsa`, `crypto/ecdsa`, `crypto/ecdh`, `crypto/ed25519`, `crypto/dsa`, `crypto/elliptic`, `crypto/sha1`, `crypto/md5`, `crypto/aes`, `crypto/tls`, `crypto/x509`, `golang.org/x/crypto/ssh`, `golang.org/x/crypto/nacl`, `golang.org/x/crypto/openpgp`.
- **Code symbols:** `rsa.GenerateKey`, `rsa.EncryptOAEP`, `rsa.SignPSS`, `rsa.SignPKCS1v15`, `ecdsa.GenerateKey`, `ecdh.P256`, `ecdh.X25519`, `ed25519.GenerateKey`, `sha1.New`, `sha1.Sum`, `md5.New`, `md5.Sum`, `aes.NewCipher` (check key byte length: 16 = AES-128, 32 = AES-256), `tls.CurvePreferences`, `tls.TLS_AES_128_GCM_SHA256`.
- **Check:** Go 1.24+ enables `X25519MLKEM768` by default in `crypto/tls` unless `CurvePreferences` overrides it or `GODEBUG=tlsmlkem=0` disables it.

### JavaScript and TypeScript (Node.js, Deno, Bun, WebCrypto)

- **Packages:** `node:crypto`, `jose`, `jsonwebtoken`, `node-forge`, `elliptic`, `tweetnacl`, `@noble/curves`, `@noble/hashes`, `crypto-js`, `bcryptjs`, `ssh2`, `openpgp`.
- **Code symbols:** `crypto.generateKeyPair('rsa'|'ec'|'ed25519'|'x25519'|'dh'|'dsa')`, `crypto.createDiffieHellman`, `crypto.createECDH`, `crypto.createHash('md5'|'sha1')`, `crypto.createHmac('sha1'|'md5')`, `crypto.createCipheriv('aes-128-*')`, `crypto.publicEncrypt`, `crypto.sign`, `subtle.generateKey({ name: 'RSA-OAEP'|'RSASSA-PKCS1-v1_5'|'RSA-PSS'|'ECDSA'|'ECDH'|'AES-GCM', length: 128 })`.
- **JWT/JWE cues:** `alg: 'RS256'`, `'PS256'`, `'ES256'`, `'EdDSA'`, `'RSA-OAEP'`, `'ECDH-ES'`, `enc: 'A128GCM'`, `'A128CBC-HS256'`.

### Python

- **Packages:** `cryptography`, `pycryptodome` / `Crypto`, `hashlib`, `hmac`, `ssl`, `PyJWT`, `authlib`, `python-jose`, `paramiko`, `pynacl`, `pyOpenSSL`, `jwcrypto`.
- **Code symbols:** `rsa.generate_private_key`, `ec.generate_private_key`, `dh.generate_parameters`, `ed25519.Ed25519PrivateKey`, `x25519.X25519PrivateKey`, `hashlib.md5`, `hashlib.sha1`, `hashes.SHA1`, `hashes.MD5`, `algorithms.AES128`, `algorithms.AES(key)` (check 16-byte key), `AES.new(..., key)` (check key length), `PKCS1_OAEP`, `PKCS1_v1_5`.

### Java and Kotlin (JVM)

- **Packages:** `java.security`, `javax.crypto`, `javax.net.ssl`, `org.bouncycastle`, `com.nimbusds.jose`, `io.jsonwebtoken`.
- **Code symbols:** `KeyPairGenerator.getInstance("RSA"|"EC"|"DH"|"DSA"|"Ed25519"|"X25519")`, `KeyAgreement.getInstance("ECDH"|"DH"|"XDH")`, `Signature.getInstance("SHA*withRSA"|"SHA*withECDSA"|"Ed25519")`, `MessageDigest.getInstance("MD5"|"SHA-1")`, `Mac.getInstance("HmacSHA1"|"HmacMD5")`, `KeyGenerator.getInstance("AES")` with `init(128)`, `Cipher.getInstance("AES/...")` with 128-bit key or `"RSA/..."`.

### C, C++, and OpenSSL / BoringSSL / mbedTLS

- **Headers and APIs:** `<openssl/rsa.h>`, `<openssl/ec.h>`, `<openssl/dh.h>`, `<openssl/dsa.h>`, `<openssl/sha.h>`, `<openssl/md5.h>`, `<openssl/evp.h>`, `<sodium.h>`, `<mbedtls/...>`.
- **Code symbols:** `EVP_PKEY_RSA`, `EVP_PKEY_EC`, `EVP_PKEY_DH`, `EVP_PKEY_X25519`, `EVP_PKEY_ED25519`, `EVP_aes_128_*`, `EVP_sha1`, `EVP_md5`, `RSA_generate_key*`, `EC_KEY_new*`, `DH_new`, `SHA1_Init`, `MD5_Init`, `SSL_CTX_set1_groups_list`, `SSL_CTX_set_cipher_list`.

### C# and .NET

- **APIs:** `RSA.Create`, `RSACryptoServiceProvider`, `ECDsa.Create`, `ECDiffieHellman.Create`, `DSA.Create`, `SHA1.Create`, `MD5.Create`, `HMACSHA1`, `Aes.Create` (check `KeySize = 128`), `RijndaelManaged`, `X509Certificate2`.

## 3. Infrastructure, TLS, PKI, and key artifacts

Inspect configuration and operational files alongside application code:

- **Web servers and proxies:** `nginx.conf`, `envoy.yaml`, `haproxy.cfg`, `caddyfile`, Apache SSL configs (`ssl_ciphers`, `ssl_ecdh_curve`, `ssl_dhparam`, `ecdh_curves`).
- **Kubernetes and cloud IaC:** Terraform (`*.tf`), Helm/K8s manifests (`cert-manager` `Certificate` `privateKey.algorithm`, AWS KMS `customer_master_key_spec` / `key_spec`, GCP KMS `algorithm`, Azure Key Vault `key_type`), CloudFront/ALB/API Gateway TLS policies.
- **Certificates, SSH, and keystores:** `*.pem`, `*.crt`, `*.cer`, `*.key`, `*.pub`, `*.jks`, `*.p12`, `*.pfx`, `known_hosts`, `sshd_config` (`KexAlgorithms`, `HostKeyAlgorithms`, `Ciphers`, `MACs`).
- **Certificate inspection (read-only):** When committed `.pem`/`.crt` files exist and `openssl` is installed, inspect public metadata without modifying files:

```bash
openssl x509 -in path/to/cert.pem -noout -text | rg 'Public Key Algorithm|Signature Algorithm|Public-Key:'
```

## 4. False-positive filters

Discard matches that do not represent cryptographic usage:

- Documentation prose, changelogs, or comments discussing algorithms without executing or configuring them.
- Unrelated identifiers containing substrings (for example `rsa` inside `universal`, `dh` inside `width`, `md5` inside a variable name for a third-party external API field you cannot change, though external protocol constraints should be noted if relevant).
- Non-security hash checks explicitly verified as such are not discarded outright; keep them as `P3 Low` with their non-cryptographic purpose clearly stated so the audit remains complete.

