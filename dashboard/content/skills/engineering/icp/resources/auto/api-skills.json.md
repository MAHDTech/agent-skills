+++
title = "api-skills.json"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "icp"
+++

{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "site": {
    "url": "https://skills.internetcomputer.org",
    "name": "Internet Computer Skills",
    "description": "A curated database of agent-readable skills for building on the Internet Computer (ICP). Each skill captures correct dependency versions, configuration formats, and common pitfalls that prevent build failures. Maintained by DFINITY."
  },
  "publisher": {
    "name": "DFINITY Foundation",
    "url": "https://dfinity.org"
  },
  "repository": {
    "name": "dfinity/icskills",
    "url": "https://github.com/dfinity/icskills"
  },
  "license": {
    "spdx": "Apache-2.0",
    "url": "https://www.apache.org/licenses/LICENSE-2.0"
  },
  "generated": "2026-12-07T14:13:34.403Z",
  "count": 45,
  "skills": [
    {
      "name": "agent-web-identity",
      "title": "Agent Web Identity Sign-In",
      "category": "Auth",
      "summary": "Let an AI agent sign in to Internet Identity and call canisters as the user.",
      "keywords": [
        "agent login",
        "AI agent",
        "delegation",
        "act on behalf of user",
        "icp identity link web",
        "authenticate agent",
        "CLI sign in",
        "OISY",
        "NNS app",
        "principal",
        "Internet Identity"
      ],
      "description": "Lets an AI agent or CLI session sign in to Internet Identity and act as a user's app-specific principal (e.g. for oisy.com or nns.ic0.app) via `icp identity link web`. Use when the user asks an agent to log in to an II-powered app, obtain a delegation, or make authorized canister calls on their behalf. Do NOT use for adding II sign-in to a frontend — use the user-sign-in skill instead.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.3.0, browser on the same machine",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/agent-web-identity/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/agent-web-identity/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/agent-web-identity.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/agent-web-identity/SKILL.md"
      }
    },
    {
      "name": "autosync-ic-skills",
      "title": "Automatically Sync Latest IC Skills",
      "category": "Infrastructure",
      "summary": "Install a Claude Code hook that keeps ICP skills up to date every session.",
      "keywords": [
        "auto update skills",
        "sync skills",
        "install skills",
        "Claude Code",
        "SessionStart hook",
        "setup",
        "bootstrap",
        "latest skills",
        "agent skills"
      ],
      "description": "One-time installer that makes a Claude Code project keep its Internet Computer skills up to date automatically. Sets up a SessionStart hook plus a sync script so .claude/skills/ always mirrors the latest skills published at skills.internetcomputer.org. Use when a user wants to install, bootstrap, or enable \"always-latest\" Internet Computer / IC / ICP / Motoko skills in a project, or pastes the link to this skill. This is a one-time setup action, not ongoing IC knowledge — after it runs, the installed hook keeps skills current on every session. Do NOT use for IC coding questions themselves — this only configures auto-updating skills.",
      "license": "Apache-2.0",
      "compatibility": null,
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/autosync-ic-skills/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/autosync-ic-skills/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/autosync-ic-skills.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/autosync-ic-skills/SKILL.md"
      }
    },
    {
      "name": "autoupgrade-icp-cli",
      "title": "Automatically Upgrade the ICP CLI",
      "category": "Infrastructure",
      "summary": "Install a hook that keeps the icp CLI and ic-wasm on the latest release.",
      "keywords": [
        "upgrade icp",
        "update CLI",
        "icp version",
        "ic-wasm",
        "outdated CLI",
        "install icp-cli",
        "Homebrew",
        "npm",
        "SessionStart hook",
        "toolchain update"
      ],
      "description": "One-time installer that keeps a project's Internet Computer CLI toolchain current. Sets up a SessionStart hook plus a script that compares the installed `icp` and `ic-wasm` against the latest release and either reports the upgrade or applies it, using whichever channel each tool was installed from (npm, Homebrew, or the shell installer). Use when a user wants to install, bootstrap, or enable automatic icp-cli / ic-wasm updates, asks to stop running an outdated `icp`, asks how to upgrade or check the version of the ICP CLI, or pastes the link to this skill. This is a one-time setup action, not ongoing IC knowledge. Do NOT use for writing icp.yaml, deploying canisters, or other icp-cli usage questions — load `icp-cli` for those.",
      "license": "Apache-2.0",
      "compatibility": "curl, bash; network access to github.com (and formulae.brew.sh for Homebrew installs)",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/autoupgrade-icp-cli/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/autoupgrade-icp-cli/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/autoupgrade-icp-cli.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/autoupgrade-icp-cli/SKILL.md"
      }
    },
    {
      "name": "buy-cycles",
      "title": "Buy Cycles With a Card",
      "category": "Infrastructure",
      "summary": "Buy cycles with a credit card when you have no ICP to pay for deployment.",
      "keywords": [
        "credit card",
        "fiat",
        "USD",
        "Stripe",
        "CyclePay",
        "pay for cycles",
        "purchase cycles",
        "out of cycles",
        "no ICP",
        "icp cycles buy",
        "funding"
      ],
      "description": "Buy cycles with a credit card for the CLI's own identity with `icp cycles buy`, through CyclePay's on-chain gateway, then continue deploying. Use when a mainnet deploy or canister creation fails for lack of cycles, the user has no ICP, no wallet or no exchange account, or asks to pay for cycles by card, Stripe, fiat or USD. Do NOT use for converting ICP you already hold (cycles-management: `icp cycles mint`), for topping up a canister from an existing balance, or for Internet Identity sign-in (agent-web-identity).",
      "license": "Apache-2.0",
      "compatibility": "icp-cli with `icp cycles buy` (dfinity/icp-cli#815; `icp cycles --help` lists `buy`), or any icp-cli >= 1.0 for the `icp canister call` fallback. Mainnet (`-n ic`). A human with a browser on any device to pay.",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/buy-cycles/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/buy-cycles/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/buy-cycles.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/buy-cycles/SKILL.md"
      }
    },
    {
      "name": "caffeine-app",
      "title": "Caffeine App (build from scratch)",
      "category": "Integration",
      "summary": "Scaffold and build a complete Caffeine (caffeine.ai) app with its CLI.",
      "keywords": [
        "caffeine.ai",
        "caffeine.toml",
        "scaffold",
        "new project",
        "React",
        "Vite",
        "app builder",
        "caffeine CLI",
        "full-stack app",
        "template"
      ],
      "description": "Scaffold and build a complete Caffeine app (caffeine.ai) from scratch — the project layout, the caffeine.toml workspace + canister manifests, the mops.toml for the single Motoko `backend` canister, the React/Vite frontend, and the caffeine CLI build loop (auth login, doctor, install, check --fix, preview --build). Use whenever the user wants to create, scaffold, set up, or build a Caffeine app or a caffeine.ai project, asks about caffeine.toml or mops.toml structure, or needs the caffeine CLI workflow — even if they do not say the words 'from scratch'. Always pair it with the `writing-motoko` skill for the backend code. Do NOT use it for Motoko language syntax or compiler errors (use the `writing-motoko` skill), and do NOT use it for generic Internet Computer / dfx / icp deployment (use the `icp-cli` skill).",
      "license": "Apache-2.0",
      "compatibility": "@caffeineai/cli (the `caffeine` command), Node.js >= 20.19, pnpm, mops >= 3.0.0, network access + a caffeine.ai account",
      "updated": "2026-11-26T16:28:56.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/caffeine-app/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/caffeine-app/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/caffeine-app.json",
        "source": "https://github.com/dfinity/icskills/blob/5d4851fbdd1506a8205b034cd17ee041f4581be6/skills/caffeine-app/SKILL.md"
      }
    },
    {
      "name": "canister-audit",
      "title": "Canister Audit",
      "category": "Security",
      "summary": "Audit a Rust canister you didn't write and prove findings with a PocketIC exploit.",
      "keywords": [
        "security audit",
        "vulnerability",
        "exploit",
        "PocketIC",
        "penetration test",
        "code review",
        "Rust",
        "ic-cdk",
        "proof of concept",
        "bug bounty"
      ],
      "description": "Audit an existing Internet Computer Rust canister (ic-cdk) for security flaws and PROVE a confirmed one with a PocketIC reproduction. Covers detecting the canister, a high-recall static first pass, a systematic review against the canister-security pitfalls, and the distinctive step: building the canister to wasm and executing the exploit in PocketIC to turn a suspected flaw into a demonstrated one. Use when reviewing or auditing a canister you did NOT write, or proving a finding before you report it. Complements canister-security (which teaches the secure patterns); this one finds and proves violations of them.",
      "license": "Apache-2.0",
      "compatibility": "a Rust ic-cdk canister repo (ic-cdk >= 0.18); cargo + the wasm32-unknown-unknown target; the pocket-ic crate (16.x) for the proof step, which downloads its matching server; Semgrep and cargo-audit optional",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/canister-audit/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/canister-audit/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/canister-audit.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/canister-audit/SKILL.md"
      }
    },
    {
      "name": "canhelp",
      "title": "Canister Help",
      "category": "Infrastructure",
      "summary": "Summarize a mainnet canister's Candid interface, like --help for canisters.",
      "keywords": [
        "candid",
        "interface",
        "methods",
        "canister API",
        "describe canister",
        "inspect canister",
        "did file",
        "canister ID lookup",
        "what does this canister do"
      ],
      "description": "Display a human-readable summary of a canister's interface given its mainnet canister ID or a human-readable name. Like --help but for canisters. Only for mainnet canisters — for local canisters, read the generated .did file in your project directly.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.1.0",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/canhelp/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/canhelp/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/canhelp.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/canhelp/SKILL.md"
      }
    },
    {
      "name": "canister-security",
      "title": "Canister Security",
      "category": "Security",
      "summary": "Secure canister patterns: access control, reentrancy, async safety and upgrades.",
      "keywords": [
        "security",
        "access control",
        "authorization",
        "anonymous principal",
        "reentrancy",
        "CallerGuard",
        "saga",
        "cycle drain",
        "DoS",
        "trap",
        "permissions",
        "admin"
      ],
      "description": "IC-specific security patterns for canister development in Motoko and Rust. Covers access control, anonymous principal rejection, reentrancy prevention (CallerGuard pattern), async safety (saga pattern), callback trap handling, cycle drain protection, and safe upgrade patterns. Use when writing or modifying any canister that modifies state, handles tokens, makes inter-canister calls, or implements access control.",
      "license": "Apache-2.0",
      "compatibility": null,
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/canister-security/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/canister-security/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/canister-security.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/canister-security/SKILL.md"
      }
    },
    {
      "name": "certified-variables",
      "title": "Certified Variables",
      "category": "Security",
      "summary": "Make query responses verifiable with certified data and Merkle trees.",
      "keywords": [
        "certification",
        "certified data",
        "Merkle tree",
        "BLS signature",
        "verify query",
        "response authenticity",
        "http certification",
        "tamper proof",
        "witness"
      ],
      "description": "Serve cryptographically verified responses from query calls using Merkle trees and subnet BLS signatures. Covers the certified data API, RbTree/CertTree construction, witness generation, HTTP response certification for custom http_request canisters (ic-http-certification), and frontend certificate validation (@dfinity/certificate-verification). Use when query responses need verification, certified data, or response authenticity proofs. For static frontends served by the certified-assets canister, use the static-site skill instead: certification is automatic there.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/certified-variables/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/certified-variables/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/certified-variables.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/certified-variables/SKILL.md"
      }
    },
    {
      "name": "ckbtc",
      "title": "ckBTC (chain-key Bitcoin)",
      "category": "DeFi",
      "summary": "Accept, send and withdraw Bitcoin as ckBTC from a canister.",
      "keywords": [
        "Bitcoin",
        "BTC",
        "deposit",
        "withdraw",
        "minter",
        "UTXO",
        "payments",
        "wrapped bitcoin",
        "chain-key",
        "subaccount"
      ],
      "description": "Accept, send, and manage ckBTC (chain-key Bitcoin). Covers BTC deposit flow via minter, ckBTC transfers, withdrawal to BTC, subaccount derivation, and UTXO management. Use when integrating Bitcoin, ckBTC, BTC deposits, or BTC withdrawals in a canister. Do NOT use for plain token transfers without BTC minting/withdrawal — use icrc-ledger instead.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/ckbtc/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/ckbtc/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/ckbtc.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/ckbtc/SKILL.md"
      }
    },
    {
      "name": "cketh",
      "title": "ckETH and ckERC20 (chain-key Ethereum)",
      "category": "DeFi",
      "summary": "Deposit and withdraw ETH and ERC-20 tokens as ckETH and ckERC20.",
      "keywords": [
        "Ethereum",
        "ETH",
        "ERC-20",
        "USDC",
        "USDT",
        "stablecoin",
        "ckUSDC",
        "ckUSDT",
        "bridge",
        "deposit",
        "withdraw",
        "minter",
        "chain-key"
      ],
      "description": "Integrate ckETH and ckERC20 tokens (ckUSDC, ckUSDT, ckEURC, ckWBTC, ckLINK, ...) into an IC app. Covers discovering supported ckERC20 tokens, converting ETH/ERC-20 to ckETH/ckERC20 via per-account deposit addresses (deposit_eth / deposit_erc20, works from exchanges) or the helper smart contract (depositEth / depositErc20), withdrawing with withdraw_eth / withdraw_erc20, address derivation, fees, minimums, and which calls belong in the frontend vs the backend. Use when the user mentions ckETH, ckERC20, ckUSDC, ckUSDT, or depositing/withdrawing ETH or ERC-20 tokens to/from ICP. Do NOT use for plain ICRC-1 transfers of ck tokens (use icrc-ledger) or for signing arbitrary Ethereum transactions from a canister (use evm-rpc).",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2, Node.js >= 22 for frontend code",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/cketh/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/cketh/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/cketh.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/cketh/SKILL.md"
      }
    },
    {
      "name": "cksol",
      "title": "ckSOL (chain-key SOL)",
      "category": "DeFi",
      "summary": "Deposit and withdraw Solana SOL as ckSOL on ICP.",
      "keywords": [
        "Solana",
        "SOL",
        "deposit",
        "withdraw",
        "bridge",
        "minter",
        "chain-key",
        "deposit address"
      ],
      "description": "Integrate ckSOL (chain-key SOL) into an IC app. Covers converting SOL to ckSOL via per-account Solana deposit addresses (get_deposit_address + deposit_sol with cycles, works from exchanges), withdrawing ckSOL to SOL (icrc2_approve + withdraw_sol), tracking deposit/withdrawal status, deposit-address derivation, fees, minimums, and which calls belong in the frontend vs a backend canister. Use when the user mentions ckSOL, Solana deposits or withdrawals on ICP, or moving SOL to/from the Internet Computer. Do NOT use for plain ICRC-1 ckSOL transfers (use icrc-ledger), SPL tokens, or signing arbitrary Solana transactions from a canister (use the SOL RPC canister / threshold Ed25519 directly).",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2, Node.js >= 22 for frontend code",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/cksol/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/cksol/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/cksol.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/cksol/SKILL.md"
      }
    },
    {
      "name": "cloud-engine-canisters",
      "title": "Cloud Engine Canisters",
      "category": "CloudEngine",
      "summary": "Rules for canister code running on a cloud engine (OpenCloud) subnet.",
      "keywords": [
        "cloud engine",
        "OpenCloud",
        "CloudEngine subnet",
        "bounded wait",
        "no cycles",
        "proxy canister",
        "IC0504",
        "cross-subnet calls",
        "engine canister"
      ],
      "description": "Rules for canister code on a cloud engine (CloudEngine subnet, e.g. OpenCloud). Engine canisters hold 0 cycles: drop `(with cycles = …)` (IC0504). Cross-subnet calls must be bounded-wait and cycle-free (`(with timeout = N)`, `Call::bounded_wait`) or rejected: 'Unbounded-wait calls and calls with cycles are not allowed to CloudEngine subnets'. HTTPS outcalls use the ordinary wrapper and are free; never via the proxy ('Replicas had different responses'). XRC, threshold ECDSA/Schnorr, vetKD, the Bitcoin API and EVM/SOL RPC go via the engine's proxy canister: get its id first (`listEngineProxyIds`). Hand-encode arguments: chain-key helpers attach cycles. Derived keys belong to the proxy. AI inference goes through the engine-operator's `inference_request` (it holds the key; never call the provider yourself; set `max_tokens`, outcalls have 30 s). Use when planning, writing or debugging engine canister code, signing or deriving keys, or on these errors. Do NOT use for deploying a proxy (deploy-to-cloud-engine).",
      "license": "Apache-2.0",
      "compatibility": "A cloud engine (CloudEngine subnet) to run on, plus a deployed proxy canister for any chain-key or XRC call; Motoko examples need moc >= 0.14.2 (parenthetical `(with cycles = …)` / `(with timeout = N)` call attributes) and `to_candid` / `from_candid`, Rust examples need ic-cdk >= 0.18 (bounded-wait `Call` API); Rust outcalls use whichever wrapper the crate line provides (`ic-cdk-management-canister` 0.2 needs ic-cdk >= 0.20.3; `ic_cdk::management_canister` only up to 0.19)",
      "updated": "2026-12-07T14:12:39.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/cloud-engine-canisters/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/cloud-engine-canisters/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/cloud-engine-canisters.json",
        "source": "https://github.com/dfinity/icskills/blob/87d5eebf256d6a554017d14e1dfa2436a1a864f7/skills/cloud-engine-canisters/SKILL.md"
      }
    },
    {
      "name": "custom-domains",
      "title": "Custom Domains",
      "category": "Frontend",
      "summary": "Serve a canister under your own domain name with DNS and TLS.",
      "keywords": [
        "custom domain",
        "domain name",
        "DNS",
        "CNAME",
        "TXT record",
        "TLS",
        "SSL",
        "HTTPS certificate",
        "ic-domains",
        "boundary node",
        "own domain",
        "website address",
        "vanity URL"
      ],
      "description": "Register and manage custom domains for IC canisters via the HTTP gateway custom domain service. Covers DNS record configuration (CNAME, TXT, ACME challenge), the .well-known/ic-domains file, domain registration/validation/update/deletion via the REST API, TLS certificate provisioning, and HttpAgent host configuration. Use when the user wants to serve a canister under a custom domain, configure DNS for IC, register a domain with boundary nodes, troubleshoot custom domain issues (including a cloud engine console warning that the engine can't write /.well-known/ic-domains), or update/remove a custom domain. Do NOT use for general frontend hosting or asset/static-site canister configuration without custom domains — use static-site instead.",
      "license": "Apache-2.0",
      "compatibility": "curl, DNS registrar access, deployed canister",
      "updated": "2026-11-19T14:38:29.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/custom-domains/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/custom-domains/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/custom-domains.json",
        "source": "https://github.com/dfinity/icskills/blob/1ad5f3a56ba3b6ee8bf2372630c65d4776b75357/skills/custom-domains/SKILL.md"
      }
    },
    {
      "name": "cycles-management",
      "title": "Cycles Management",
      "category": "Infrastructure",
      "summary": "Check, top up and convert cycles, and keep canisters from freezing.",
      "keywords": [
        "cycles",
        "top up",
        "balance",
        "freezing threshold",
        "frozen canister",
        "out of cycles",
        "gas",
        "fees",
        "CMC",
        "ICP to cycles",
        "canister creation",
        "costs"
      ],
      "description": "Manage cycles and canister lifecycle. Covers cycle balance checks, top-ups, freezing thresholds, canister creation, and ICP-to-cycles conversion via the CMC. Use when working with cycles, canister funding, freezing threshold, frozen canister, out of cycles, top-up, canister creation, or cycle balance. Do NOT use for wallet-to-dApp integration or ICRC signer flows — use wallet-integration instead.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/cycles-management/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/cycles-management/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/cycles-management.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/cycles-management/SKILL.md"
      }
    },
    {
      "name": "deploy-to-cloud-engine",
      "title": "Deploy to Cloud Engine",
      "category": "CloudEngine",
      "summary": "Deploy a built ICP project to a cloud engine (OpenCloud).",
      "keywords": [
        "deploy",
        "cloud engine",
        "OpenCloud",
        "ship",
        "publish",
        "hosting",
        "MCP",
        "icp_deploy",
        "bundle",
        "engine subnet",
        "icp deploy",
        "console app",
        "proxy canister"
      ],
      "description": "Deploys a built Internet Computer project to a cloud engine (OpenCloud). With the ICP MCP connector's `icp_deploy` tool this is one call: the project's IC-network environment plus the engine's subnet id as `subnet` (see `deploy-with-mcp`). Omitting `subnet` silently bills canisters onto a public subnet. Without it: install each wasm through the engine-operator's `proxy` (wasm only), or the icp CLI (`icp identity link web`, then `icp deploy --subnet`). Every route needs the subnet id, an enrolled principal, `setApp` or `__META_*` to name and icon a console app, version metadata (service:git:sha), the II derivation origin, and a proxy canister for Bitcoin/Ethereum signing, VetKeys or exchange rates. Use when shipping to a cloud engine, on mention of OpenCloud, an engine subnet id or icp_deploy, when sandbox sign-in never completes, or when funding a proxy or topping up a balance (failing proxied calls: cloud-engine-canisters). Do NOT use for a mainnet deploy with no engine (icp-cli) or canister logic.",
      "license": "Apache-2.0",
      "compatibility": "icp_deploy route: the ICP MCP connector with Actions & questions access and an `icp_deploy` tool, plus icp-cli >= 0.3.0 where the bundle is built. Engine-operator `proxy` route: the same connector, on an engine whose engine-operator has `proxy`. CLI route: icp-cli >= 0.3.0 (verified against 0.3.0, 1.0.2, 1.3.0; delegation handoff needs 1.0.x; the `proxy` template needs `icp new --subfolder`) and a browser for the Internet Identity sign-in. All: a cloud engine console account",
      "updated": "2026-12-07T14:12:39.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/deploy-to-cloud-engine/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/deploy-to-cloud-engine/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/deploy-to-cloud-engine.json",
        "source": "https://github.com/dfinity/icskills/blob/87d5eebf256d6a554017d14e1dfa2436a1a864f7/skills/deploy-to-cloud-engine/SKILL.md"
      }
    },
    {
      "name": "encrypted-maps",
      "title": "Encrypted Maps",
      "category": "Security",
      "summary": "End-to-end encrypted, shareable key-value storage with vetKeys EncryptedMaps.",
      "keywords": [
        "encryption",
        "encrypted storage",
        "password manager",
        "encrypted notes",
        "secure vault",
        "privacy",
        "secrets",
        "vetKeys",
        "sharing",
        "access rights",
        "end-to-end"
      ],
      "description": "Add access-controlled, end-to-end encrypted key-value storage to a canister with the vetKeys EncryptedMaps library (ic-vetkeys for Rust and Motoko backends, @icp-sdk/vetkeys for the frontend). Values are encrypted client-side under vetKeys and shared between principals with per-user access rights (Read, ReadWrite, ReadWriteManage). Use when building a password manager, encrypted notes, a secure vault, or any app that stores and shares encrypted data on-chain. Start here for encrypted storage; escalate to the vetkeys skill only for BLS signatures, custom IBE, or timelock encryption.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/encrypted-maps/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/encrypted-maps/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/encrypted-maps.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/encrypted-maps/SKILL.md"
      }
    },
    {
      "name": "evm-rpc",
      "title": "EVM RPC",
      "category": "Integration",
      "summary": "Call Ethereum and other EVM chains from a Rust canister via the EVM RPC canister.",
      "keywords": [
        "Ethereum",
        "EVM",
        "JSON-RPC",
        "Arbitrum",
        "Base",
        "Optimism",
        "ERC-20",
        "smart contract",
        "eth_call",
        "blockchain integration",
        "send transaction"
      ],
      "description": "Call Ethereum and EVM chains from IC canisters (Rust) via the EVM RPC canister using the evm_rpc_client crate. Covers typed API calls, raw JSON-RPC, multi-provider consensus, ERC-20 reads, and sending pre-signed transactions. Use when calling Ethereum, Arbitrum, Base, Optimism, or any EVM chain from a Rust canister. Do NOT use for generic HTTPS calls to non-EVM APIs — use https-outcalls instead.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/evm-rpc/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/evm-rpc/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/evm-rpc.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/evm-rpc/SKILL.md"
      }
    },
    {
      "name": "https-outcalls",
      "title": "HTTPS Outcalls",
      "category": "Integration",
      "summary": "Call external web APIs from a canister with HTTPS outcalls.",
      "keywords": [
        "HTTP request",
        "external API",
        "fetch",
        "REST",
        "web2",
        "oracle",
        "outcalls",
        "transform",
        "http_request",
        "call API from canister",
        "internet access"
      ],
      "description": "Make HTTPS requests from canisters to external web APIs. Covers replicated, non-replicated and flexible outcalls, transform functions for consensus, both cycle pricing versions (legacy and pay-as-you-go via ic0.cost_http_request_v2), response size limits, and idempotency patterns. Use when a canister needs to call an external API, fetch data from the web, make HTTP requests, choose a pricing_version, or use flexible_http_request. Do NOT use for EVM/Ethereum calls — use evm-rpc instead.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2; pricing version 2 and flexible outcalls need ic-cdk >= 0.20.3 with ic-cdk-management-canister >= 0.2.0 (Rust), or the ic mops package >= 6.0.0 with moc >= 2.1.0 (Motoko)",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/https-outcalls/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/https-outcalls/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/https-outcalls.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/https-outcalls/SKILL.md"
      }
    },
    {
      "name": "ic-dashboard",
      "title": "IC Dashboard APIs",
      "category": "Integration",
      "summary": "Query the public IC Dashboard REST APIs for canister, token and network data.",
      "keywords": [
        "dashboard",
        "REST API",
        "network stats",
        "metrics",
        "explorer",
        "canister info",
        "token data",
        "SNS data",
        "ICP ledger",
        "analytics",
        "off-chain"
      ],
      "description": "Query the public REST APIs that power dashboard.internetcomputer.org. Covers canister metadata, ICRC ledger data, SNS data, ICP ledger, and network metrics with cursor-based pagination. Use when fetching canister info, token data, SNS proposals, or network stats via HTTP from off-chain code. No canister deployment or cycles needed.",
      "license": "Apache-2.0",
      "compatibility": null,
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/ic-dashboard/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/ic-dashboard/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/ic-dashboard.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/ic-dashboard/SKILL.md"
      }
    },
    {
      "name": "icp-cli",
      "title": "ICP CLI",
      "category": "Infrastructure",
      "summary": "Build, deploy and manage IC projects with the icp CLI and icp.yaml.",
      "keywords": [
        "icp",
        "dfx",
        "command line",
        "deploy",
        "icp.yaml",
        "local network",
        "project setup",
        "canister",
        "environment",
        "identity",
        "recipes",
        "bundle",
        "getting started"
      ],
      "description": "Guides use of the icp command-line tool for building and deploying Internet Computer applications. Covers project configuration (icp.yaml), recipes, environments, canister lifecycle, identity management, and bundling a project into a self-contained .icp package (icp project bundle). Use when building, deploying, or managing any IC project. Use when the user mentions icp, dfx, canister deployment, local network, project setup, or bundling/packaging an app as an .icp file. Do NOT use for canister-level programming patterns like access control, inter-canister calls, or stable memory — use domain-specific skills instead.",
      "license": "Apache-2.0",
      "compatibility": null,
      "updated": "2026-12-07T14:12:39.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/icp-cli/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/icp-cli/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/icp-cli.json",
        "source": "https://github.com/dfinity/icskills/blob/87d5eebf256d6a554017d14e1dfa2436a1a864f7/skills/icp-cli/SKILL.md"
      }
    },
    {
      "name": "icp-deploy-check",
      "title": "ICP Deploy Check",
      "category": "Security",
      "summary": "Pre-deploy safety checklist for a Rust canister before going to mainnet.",
      "keywords": [
        "mainnet",
        "pre-deploy",
        "checklist",
        "safety gate",
        "ready for production",
        "CI check",
        "fetch_root_key",
        "controllers",
        "anonymous principal",
        "launch readiness"
      ],
      "description": "Pre-deploy safety gate for an Internet Computer Rust canister (ic-cdk). A fast, read-only checklist for the five deploy-time footguns that brick a canister or let anyone drain it - anonymous-principal access, fetch_root_key in shipped code, unguarded admin methods, pre_upgrade traps, single controller - with grep signals, the tracing rules to confirm each hit, and a PASS/FAIL/REVIEW report. Use before `icp deploy -e ic` (or `dfx deploy --network ic`), in CI, or when asked whether a canister is ready or safe for mainnet. For the secure-coding patterns themselves, use canister-security.",
      "license": "Apache-2.0",
      "compatibility": "a local Rust canister repo (ic-cdk >= 0.18); ripgrep; no network, no mainnet action",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/icp-deploy-check/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/icp-deploy-check/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/icp-deploy-check.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/icp-deploy-check/SKILL.md"
      }
    },
    {
      "name": "icrc-ledger",
      "title": "ICRC Token Ledgers",
      "category": "DeFi",
      "summary": "Transfer tokens and use ICRC-1/ICRC-2 ledgers, including ICP itself.",
      "keywords": [
        "tokens",
        "ICP transfer",
        "ICRC-1",
        "ICRC-2",
        "balance",
        "approve",
        "allowance",
        "transfer_from",
        "fungible token",
        "create token",
        "ledger",
        "payments",
        "fees"
      ],
      "description": "Deploy and interact with ICRC-1/ICRC-2 token ledgers (ICP, ckBTC, ckETH). Covers transfers, balances, approve/transferFrom allowances, fee handling, and ledger deployment. Use when working with ICP transfers, token transfers, balances, ICRC-1, ICRC-2, approve, allowance, or any fungible token on IC. Do NOT use for ckBTC minting or BTC deposit/withdrawal flows — use ckbtc instead.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/icrc-ledger/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/icrc-ledger/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/icrc-ledger.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/icrc-ledger/SKILL.md"
      }
    },
    {
      "name": "migrating-to-moc-2",
      "title": "Migrating to moc 2",
      "category": "Motoko",
      "summary": "Upgrade a Motoko project from moc 1 to moc 2 and fix every new error.",
      "keywords": [
        "moc 2",
        "Motoko compiler",
        "upgrade compiler",
        "toolchain bump",
        "breaking changes",
        "compile errors",
        "new version",
        "migration guide"
      ],
      "description": "Move a Motoko project from moc 1 to moc 2 — toolchain bump, removed compiler flags, and the fix for every new error. Load when bumping the moc toolchain to a 2.x release, when code that built on moc 1 fails on moc 2, or when one codebase must compile with both.",
      "license": "Apache-2.0",
      "compatibility": "moc >= 2.0.0, mops >= 3.0.0",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/migrating-to-moc-2/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/migrating-to-moc-2/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/migrating-to-moc-2.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/migrating-to-moc-2/SKILL.md"
      }
    },
    {
      "name": "mops-cli",
      "title": "Mops CLI",
      "category": "Infrastructure",
      "summary": "Manage Motoko packages, toolchain and builds with the mops CLI.",
      "keywords": [
        "mops",
        "package manager",
        "dependencies",
        "mops.toml",
        "install package",
        "Motoko",
        "moc version",
        "lint",
        "lintoko",
        "build",
        "toolchain"
      ],
      "description": "Manage Motoko projects with the mops CLI — toolchain pinning, dependency management, type-checking, building, and linting. Use when working with mops.toml, mops.lock, running mops commands, adding/removing packages, pinning moc or lintoko versions, checking or building canisters, configuring moc flags, or setting up a new Motoko project.",
      "license": "Apache-2.0",
      "compatibility": "mops >= 3.3.0",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/mops-cli/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/mops-cli/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/mops-cli.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/mops-cli/SKILL.md"
      }
    },
    {
      "name": "migrating-motoko-actors",
      "title": "Motoko Actor Migrations",
      "category": "Motoko",
      "summary": "Evolve Motoko actor state across upgrades with the mops migration chain.",
      "keywords": [
        "Motoko",
        "migration",
        "upgrade",
        "schema change",
        "stable fields",
        "data migration",
        "rename field",
        "change type",
        "migrations directory",
        "persistent actor"
      ],
      "description": "Motoko actor state migration and schema evolution using the mops-managed migration chain (a migrations/ directory of timestamped files). Use when upgrading canisters, changing actor field types, renaming or adding stable fields, deciding implicit vs explicit migration, or writing migration files — including one-shot changes. For unexplained compatibility diagnostics, frozen migration files, a non-empty first OldActor, projects converted from legacy persistence, or requests to remove the chain or revert to inline (with migration = ...), use troubleshooting-motoko-migrations.",
      "license": "Apache-2.0",
      "compatibility": "moc >= 1.11.2, core >= 2.5.0",
      "updated": "2026-11-26T16:28:56.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/migrating-motoko-actors/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/migrating-motoko-actors/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/migrating-motoko-actors.json",
        "source": "https://github.com/dfinity/icskills/blob/5d4851fbdd1506a8205b034cd17ee041f4581be6/skills/migrating-motoko-actors/SKILL.md"
      }
    },
    {
      "name": "motoko-commandments",
      "title": "Motoko Commandments",
      "category": "Motoko",
      "summary": "The ground rules for writing modern Motoko, each pointing to the skill with the details.",
      "keywords": [
        "ground rules",
        "rules",
        "best practices",
        "coding standards",
        "conventions",
        "style guide",
        "Motoko 2.0",
        "moc 2",
        "modern Motoko",
        "checklist"
      ],
      "description": "The ground rules for writing Motoko on the Internet Computer: Motoko 2.0 syntax, small modules instead of monoliths, invariants in types, state from the migration chain, independent verification of every migration, authorization, Result-based errors and the mops toolchain, each pointing to the skill with the details. Load at the start of any Motoko work, migrations included, next to the skill for the task, or when asked for Motoko rules, standards or best practices. Do NOT use it instead of that skill for a specific API or compiler error (writing-motoko), the steps of a migration (migrating-motoko-actors), or a design review of existing code (reviewing-motoko).",
      "license": "Apache-2.0",
      "compatibility": "moc >= 2.0.0, mops >= 3.0.0",
      "updated": "2026-12-04T14:58:54.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/motoko-commandments/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/motoko-commandments/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/motoko-commandments.json",
        "source": "https://github.com/dfinity/icskills/blob/61dd7f9dc54d3d521b895ae13de0a64347f39e03/skills/motoko-commandments/SKILL.md"
      }
    },
    {
      "name": "multi-canister",
      "title": "Multi-Canister Architecture",
      "category": "Core",
      "summary": "Design apps that span several canisters and call each other.",
      "keywords": [
        "inter-canister calls",
        "cross-canister",
        "architecture",
        "scaling",
        "canister factory",
        "bounded wait",
        "async",
        "microservices",
        "payload limit",
        "call another canister"
      ],
      "description": "Design and deploy multi-canister dapps. Covers inter-canister calls, canister factory pattern, async messaging pitfalls, bounded vs unbounded wait, and 2MB payload limits. Use when splitting an app across canisters, making inter-canister or cross-canister calls, or designing canister-to-canister communication. Do NOT use for single-canister apps.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/multi-canister/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/multi-canister/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/multi-canister.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/multi-canister/SKILL.md"
      }
    },
    {
      "name": "organization-sign-in",
      "title": "Organization Sign-In",
      "category": "Auth",
      "summary": "Let staff sign in to Internet Identity apps with the organization's own SSO.",
      "keywords": [
        "SSO",
        "single sign-on",
        "enterprise",
        "Okta",
        "Entra ID",
        "Azure AD",
        "Google Workspace",
        "Auth0",
        "OIDC",
        "OpenID",
        "company login",
        "employees"
      ],
      "description": "Set up an organization's own single sign-on for Internet Identity, so staff sign in to II-powered apps against Okta, Entra ID, Google Workspace or Auth0. Nothing registers with II: it discovers the configuration from /.well-known/ii-openid-configuration on the organization's domain. Covers the OIDC client, the discovery file and every field, per-app clients including salted-hash keys, gate_all_apps, stable_identifier_claim, the limits that reject the whole file, and II's caching windows. Use when an organization wants its employees to sign in with its own identity provider, when II offers no SSO for a domain that has published the file, or when an edit to that file has not taken effect yet. This is the organization's side, done by whoever administers the domain. For an app sending users there with ssoDomain, load user-sign-in. Do NOT use for signing in to II with a personal Google, Apple or Microsoft account, which is ordinary OpenID and needs none of this.",
      "license": "Apache-2.0",
      "compatibility": "an OIDC provider (Okta, Entra ID, Google Workspace or Auth0), HTTPS hosting for the organization's domain",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/organization-sign-in/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/organization-sign-in/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/organization-sign-in.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/organization-sign-in/SKILL.md"
      }
    },
    {
      "name": "pwa-ready-app",
      "title": "PWA-Ready App",
      "category": "Frontend",
      "summary": "Make an ICP frontend installable: manifest, icons and a service worker.",
      "keywords": [
        "PWA",
        "progressive web app",
        "installable",
        "install button",
        "add to home screen",
        "manifest",
        "webmanifest",
        "service worker",
        "standalone",
        "iOS home screen",
        "offline",
        "sw.js",
        "window controls overlay",
        "title bar",
        "splash screen",
        "edge to edge",
        "safe area",
        "status bar",
        "navigation bar",
        "app badge",
        "unread count",
        "shortcuts",
        "screenshots",
        "open fast",
        "cache"
      ],
      "description": "Make an Internet Computer frontend an installable Progressive Web App (PWA) that feels native: manifest, icons, a service worker served from the asset canister, splash screen, edge-to-edge colors and safe areas, an Install button or Add to Home Screen steps, and the desktop title bar. Covers which origin the installed app belongs to, how Safari installed apps (iOS Home Screen, macOS Dock) keep their own storage and sign-in while Chromium installed apps share the browser's, and what installing changes for an app that already sends Internet Identity notifications. Use when an app should be installable, added to the Home Screen or run standalone, when an installed app shows white bars or a white launch screen, or when adding a manifest or service worker to an ICP frontend. Load before user-notifications when building an app that will notify users. Do NOT use for native mobile apps, for hosting the frontend itself (use static-site) or for sending notifications (use user-notifications).",
      "license": "Apache-2.0",
      "compatibility": "@icp-sdk/auth >= 11.2.0, Vite or another bundler for the service worker",
      "updated": "2026-12-03T19:39:40.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/pwa-ready-app/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/pwa-ready-app/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/pwa-ready-app.json",
        "source": "https://github.com/dfinity/icskills/blob/fc9c71679cb1ff83f028d9f7e2fb77381778e4c0/skills/pwa-ready-app/SKILL.md"
      }
    },
    {
      "name": "reviewing-motoko",
      "title": "Reviewing Motoko",
      "category": "Motoko",
      "summary": "Design review of existing Motoko code, with severity-ranked findings.",
      "keywords": [
        "Motoko",
        "code review",
        "review",
        "audit",
        "refactor",
        "design",
        "best practices",
        "critique",
        "code quality"
      ],
      "description": "Design review for existing Motoko backends — judging whether code is well designed, not how to write it. Covers invariants encoded in types (variants over Text, correlated fields, case _ smells), stable vs transient state discipline under enhanced migration, file structure (types.mo/lib/mixins/main.mo), and severity-ranked findings (Blocker/Warning/Note). Use when reviewing, auditing, critiquing, or refactoring existing .mo files, or when asked for code-review feedback on a Motoko canister. Do NOT use for writing new Motoko code or fixing compiler errors (writing-motoko), authoring migration files (migrating-motoko-actors), or deployment.",
      "license": "Apache-2.0",
      "compatibility": "moc >= 1.12.0, core >= 2.6.0, mops >= 3.0.0",
      "updated": "2026-11-26T16:28:56.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/reviewing-motoko/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/reviewing-motoko/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/reviewing-motoko.json",
        "source": "https://github.com/dfinity/icskills/blob/5d4851fbdd1506a8205b034cd17ee041f4581be6/skills/reviewing-motoko/SKILL.md"
      }
    },
    {
      "name": "service-discoverability",
      "title": "Service Discoverability",
      "category": "Frontend",
      "summary": "Make a canister app discoverable to AI agents and ICP MCP from its URL.",
      "keywords": [
        "AI agents",
        "MCP",
        "discoverability",
        "agent-ready",
        "ic-architecture",
        "manifest",
        "getApiDoc",
        "candid:service",
        "OQL",
        "machine-readable",
        "LLM"
      ],
      "description": "Make a canister app discoverable to an AI agent from just its URL, including through ICP MCP. Covers publishing a /.well-known/ic-architecture manifest of your canisters — generated at deploy time from real canister IDs via the static-site recipe's presync hook and envsubst — plus exposing candid:service (interface), a getApiDoc query method (behavior), an optional OQL schema/execute data surface, and a /.well-known/ii-derivation-origin file (identity). Publishing that manifest opts the app into ICP MCP and is itself the operator's acceptance of the ICP MCP App Operator Terms, so confirm with the app's operator before deploying it. Use when making an app agent-ready or available through ICP MCP, for agent/service discovery, the well-known ic-architecture manifest, or generating that manifest at deploy time. Do NOT use for the sign-in flows that consume the derivation origin: use agent-web-identity for the agent/CLI web-identity link, or user-sign-in for adding II login to a frontend.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.3.0 with the @dfinity/static-site recipe; envsubst (gettext) for templating",
      "updated": "2026-11-19T14:38:29.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/service-discoverability/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/service-discoverability/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/service-discoverability.json",
        "source": "https://github.com/dfinity/icskills/blob/1ad5f3a56ba3b6ee8bf2372630c65d4776b75357/skills/service-discoverability/SKILL.md"
      }
    },
    {
      "name": "single-sign-in",
      "title": "Single Sign-In",
      "category": "Auth",
      "summary": "Sign in once across a suite of apps on sibling subdomains.",
      "keywords": [
        "single sign-in",
        "SSO",
        "shared session",
        "subdomains",
        "multiple apps",
        "reauth",
        "sign out everywhere",
        "session",
        "Internet Identity",
        "cookie"
      ],
      "description": "Let a user sign in once and be signed in across a whole suite of apps on sibling subdomains: opening a second app needs no second visit to Internet Identity, and signing out of one signs them out of all. Covers the shared record with CookieStateStorage, the /reauth route that silently acquires each app's own credential under transport: 'redirect' and prompt: 'none', the per-origin /.well-known/ii-auth-callbacks document, reading signed-in-elsewhere on load and offering it mid-session, and what ends the session. Use when a suite of apps under one domain should need a single sign-in, when moving between them asks the user to sign in again, or when /reauth bounces in a loop. Every app must already derive from one elected primary origin: load user-sign-in and settle that first. Do NOT use for a single app on one origin, which needs none of this, for apps on unrelated domains, which cannot share a cookie, or for staff signing in with their organization's identity provider (use organization-sign-in).",
      "license": "Apache-2.0",
      "compatibility": "@icp-sdk/auth >= 11.0.0",
      "updated": "2026-11-19T14:29:16.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/single-sign-in/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/single-sign-in/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/single-sign-in.json",
        "source": "https://github.com/dfinity/icskills/blob/028430018026b5358b98a7b908125edf34839cd8/skills/single-sign-in/SKILL.md"
      }
    },
    {
      "name": "smtp-gateway",
      "title": "SMTP Gateway (Inbound Email)",
      "category": "Integration",
      "summary": "Receive inbound email in a canister through the SMTP gateway.",
      "keywords": [
        "email",
        "receive email",
        "inbound mail",
        "SMTP",
        "mailbox",
        "MIME",
        "mail server",
        "inbox",
        "smtp_request"
      ],
      "description": "Receive email in an Internet Computer canister through the SMTP Gateway Protocol. Covers implementing smtp_request and smtp_request_validate, addressing (user@<canister-id>.icp0.io, custom domains, handing mail to another canister with /.well-known/ic-smtp-canister-id), how the gateway turns reply codes into SMTP (5xx bounces, everything else retries, 550 rejects one recipient), what actually arrives (raw headers, raw MIME body, a per-attempt message_id, no sender authentication), the ic-smtp-gateway-protocol Rust crate, and the optional chunked upload for messages over 2 MiB. Use when a canister must receive or process inbound email, when implementing the SMTP gateway Candid interface, or when mail to a canister bounces, is retried, or never arrives. Do NOT use for sending email from a canister (the gateway is inbound only; call an email API with https-outcalls) or for serving HTTP from a canister.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2; Rust examples: ic-cdk 0.20 with ic-smtp-gateway-protocol 0.1 (plus sha2 0.11 for chunked upload); Motoko examples: moc >= 1.11.0 with core >= 2.5.0",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/smtp-gateway/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/smtp-gateway/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/smtp-gateway.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/smtp-gateway/SKILL.md"
      }
    },
    {
      "name": "sns-launch",
      "title": "SNS DAO Launch",
      "category": "Governance",
      "summary": "Configure and launch an SNS DAO to decentralize your app.",
      "keywords": [
        "SNS",
        "DAO",
        "decentralize",
        "governance",
        "tokenomics",
        "token launch",
        "swap",
        "NNS proposal",
        "community ownership"
      ],
      "description": "Configure and launch an SNS DAO to decentralize a dapp. Covers token economics, governance parameters, testflight validation, NNS proposal submission, and decentralization swap. Use when launching an SNS, configuring tokenomics, or setting up DAO governance for a dapp. Do NOT use for NNS governance or general canister management.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2, dfx with sns extension",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/sns-launch/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/sns-launch/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/sns-launch.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/sns-launch/SKILL.md"
      }
    },
    {
      "name": "stable-memory",
      "title": "Stable Memory & Upgrades",
      "category": "Core",
      "summary": "Keep canister data across upgrades with stable memory and persistence.",
      "keywords": [
        "stable memory",
        "upgrades",
        "persistence",
        "data loss",
        "StableBTreeMap",
        "MemoryManager",
        "pre_upgrade",
        "post_upgrade",
        "store data",
        "storage",
        "database",
        "save data"
      ],
      "description": "Persist canister state across upgrades. Covers StableBTreeMap and MemoryManager in Rust, persistent actor in Motoko, and upgrade hook patterns. Use when dealing with canister upgrades, data persistence, data lost after upgrade, stable storage, StableBTreeMap, pre_upgrade traps, or heap vs stable memory. Do NOT use for inter-canister calls or access control — use multi-canister or canister-security instead.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2, moc >= 1.7.0 for the Motoko examples (dot notation)",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/stable-memory/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/stable-memory/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/stable-memory.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/stable-memory/SKILL.md"
      }
    },
    {
      "name": "static-site",
      "title": "Static Site (Certified Assets)",
      "category": "Frontend",
      "summary": "Host a frontend or static website on the IC with the certified-assets canister.",
      "keywords": [
        "frontend",
        "website",
        "hosting",
        "static site",
        "asset canister",
        "React",
        "Vite",
        "SPA",
        "routing",
        "_redirects",
        "_headers",
        "CSP",
        "deploy website",
        "HTML"
      ],
      "description": "Deploy a frontend or any static site to the IC with the @dfinity/static-site recipe (the certified-assets canister). Covers icp.yaml recipe config, SPA routing with _redirects, custom headers/CSP with _headers, clean URLs, access protection for private apps, custom domains, and building against canister IDs. This is the recommended way to host frontends and static files on the IC. Also the entry point for the legacy @dfinity/asset-canister recipe and .ic-assets.json5 (see the legacy reference) and for migrating an existing asset canister to certified-assets. Use when hosting a frontend, deploying static files, an asset canister, or setting up SPA routing on the IC. Do NOT use for canister-level HTTP code patterns or custom domain DNS setup — use custom-domains for DNS.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 1.0.0, Node.js >= 22",
      "updated": "2026-11-19T14:38:29.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/static-site/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/static-site/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/static-site.json",
        "source": "https://github.com/dfinity/icskills/blob/1ad5f3a56ba3b6ee8bf2372630c65d4776b75357/skills/static-site/SKILL.md"
      }
    },
    {
      "name": "threshold-signatures",
      "title": "Threshold Signatures (ECDSA, Schnorr, Ed25519)",
      "category": "Security",
      "summary": "Produce Ed25519, Schnorr and ECDSA signatures from a canister for transactions, tokens and attestations.",
      "keywords": [
        "tECDSA",
        "tSchnorr",
        "chain-key signatures",
        "sign_with_ecdsa",
        "sign_with_schnorr",
        "EdDSA",
        "secp256k1",
        "secp256r1",
        "P-256",
        "ES256",
        "BIP340",
        "Taproot",
        "Bitcoin address",
        "Ethereum address",
        "Solana address",
        "canister wallet",
        "JWT",
        "derivation path",
        "chain fusion"
      ],
      "description": "Sign from a canister with ICP threshold (chain-key) keys: Ed25519 and BIP340 Schnorr through sign_with_schnorr, and ECDSA on secp256k1 or secp256r1 (P-256) through sign_with_ecdsa. Explains how to pick the scheme the verifier needs and why Ed25519 is the default when the choice is free. Also covers key names and fees, the budget of about 10 signatures per second, derivation paths, public keys and offline derivation, and the formats that Bitcoin, Ethereum, Solana and JWTs expect, with Rust and Motoko code. Use when a canister must hold a key, derive an address or sign transactions, tokens or attestations, or when ecdsa_public_key, schnorr_public_key, sign_with_ecdsa or sign_with_schnorr fails. Do NOT use for BLS signatures or encryption (vetkeys), ckBTC/ckETH/ckSOL deposits and withdrawals (ckbtc, cketh, cksol) or EVM RPC calls (evm-rpc).",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2. Rust: ic-cdk 0.20 with ic-cdk-management-canister >= 0.3 (secp256r1 needs 0.3). Motoko: the ic mops package >= 5.0.0 (secp256r1 needs 5.0.0).",
      "updated": "2026-11-20T14:33:16.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/threshold-signatures/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/threshold-signatures/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/threshold-signatures.json",
        "source": "https://github.com/dfinity/icskills/blob/429a3cb161b95c71e2699358bad772a13ac196a0/skills/threshold-signatures/SKILL.md"
      }
    },
    {
      "name": "troubleshooting-motoko-migrations",
      "title": "Troubleshooting Motoko Migrations",
      "category": "Motoko",
      "summary": "Fix Motoko migration-chain errors the regular migration rules don't explain.",
      "keywords": [
        "Motoko",
        "migration error",
        "upgrade failed",
        "compatibility error",
        "frozen migration",
        "OldActor",
        "stable compatibility",
        "debugging",
        "troubleshooting"
      ],
      "description": "Deep reference for when the Motoko migration chain misbehaves — upgrade compatibility errors you cannot explain, migration files you cannot write, a first migration whose OldActor is non-empty, a project converted from legacy persistence, or a request to delete/remove the migrations directory or revert to inline (with migration = ...). Load only when the rules in migrating-motoko-actors do not explain what you are seeing.",
      "license": "Apache-2.0",
      "compatibility": "moc >= 1.15.0, core >= 2.5.0",
      "updated": "2026-11-26T16:28:56.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/troubleshooting-motoko-migrations/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/troubleshooting-motoko-migrations/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/troubleshooting-motoko-migrations.json",
        "source": "https://github.com/dfinity/icskills/blob/5d4851fbdd1506a8205b034cd17ee041f4581be6/skills/troubleshooting-motoko-migrations/SKILL.md"
      }
    },
    {
      "name": "user-attributes",
      "title": "User Attributes",
      "category": "Auth",
      "summary": "Get a signed-in user's verified name, email or organization in a canister.",
      "keywords": [
        "user profile",
        "email",
        "name",
        "attributes",
        "identity claims",
        "verified email",
        "Internet Identity",
        "allowlist",
        "user info",
        "KYC"
      ],
      "description": "Know a signed-in user's name, email or organization in a canister, not only their principal. Internet Identity signs an attribute bundle alongside the delegation, and the backend verifies the signer, the frontend origin and a nonce it issued itself before believing any of it. Use when a canister must know something about the caller beyond their principal: filling a profile, showing a name the user never typed into your app, contacting them, or gating access or an allowlist on an address the user provably controls; and when the backend rejects a bundle the frontend has just obtained. Covers the frontend request, scoping attributes to the account signed in with, and the identity-attributes library for Motoko and Rust. Assumes sign-in already works: load user-sign-in first. Do NOT use for the sign-in flow itself, for an email address the user typed in (that is ordinary app input, which II has not checked), or for an agent or CLI acting as a user (agent-web-identity).",
      "license": "Apache-2.0",
      "compatibility": "moc >= 1.6.0, ic-cdk >= 0.20.1",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/user-attributes/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/user-attributes/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/user-attributes.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/user-attributes/SKILL.md"
      }
    },
    {
      "name": "user-notifications",
      "title": "User Notifications",
      "category": "Integration",
      "summary": "Send push notifications to your app's users through Internet Identity.",
      "keywords": [
        "notifications",
        "push notifications",
        "web push",
        "alerts",
        "notify users",
        "messages",
        "reminders",
        "background notifications",
        "service worker",
        "PWA notifications",
        "home screen app",
        "turn off notifications on this device"
      ],
      "description": "Notify your app's users from your canister, on their devices and even while the app is closed. Internet Identity delivers each notification (web push): no push service, VAPID keys or device tokens in the app. Covers consent in the frontend (requestNotificationConsent, getNotificationConsentStatus, revokeNotificationConsent), the /.well-known/ii-notification-senders document, sending with the identity-notifications library from Motoko or Rust, delivering through the app's own service worker (subscribeToNotifications, fetchNotificationPayload), which an installed app (PWA) needs and a browser tab may use for its own presentation, and moving off the app's own web push. Use when an app must tell a user something while they are not looking, when adding notifications or a notifications toggle, or when nothing arrives, also in a Home Screen app. Assumes sign-in works: load user-sign-in first. Do NOT use for in-app notification UI, email, or reaching anyone who is not a signed-in user of this app.",
      "license": "Apache-2.0",
      "compatibility": "@icp-sdk/auth >= 11.1.0 (11.3.0 for the service worker path), moc >= 2.0.0",
      "updated": "2026-12-03T19:39:40.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/user-notifications/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/user-notifications/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/user-notifications.json",
        "source": "https://github.com/dfinity/icskills/blob/fc9c71679cb1ff83f028d9f7e2fb77381778e4c0/skills/user-notifications/SKILL.md"
      }
    },
    {
      "name": "user-sign-in",
      "title": "User Sign-In",
      "category": "Auth",
      "summary": "Add Internet Identity sign-in (passkeys, Google, Apple) to an app.",
      "keywords": [
        "login",
        "sign in",
        "authentication",
        "auth",
        "Internet Identity",
        "passkey",
        "Google login",
        "Apple login",
        "OpenID",
        "derivationOrigin",
        "@icp-sdk/auth",
        "II"
      ],
      "description": "Add Internet Identity sign-in to a frontend or canister: passkey and OpenID (Google, Apple, Microsoft) sign-in with @icp-sdk/auth, sending users to an organization's SSO with ssoDomain, the client lifecycle, and local development. Also covers the primary origin an app's principals are permanently tied to: electing it, setting derivationOrigin, the ii-alternative-origins and ii-derivation-origin documents, and the ii-app-metadata document that names the app on the sign-in screen. Use when adding sign-in, login, auth, passkeys or Internet Identity to an app, when an app gains a custom domain or a sibling app, or when the same user arrives as a different principal on two origins. For a verified email or name in the backend use user-attributes; to notify users use user-notifications; to set up an organization's own SSO use organization-sign-in. Do NOT use for wallet or ICRC signer flows (use wallet-integration) or for an agent or CLI signing in as a user (use agent-web-identity).",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.4, Node.js >= 22",
      "updated": "2026-12-03T19:39:40.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/user-sign-in/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/user-sign-in/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/user-sign-in.json",
        "source": "https://github.com/dfinity/icskills/blob/fc9c71679cb1ff83f028d9f7e2fb77381778e4c0/skills/user-sign-in/SKILL.md"
      }
    },
    {
      "name": "vetkeys",
      "title": "vetKeys",
      "category": "Security",
      "summary": "Build vetKeys cryptography: IBE, BLS signatures, timelock and key derivation.",
      "keywords": [
        "encryption",
        "cryptography",
        "identity-based encryption",
        "IBE",
        "BLS",
        "threshold signature",
        "timelock",
        "sealed bid",
        "key derivation",
        "vetKD",
        "randomness"
      ],
      "description": "Build vetKeys cryptography on the Internet Computer via the vetKD system API and the ic-vetkeys (Rust, Motoko) and @icp-sdk/vetkeys (frontend) libraries: identity-based encryption (IBE), threshold BLS signatures, timelock encryption, symmetric key derivation, and offline public-key derivation. Use when implementing IBE, encrypting to a principal, BLS signing, sealed-bid or timelock schemes, deriving encryption keys on-chain, transport keys, or calling vetkd_public_key / vetkd_derive_key. For access-controlled encrypted key-value storage (password managers, encrypted notes), use the encrypted-maps skill instead. Not for authentication — use user-sign-in.",
      "license": "Apache-2.0",
      "compatibility": "icp-cli >= 0.2.2",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/vetkeys/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/vetkeys/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/vetkeys.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/vetkeys/SKILL.md"
      }
    },
    {
      "name": "wallet-integration",
      "title": "Wallet Integration",
      "category": "DeFi",
      "summary": "Connect external wallets like OISY to an IC dapp via the ICRC signer standards.",
      "keywords": [
        "wallet",
        "OISY",
        "connect wallet",
        "signer",
        "ICRC-25",
        "ICRC-49",
        "transaction approval",
        "@icp-sdk/signer",
        "browser extension",
        "payments"
      ],
      "description": "Integrate an external wallet (signer) into an IC dapp with @icp-sdk/signer — the relying-party side of the ICRC signer standards. Covers picking a transport (popup via ICRC-29 / top-level redirect via ICRC-167 / browser extension via ICRC-94) then negotiating capabilities, the permission and account lifecycle, and executing canister calls the user approves through SignerAgent (ICRC-49). Uses OISY as the worked example but applies to any ICRC-25 signer. Do NOT use for Internet Identity login (use the user-sign-in skill) or for implementing a wallet yourself. Use when the developer mentions wallet integration or OISY or @icp-sdk/signer or approving a transaction in a wallet popup.",
      "license": "Apache-2.0",
      "compatibility": "Node.js >= 22, a browser (secure context: HTTPS, localhost, or 127.0.0.1)",
      "updated": "2026-11-17T18:01:03.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/wallet-integration/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/wallet-integration/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/wallet-integration.json",
        "source": "https://github.com/dfinity/icskills/blob/304021bf61428c7d7d3ee61543341b7d31be583a/skills/wallet-integration/SKILL.md"
      }
    },
    {
      "name": "writing-motoko",
      "title": "Writing Motoko",
      "category": "Motoko",
      "summary": "Write correct modern Motoko: syntax, mo:core, persistent actors and pitfalls.",
      "keywords": [
        "Motoko",
        "programming language",
        "syntax",
        "compiler errors",
        "mo:core",
        "standard library",
        "actor",
        "smart contract",
        "backend",
        "persistent actor",
        "types"
      ],
      "description": "Motoko language pitfalls, modern syntax, and architecture patterns for the Internet Computer. Covers persistent actors, stable types, mo:core standard library, dot notation, mixins, and common compilation errors. Use when writing Motoko canister code, fixing Motoko compiler errors, or generating Motoko actors. Do NOT use for deployment, icp.yaml, or CLI commands; for design review or audit of existing Motoko code, load reviewing-motoko instead.",
      "license": "Apache-2.0",
      "compatibility": "moc >= 1.16.0, core >= 2.6.0, mops >= 3.0.0",
      "updated": "2026-12-04T13:39:53.000Z",
      "urls": {
        "html": "https://skills.internetcomputer.org/skills/writing-motoko/",
        "markdown": "https://skills.internetcomputer.org/.well-known/agent-skills/writing-motoko/SKILL.md",
        "json": "https://skills.internetcomputer.org/api/skills/writing-motoko.json",
        "source": "https://github.com/dfinity/icskills/blob/3665bd38049e2b681de00809a387d0fe7b74d67a/skills/writing-motoko/SKILL.md"
      }
    }
  ]
}


