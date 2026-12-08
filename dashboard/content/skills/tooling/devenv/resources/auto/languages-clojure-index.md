+++
title = "languages-clojure-index"
[extra]
skill = false
category = "tooling"
mermaid = false
skill_name = "devenv"
+++

# clojure

## Options

### languages.clojure.enable

Whether to enable tools for Clojure development.

*Type:* boolean

*Default:*

```nix
false
```

*Example:*

```nix
true
```

*Declared by:*

* <https://github.com/cachix/devenv/blob/main/src/modules/languages/clojure.nix>

### languages.clojure.jdk.package

The JDK package to use for Clojure.

*Type:* package

*Default:*

```nix
config.languages.java.jdk.package
```

*Declared by:*

* <https://github.com/cachix/devenv/blob/main/src/modules/languages/clojure.nix>

### languages.clojure.lsp.enable

Whether to enable Clojure Language Server.

*Type:* boolean

*Default:*

```nix
true
```

*Example:*

```nix
true
```

*Declared by:*

* <https://github.com/cachix/devenv/blob/main/src/modules/languages/clojure.nix>

### languages.clojure.lsp.package

The Clojure language server package to use.

*Type:* package

*Default:*

```nix
pkgs.clojure-lsp
```

*Declared by:*

* <https://github.com/cachix/devenv/blob/main/src/modules/languages/clojure.nix>
