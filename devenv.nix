{
  pkgs,
  config,
  lib,
  ...
}:
let
  isNative = !config.container.isBuilding;
  rustInputs = "\\.rs$|(^|/)Cargo\\.(toml|lock)$|^rust-toolchain\\.toml$|^devenv\\.(nix|yaml|lock)$";

  # Packages are installed native and in containers.
  packages = with pkgs; [
    gh
  ];

  # Dev Packages are only installed in native environments.
  devPackages = with pkgs; [
    cargo-audit
    cargo-deny
    cargo-edit
    cargo-llvm-cov
    cargo-nextest
    cargo-watch
    clang
    codeql
    figlet
    git
    hello
    jq
    mold
    pagefind
    pandoc
    ripgrep
    tailwindcss_4
    trivy
    watchexec
    zola
  ];

  hookBinPath = lib.makeBinPath (
    with pkgs;
    [
      config.languages.rust.toolchainPackage
      clang
      stdenv.cc
      pkg-config
      cmake
      git
      zola
      tailwindcss_4
      pagefind
      coreutils
    ]
    ++ lib.optionals stdenv.isLinux [ mold ]
  );

  rustHookEnv = lib.concatStringsSep "\n" (
    lib.mapAttrsToList (name: value: ''export ${name}="''${${name}:-${toString value}}"'') (
      lib.filterAttrs (
        name: value:
        value != null
        && (
          builtins.elem name [
            "CC"
            "CXX"
            "CC_FOR_BUILD"
            "CXX_FOR_BUILD"
          ]
          || lib.hasPrefix "CARGO_TARGET_" name
        )
      ) config.env
    )
  );

  cargoHook = pkgs.writeShellScript "cargo-git-hook" ''
    export PATH="${hookBinPath}:''${PATH:-}"
    ${rustHookEnv}
    exec cargo "$@"
  '';

  trufflehogExcludePaths = pkgs.writeText "trufflehog-exclude-paths" ''
    (^|/)resources/auto/
  '';

  trufflehogHook = pkgs.writeShellScript "precommit-trufflehog" ''
    set -e
    export PATH="${hookBinPath}:''${PATH:-}"
    exec ${lib.getExe pkgs.trufflehog} git "file://$(git rev-parse --show-toplevel)" --since-commit HEAD --only-verified --fail --exclude-paths="${trufflehogExcludePaths}"
  '';
