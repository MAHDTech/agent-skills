+++
title = "sdk-haskell-index"
[extra]
skill = false
category = "tooling"
mermaid = false
skill_name = "devenv"
+++

# Haskell SDK

> Resolve SecretSpec secrets from Haskell

**Changed in version 0.20**

`libsecretspec` was named `secretspec-ffi` through SecretSpec 0.19. New static builds and pkg-config metadata use `libsecretspec.a` and `libsecretspec.pc`.

The Haskell SDK (`secretspec-hs`) is a thin client over the `libsecretspec` C ABI, linked at build time via the Haskell FFI. Resolution happens in the Rust core, so the SDK inherits every provider with no Haskell-side logic.

## Quick start

```
{-# LANGUAGE OverloadedStrings #-}

import qualified Data.Map.Strict as Map
import Data.Function ((&))
import qualified SecretSpec as S

main :: IO ()
main = do
  resolved <-
    S.load
      ( S.builder
          & S.withProvider "keyring://"
          & S.withProfile "production"
          & S.withReason "boot web app"
      )

  print (S.resolvedProvider resolved, S.resolvedProfile resolved)
  case Map.lookup "DATABASE_URL" (S.resolvedSecrets resolved) of
    Just db -> print (S.get db) -- the value, or the file path for as_path secrets
    Nothing -> pure ()
  S.setAsEnv resolved           -- export everything into the process environment
  S.close resolved
```

A missing required secret throws `MissingRequiredError`; any other failure throws `SecretSpecError` (with a stable `errorKind`).

**Changed in version 0.22**

`as_path` uses private temporary files. SDK cleanup releases visible files and hidden composition dependencies (0.22+). Files must be explicitly cleaned up; they are not removed automatically on process exit. See [file delivery and lifetimes](/reference/configuration/#as_path-option).

`as_path` secrets are delivered through files that outlive the call; call `S.close resolved` when done so they do not accumulate in the temp dir.

## Caller context

**New in version 0.20**

```haskell
let caller = S.CallerContext
      "git" (Just "2.51.0") (Just "credential_get") (Just "github.com")
    configured = S.builder & S.withCaller caller
```

Caller context identifies the invoking integration in audit records but never satisfies `require_reason`. Do not put credentials or secret values in it.

## Inline specifications

**New in version 0.20**

Use `withInlineSpec spec baseDir` with an Aeson JSON value to resolve strict inline-spec v2 declarations (SecretSpec 0.21+). `baseDir` resolves relative provider paths; an older static archive fails to link the versioned call symbol.

## Scopes

**New in version 0.17**

Use `withScope "api"` to resolve only a named `[scopes.api]` subset. The selected name is available through `resolvedScope` and `reportScope`:

```
{-# LANGUAGE OverloadedStrings #-}

import Data.Function ((&))
import qualified SecretSpec as S

main :: IO ()
main = do
  resolved <- S.load (S.builder & S.withScope "api")
  S.close resolved
```

## Value-free report

`S.report` returns the inventory/preflight view: per-secret status and provenance, never a value. Unlike `load`, it does not throw when a required secret is missing — that secret appears as a `SecretReport` with `srStatus` `"missing_required"`.

```
{-# LANGUAGE OverloadedStrings #-}

import Data.Function ((&))
import qualified SecretSpec as S

main :: IO ()
main = do
  rep <- S.report (S.builder & S.withProfile "production")
  mapM_ (\s -> print (S.srName s, S.srStatus s, S.srRequired s)) (S.reportSecrets rep)
```

## Typed access (codegen)

Generate a typed record with `secretspec schema` plus [quicktype](https://quicktype.io), then decode `S.fieldsJson resolved`:

```bash
$ secretspec schema | quicktype -s schema --top-level SecretSpec --lang haskell -o Secrets.hs
```

## Building

For a manual static build, disable `pkg-config`, stage `libsecretspec.a` in its own directory, and pass its native dependencies to the linker.

```bash
$ cargo build -p libsecretspec


$ TARGET="$(cargo metadata --no-deps --format-version 1 \
  | grep -o '"target_directory":"[^"]*"' | head -1 | sed 's/.*:"\(.*\)"/\1/')"


# Stage the staticlib alone, and capture its native-static-libs for the linker.
$ LIBDIR="$(mktemp -d)"


$ cp "$TARGET/debug/libsecretspec.a" "$LIBDIR/"


$ NATIVE_LIBS="$(cargo rustc -q -p libsecretspec --crate-type staticlib -- \
  --print native-static-libs 2>&1 | sed -n 's/^note: native-static-libs: //p' | tail -1)"


$ cabal build -f-use-pkg-config --extra-lib-dirs="$LIBDIR" --ghc-options="-optl${NATIVE_LIBS// / -optl}"


$ cabal test -f-use-pkg-config --extra-lib-dirs="$LIBDIR" --ghc-options="-optl${NATIVE_LIBS// / -optl}"
```

### Linking with pkg-config

**New in version 0.19**

Install one library type with [cargo-c](https://github.com/lu-zero/cargo-c):

```bash
# Use "static" (the default) or "shared"; use separate prefixes for both.
$ bash libsecretspec/scripts/cinstall.sh "$PREFIX" static
```

SDK releases after 0.22.0 enable `pkg-config` by default. The explicit flag works with older releases too.

```bash
$ cd secretspec-hs


$ PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" cabal build -f use-pkg-config


$ PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" cabal test  -f use-pkg-config
```

A shared install in a non-system prefix also requires `PREFIX/lib` in the platform’s runtime library search path.