in
{
  name = "agent-skills";

  env = {
    AGENT_SKILLS_HOME = config.devenv.root;
    PROJECT = config.name;
    RUST_BACKTRACE = "1";
    RUST_LOG = "info";
    NEXTEST_PAGER = "cat";
  };

  cachix = lib.mkIf isNative {
    enable = true;
    pull = [
      "mahdtech"
    ];
    push = "mahdtech";
  };

  devenv = lib.mkIf isNative {
    warnOnNewVersion = true;
  };

  dotenv = lib.mkIf isNative {
    enable = true;
    disableHint = true;
  };

  packages = packages ++ lib.optionals isNative devPackages;

  enterShell = ''
    if [[ "''${CI:-false}" == "true" ]]; then
      echo "devenv running in CI"
    else
      figlet -f slant -w 180 "$(echo "$PROJECT" | tr '[:lower:]-' '[:upper:] ')"

      hello --greeting="Hello ''${USER:-user}, welcome to the $PROJECT project."

      ${lib.optionalString (config.scripts != { }) ''
        echo ""
        echo "#########################"
        echo "#### Helper scripts #####"
        echo "#########################"
        echo "🦾"
        ${lib.concatStrings (
          lib.mapAttrsToList (
            name: value:
            "printf '🦾 %-20s  %s\\n' '${name}' '${
              if value.description != null then value.description else ""
            }'\n"
          ) config.scripts
        )}
        echo "🦾"
        echo "#########################"
      ''}
    fi
    echo -e "\nAGENT_SKILLS_HOME is set to ''${AGENT_SKILLS_HOME:-(not set!)}"
  '';

  languages = {
    nix = {
      enable = isNative;
    };
    javascript = {
      enable = false;
    };
    typescript = {
      enable = false;
    };
    shell = {
      enable = isNative;
    };
    rust = {
      enable = isNative;
      toolchainFile = ./rust-toolchain.toml;
      mold = {
        enable = pkgs.stdenv.isLinux;
      };
    };
  };

  git-hooks = lib.mkIf isNative {
    # Global exclusions written to `.pre-commit-config.yaml` and applied to
    # every file-matching hook. Third-party docs under `resources/auto/` are
    # fetched from upstream and outside repository control.
    excludes = [
      ".agents/"
      ".devenv/"
      "^.vscode/"
      "^node_modules/"
      "^dashboard/content/"
      "^dashboard/public/"
      "^dashboard/static/build/"
      "^dashboard/static/pagefind/"
      "(^|/)resources/auto/"
      "/resources/"
      "^\\.cache/"
      "CHANGELOG.md"
    ];
    hooks = {
      action-validator = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      actionlint = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      cargo-check = {
        enable = true;
        entry = lib.mkForce "${cargoHook} check";
        files = rustInputs;
        args = [
          "--workspace"
          "--all-targets"
          "--locked"
        ];
      };
      check-json = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      check-merge-conflicts = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      check-shebang-scripts-are-executable = {
        enable = true;
        excludes = [
          "^skills/vendor/"
          "\\.rs$"
        ];
      };
      check-symlinks = {
        enable = true;
      };
      check-yaml = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      clippy = {
        enable = true;
        entry = lib.mkForce "${cargoHook} clippy --workspace --all-targets --locked";
        files = rustInputs;
      };
      commitizen = {
        enable = true;
      };
      convco = {
        enable = true;
        settings = {
          configPath = ".versionrc";
        };
      };
      cspell = {
        enable = true;
        excludes = [
          "^skills/vendor/"
          "skills(-archive)?/tooling/opencode-acp/.*\\.md$"
          "^README\\.md$"
          "^agents/AGENTS\\.md$"
          "^skills\\.sh\\.json$"
          "^dashboard/static/\\.well-known/"
          "\\.versionrc$"
        ];
        args = [
          "lint"
          "--no-must-find-files"
        ];
      };

      # `--fix` regenerates dashboard content in place, so it never has to be
      # rebuilt by hand. Rewritten files are left unstaged: the commit stops
      # once, then `git add` and commit again.
      dashboard-lint = {
        enable = true;
        name = "Dashboard Lint";
        entry = "${cargoHook} run -p ask-cli -- dashboard lint --fix";
        files = "^(skills(-archive)?/.*\\.md$|dashboard/(content|themes|css)/|dashboard/config\\.toml$)";
        excludes = [ ];
        always_run = true;
        pass_filenames = false;
        require_serial = true;
      };
      deadnix = {
        enable = true;
      };
      # Tera 2 component arguments take bare braces (`arg={value}`). A quoted
      # `arg="{value}"` renders the literal text instead of failing the build.
      tera-templates = {
        enable = true;
        name = "Tera Templates";
        entry = "${pkgs.writeShellScript "tera-templates" config.scripts.tera-templates.exec}";
        files = "^dashboard/themes/.*/templates/";
      };
      editorconfig-checker = {
        enable = true;
        excludes = [
          "\\.lock$"
          "^skills/vendor/"
        ];
      };
      lychee = {
        enable = true;
        excludes = [
          "\\.lock$"
          "^\\.out-of-scope/"
          "^dashboard/"
          "^skills/vendor/"
          "^skills(-archive)?/tooling/opencode-acp/"
        ];
      };
      markdownlint = {
        enable = true;
        excludes = [
          "^skills/vendor/"
          "^README\\.md$"
          "^agents/AGENTS\\.md$"
        ];
        settings = {
          configuration = {
            MD013 = false;
            MD025 = false;
            MD036 = false;
            MD041 = false;
            MD051 = false;
            MD033 = {
              allowed_elements = [
                "a"
                "b"
                "br"
                "h3"
                "nobr"
                "pre"
                "sup"
                "summary"
                "details"
                "ParamField"
                "Expandable"
                "Warning"
                "ResponseField"
                "span"
                "Card"
                "Note"
                "Info"
                "Steps"
                "Step"
                "Icon"
                "img"
                "mandate"
                "constraints"
                "instructions"
                "exit_criteria"
              ];
            };
          };
        };
      };
      mixed-line-endings = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      nixfmt = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      prettier = {
        enable = true;
      };
      ripsecrets = {
        enable = true;
      };
      rustfmt = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      shellcheck = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      shfmt = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
      };
      skills-test = {
        enable = true;
        name = "Skills Lint";
        entry = "${cargoHook} run -p ask-cli -- skills lint";
        files = "^skills/.*\\.md$";
        pass_filenames = false;
      };
      skills-sync = {
        enable = true;
        name = "Skills Sync";
        entry = "env SKILLS_REPO_ONLY=1 SKILLS_SKIP_DASHBOARD=1 ${cargoHook} run -p ask-cli -- skills sync";
        files = "SKILL\\.md$";
        pass_filenames = false;
        require_serial = true;
      };
      trim-trailing-whitespace = {
        enable = true;
        excludes = [
          "^skills/vendor/"
        ];
      };
      trufflehog = {
        enable = true;
        entry = lib.mkForce "${trufflehogHook}";
      };
      yamllint = {
        enable = true;
        excludes = [ "^skills/vendor/" ];
        settings = {
          configuration = ''
            extends: relaxed
            rules:
              line-length: disable
              indentation: enable
          '';
        };
      };
    };
  };

  starship = {
    enable = isNative;
    config = {
      enable = false;
    };
  };

  devcontainer = {
    enable = isNative;
    settings = {
      customizations = {
        vscode = {
          extensions = [
          ];
        };
      };
    };
  };

  scripts = {
    ask = {
      description = "Unified ask CLI management tool";
      exec = ''
        if [ -f Cargo.toml ]; then
          cargo run -p ask-cli -- "$@"
        else
          echo "ask-cli not yet available; Cargo.toml not found"
          exit 1
        fi
      '';
    };
    skills = {
      description = "Manage agent skills (usage: skills --action <lint|sync|install|uninstall|download-resources|clean-resources>)";
      exec = ''
        cargo run -p ask-cli -- skills "$@"
      '';
    };
    dashboard = {
      description = "Manage the dashboard (usage: dashboard --action <build|serve|css|lint|index>)";
      exec = ''
        cargo run -p ask-cli -- dashboard "$@"
      '';
    };
    codeql-run = {
      package = pkgs.bash;
      description = "Run CodeQL static analysis locally.";
      exec = ''
        ./scripts/codeql-run.sh "$@"
      '';
    };
    dashboard-watch = {
      description = "Refresh dashboard content and search index, then repeat on every skill change";
      exec = ''
        set -uo pipefail
        ask dashboard index
        exec watchexec --postpone --debounce 1s \
          --watch skills --watch skills-archive \
          --watch dashboard/themes --watch dashboard/config.toml \
          -- cargo run --quiet -p ask-cli -- dashboard index
      '';
    };
    dashboard-test = {
      description = "Build the dashboard into a scratch directory and verify the output";
      exec = ''
        ./scripts/test-dashboard.sh "$@"
      '';
    };
    tera-templates = {
      description = "Reject quoted Tera component arguments in dashboard templates";
      exec = ''
        set -euo pipefail
        targets=("$@")
        if [ "''${#targets[@]}" -eq 0 ]; then
          targets=(dashboard/themes)
        fi
        if ${pkgs.gnugrep}/bin/grep -rnE '[a-zA-Z0-9_-]+="[{][^{%#]' "''${targets[@]}"; then
          echo "error: quoted Tera component argument; write arg={value}, not arg=\"{value}\"" >&2
          exit 1
        fi
      '';
    };
    crap = {
      description = "Run cargo-crap analysis";
      exec = ''
        cargo llvm-cov --workspace --lcov --output-path lcov.info && cargo crap --workspace --lcov lcov.info "$@"
      '';
    };
  };

  # `devenv up`: Zola live reload, Tailwind watch, and a watcher that
  # regenerates dashboard content and the search index when a skill changes.
  # Skipped under `devenv test`, which would otherwise start them alongside the tests.
  processes = lib.mkIf (isNative && !config.devenv.isTesting) {
    # Downloaded reference docs link to heading anchors that Zola slugs
    # differently, and their code fences carry info strings Zola's highlighter
    # does not know (`theme={null}`, `candid`). Both print thousands of warnings
    # on every rebuild, so they are filtered here to keep real errors visible;
    # `ask dashboard lint` still shows them.
    zola = {
      exec = "zola --root dashboard serve --port 3000 2>&1 | grep --line-buffered -v -e 'The anchor in the link' -e 'Language `.*` not found'";
    };
    tailwind = {
      exec = "tailwindcss -i dashboard/css/input.css -o dashboard/static/build/css/generated.css --watch=always";
    };
    dashboard-watch = {
      exec = "dashboard-watch";
    };
  };

  enterTest = ''
    ./scripts/run-tests.sh
    ./scripts/test-dashboard.sh
  '';
}
