// cspell:words Syncer syncer
//! Command handlers for the `ask skills` subcommands.

use std::path::{Path, PathBuf};

use colored::Colorize;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Attribute, Cell, Table};

use crate::cli::{OutputFormat, SkillsArgs, SkillsCommands, SyncConflictStrategy, SyncInstallMode};
use crate::commands::{CliError, resolve_root};
use skills_core::artifacts::{ArtifactsEngine, ArtifactsOptions};
use skills_core::downloader::{ResourceDownloadReport, SkillDownloader};
use skills_core::error::SkillError;
use skills_core::installer::{
    InstallMode, InstallOptions, Installer, TargetEnvironment, UninstallOptions,
};
use skills_core::lint::SkillLinter;
use skills_core::models::{LintIssue, LintSeverity};
use skills_core::parser::SkillParser;
use skills_core::sync::{ConflictStrategy, SkillSyncer, SyncActionKind};

impl From<SyncInstallMode> for InstallMode {
    fn from(mode: SyncInstallMode) -> Self {
        match mode {
            SyncInstallMode::Auto => Self::Auto,
            SyncInstallMode::Symlink => Self::Symlink,
            SyncInstallMode::Copy => Self::Copy,
        }
    }
}

impl From<SyncConflictStrategy> for ConflictStrategy {
    fn from(strategy: SyncConflictStrategy) -> Self {
        match strategy {
            SyncConflictStrategy::LocalWins => Self::LocalWins,
            SyncConflictStrategy::RemoteWins => Self::RemoteWins,
            SyncConflictStrategy::PromptUser => Self::PromptUser,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SyncCommandOptions<'a> {
    target: Option<&'a str>,
    mode: SyncInstallMode,
    strategy: SyncConflictStrategy,
    prune_orphans: bool,
    repo_only: bool,
    dry_run: bool,
}

impl Default for SyncCommandOptions<'_> {
    fn default() -> Self {
        Self {
            target: None,
            mode: SyncInstallMode::Auto,
            strategy: SyncConflictStrategy::LocalWins,
            prune_orphans: true,
            repo_only: false,
            dry_run: false,
        }
    }
}

/// Dispatches catalog operations to skills-core domain engines.
pub async fn run(args: SkillsArgs, format: OutputFormat) -> Result<(), CliError> {
    if let Some(ref action) = args.action {
        return run_action(action, &args, format).await;
    }

    if let Some(ref cmd) = args.command {
        tracing::debug!(
            "Dispatching skills subcommand: {:?}, format: {:?}",
            cmd,
            format
        );

        match cmd {
            SkillsCommands::List { category, json } => {
                run_list(category.as_deref(), *json, format).await
            }
            SkillsCommands::Show { skill } => run_show(skill, format).await,
            SkillsCommands::Install { source, target } => {
                run_install(source, target.as_deref()).await
            }
            SkillsCommands::Uninstall { skill, target } => {
                run_uninstall(skill, target.as_deref()).await
            }
            SkillsCommands::Lint { path, fix } => run_lint(path.as_deref(), *fix, format).await,
            SkillsCommands::Sync {
                target,
                mode,
                strategy,
                prune_orphans,
                repo_only,
                dry_run,
            } => {
                run_sync(SyncCommandOptions {
                    target: target.as_deref(),
                    mode: *mode,
                    strategy: *strategy,
                    prune_orphans: *prune_orphans,
                    repo_only: *repo_only,
                    dry_run: *dry_run,
                })
                .await
            }
            SkillsCommands::Download { url } => run_download(url).await,
            SkillsCommands::DownloadResources {
                force,
                vendors_only,
                pending_ref,
            } => {
                run_download_resources(*force, *vendors_only, pending_ref.as_deref(), format).await
            }
            SkillsCommands::CleanResources => run_clean_resources().await,
        }
    } else {
        run_list(None, false, format).await
    }
}

async fn run_action(action: &str, args: &SkillsArgs, format: OutputFormat) -> Result<(), CliError> {
    if args.source.is_some() && !matches!(action, "install" | "uninstall")
        || args.target.is_some() && !matches!(action, "install" | "uninstall" | "sync")
        || args.dry_run && action != "sync"
    {
        return Err(CliError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "SOURCE requires install/uninstall; --target requires install/uninstall/sync; --dry-run requires sync",
        )));
    }
    match action {
        "list" => run_list(None, false, format).await,
        "show" => Err(CliError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Action 'show' requires a skill name argument; use 'ask skills show <name>' instead",
        ))),
        "install" | "uninstall" => run_bulk_action(action, args).await,
        "lint" => run_lint(None, false, format).await,
        "sync" => {
            run_sync(SyncCommandOptions {
                target: args.target.as_deref(),
                dry_run: args.dry_run,
                ..SyncCommandOptions::default()
            })
            .await
        }
        "download-resources" => run_download_resources(false, false, None, format).await,
        "clean-resources" => run_clean_resources().await,
        other => Err(CliError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("Unknown skills action: '{other}'"),
        ))),
    }
}

#[allow(tail_expr_drop_order)]
async fn run_bulk_action(action: &str, args: &SkillsArgs) -> Result<(), CliError> {
    let targets = resolve_sync_targets(args.target.as_deref());
    let installer = Installer::new();
    let mut failures = Vec::new();
    for target in targets {
        let sources = if let Some(source) = &args.source {
            vec![source.clone()]
        } else if action == "install" {
            let root = resolve_root()?;
            let catalog = if root.join("skills").is_dir() {
                root.join("skills")
            } else {
                root
            };
            let mut skills: Vec<_> = SkillSyncer::new(catalog)
                .discover_catalog_skills()
                .map_err(SkillError::from)?
                .into_values()
                .map(|path| path.to_string_lossy().into_owned())
                .collect();
            skills.sort();
            skills
        } else {
            let root = resolve_root()?;
            let mut names: Vec<_> = repository_skill_names(&root, false)?;
            names.extend(repository_skill_names(&root, true)?);
            names.sort();
            names.dedup();
            let registry = installer.read_registry(&target).map_err(SkillError::from)?;
            let target_dir = installer
                .resolve_target_dir(&target)
                .map_err(SkillError::from)?;
            names.retain(|name| {
                registry.get(name).is_some() || target_dir.join(name).symlink_metadata().is_ok()
            });
            names
        };
        for source in sources {
            let result = if action == "install" {
                run_install_target(&source, &target).await
            } else {
                run_uninstall_target(&source, &target).await
            };
            if let Err(error) = result {
                failures.push(format!("{}: {source}: {error}", target.display_name()));
            }
        }
    }
    if !failures.is_empty() {
        return Err(CliError::Io(std::io::Error::other(failures.join("\n"))));
    }
    Ok(())
}

fn repository_skill_names(root: &Path, archived: bool) -> Result<Vec<String>, CliError> {
    let catalog = if archived {
        root.join("skills-archive")
    } else if root.join("skills").is_dir() {
        root.join("skills")
    } else {
        root.to_path_buf()
    };
    if archived && !catalog.is_dir() {
        return Ok(Vec::new());
    }
    Ok(SkillSyncer::new(catalog)
        .discover_catalog_skills()
        .map_err(SkillError::from)?
        .into_keys()
        .collect())
}

#[allow(clippy::unused_async)]
async fn run_list(
    category: Option<&str>,
    json_flag: bool,
    format: OutputFormat,
) -> Result<(), CliError> {
    let root = resolve_root()?;
    let mut skills = SkillParser::discover_skills(&root)?;
    skills.sort_by(|a, b| a.dir_name.cmp(&b.dir_name));

    if let Some(cat) = category {
        skills.retain(|s| {
            s.category.as_str().eq_ignore_ascii_case(cat)
                || cat.eq_ignore_ascii_case("vendor") && s.vendor_source().is_some()
        });
    }

    if json_flag || format == OutputFormat::Json {
        let json = serde_json::to_string_pretty(&skills).map_err(|e| SkillError::Json {
            path: root.clone(),
            source: e,
        })?;
        println!("{json}");
    } else if format == OutputFormat::Yaml {
        let yaml = serde_yaml::to_string(&skills).map_err(|e| SkillError::yaml(&root, e))?;
        println!("{yaml}");
    } else if format == OutputFormat::Plain {
        for skill in &skills {
            println!(
                "{}\t{}\t{}\t{}",
                skill.dir_name,
                skill.category,
                skill.name(),
                skill.description()
            );
        }
    } else {
        let mut table = Table::new();
        table.load_style(UTF8_FULL.with_rounded_corners());
        table.set_header(vec![
            Cell::new("ID / Directory").add_attribute(Attribute::Bold),
            Cell::new("Name").add_attribute(Attribute::Bold),
            Cell::new("Category").add_attribute(Attribute::Bold),
            Cell::new("Tree").add_attribute(Attribute::Bold),
            Cell::new("Promoted").add_attribute(Attribute::Bold),
            Cell::new("Description").add_attribute(Attribute::Bold),
        ]);

        for skill in &skills {
            table.add_row(vec![
                Cell::new(&skill.dir_name),
                Cell::new(skill.name()),
                Cell::new(skill.category.as_str()),
                Cell::new(skill.tree.as_str()),
                Cell::new(if skill.promoted { "yes" } else { "no" }),
                Cell::new(skill.description()),
            ]);
        }
        println!("{table}");
    }

    Ok(())
}

#[allow(clippy::unused_async)]
async fn run_show(query: &str, format: OutputFormat) -> Result<(), CliError> {
    let root = resolve_root()?;
    let skills = SkillParser::discover_skills(&root)?;
    let skill = skills
        .into_iter()
        .find(|s| {
            s.dir_name.eq_ignore_ascii_case(query)
                || s.name().eq_ignore_ascii_case(query)
                || s.path.to_string_lossy().contains(query)
        })
        .ok_or_else(|| SkillError::NotFound {
            query: query.to_string(),
        })?;

    if format == OutputFormat::Json {
        let json = serde_json::to_string_pretty(&skill).map_err(|e| SkillError::Json {
            path: root.clone(),
            source: e,
        })?;
        println!("{json}");
    } else if format == OutputFormat::Yaml {
        let yaml = serde_yaml::to_string(&skill).map_err(|e| SkillError::yaml(&root, e))?;
        println!("{yaml}");
    } else {
        println!("Name:        {}", skill.name());
        println!("Identifier:  {}", skill.dir_name);
        println!("Category:    {}", skill.category.as_str());
        println!("Origin Tree: {}", skill.tree.as_str());
        println!("Promoted:    {}", if skill.promoted { "yes" } else { "no" });
        println!("Description: {}", skill.description());
        println!();
        println!(
            "Context:     {}",
            skill.frontmatter.context.as_deref().unwrap_or("inline")
        );
        println!(
            "Target Agent:{}",
            skill.frontmatter.agent.as_deref().unwrap_or("none")
        );
        println!(
            "User Invoked:{}",
            if skill.is_user_invoked() { "yes" } else { "no" }
        );
        println!(
            "Argument Hint:{}",
            skill.frontmatter.argument_hint.as_deref().unwrap_or("none")
        );
        println!();
        println!("Resources ({}):", skill.resources.len());
        for res in &skill.resources {
            println!("  - {} ({:?})", res.relative_path.display(), res.kind);
        }
        println!();
        println!("--- Content ---");
        println!("{}", skill.content);
    }

    Ok(())
}

fn resolve_target_environment(target: Option<&str>) -> TargetEnvironment {
    match target {
        None | Some("agents" | "codex" | "opencode" | "goose" | "grok") => {
            TargetEnvironment::Agents {
                workspace_root: None,
            }
        }
        Some("claude" | "claude-code" | "claude-desktop") => TargetEnvironment::ClaudeCode,
        Some("cursor") => TargetEnvironment::Cursor,
        Some("antigravity" | "antigravity-cli" | "agy") => TargetEnvironment::AntigravityCli,
        Some("antigravity-acp" | "antigravity-ide") => TargetEnvironment::AntigravityAcp,
        Some(custom) => TargetEnvironment::Custom(PathBuf::from(custom)),
    }
}

#[allow(clippy::unused_async)]
async fn run_install(source: &str, target: Option<&str>) -> Result<(), CliError> {
    run_install_target(source, &resolve_target_environment(target)).await
}

#[allow(clippy::unused_async)]
async fn run_install_target(source: &str, target_env: &TargetEnvironment) -> Result<(), CliError> {
    let root = resolve_root()?;
    let source_path = if Path::new(source).is_dir() || Path::new(source).components().count() > 1 {
        PathBuf::from(source)
    } else {
        let skills = SkillParser::discover_skills(&root)?;
        let skill = skills
            .into_iter()
            .find(|s| {
                s.dir_name.eq_ignore_ascii_case(source) || s.name().eq_ignore_ascii_case(source)
            })
            .ok_or_else(|| SkillError::NotFound {
                query: source.to_string(),
            })?;
        root.join(skill.path.parent().unwrap_or_else(|| Path::new("")))
    };

    let options = InstallOptions {
        force: true,
        create_backup: true,
        ..Default::default()
    };
    let result = Installer::new()
        .install(&source_path, target_env, &options)
        .map_err(SkillError::from)?;

    println!(
        "Successfully installed skill '{}' (version {}) into {} via {:?}",
        result.skill.name,
        result.skill.version,
        target_env.display_name(),
        result.installed_mode
    );

    Ok(())
}

#[allow(clippy::unused_async)]
async fn run_uninstall(skill: &str, target: Option<&str>) -> Result<(), CliError> {
    run_uninstall_target(skill, &resolve_target_environment(target)).await
}

#[allow(clippy::unused_async)]
async fn run_uninstall_target(skill: &str, target_env: &TargetEnvironment) -> Result<(), CliError> {
    let options = UninstallOptions::default();
    let result = Installer::new()
        .uninstall(skill, target_env, &options)
        .map_err(SkillError::from)?;

    println!(
        "Successfully uninstalled skill '{}' from {}",
        result.skill_id,
        target_env.display_name()
    );

    Ok(())
}

fn is_exempt_lint_fix_dir(path: &Path) -> bool {
    let name = path.file_name().and_then(|s| s.to_str());
    let parent = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str());
    matches!(
        (parent, name),
        (Some("resources"), Some("auto")) | (Some("skills"), Some("vendor"))
    )
}

fn collect_markdown_files(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_file() {
        if path.extension().and_then(|s| s.to_str()) == Some("md") {
            files.push(path.to_path_buf());
        }
    } else if path.is_dir()
        && !is_exempt_lint_fix_dir(path)
        && let Ok(entries) = std::fs::read_dir(path)
    {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_dir() {
                if is_exempt_lint_fix_dir(&entry_path) {
                    continue;
                }
                collect_markdown_files(&entry_path, files);
            } else if entry_path.extension().and_then(|s| s.to_str()) == Some("md") {
                files.push(entry_path);
            }
        }
    }
}

fn should_print_fix_banner(files_modified: usize, format: OutputFormat) -> bool {
    files_modified > 0 && !matches!(format, OutputFormat::Json | OutputFormat::Yaml)
}

fn serialize_lint_issues_yaml(root: &Path, issues: &[LintIssue]) -> Result<String, SkillError> {
    serde_yaml::to_string(issues).map_err(|e| SkillError::yaml(root, e))
}

#[allow(clippy::unused_async)]
async fn run_lint(path: Option<&Path>, fix: bool, format: OutputFormat) -> Result<(), CliError> {
    let root = resolve_root()?;
    let target = match path {
        Some(p) => p.to_path_buf(),
        None => root.clone(),
    };

    if fix {
        let files_to_scan = if target.is_file() {
            vec![target.clone()]
        } else {
            let scan_dir = if path.is_none() && root.join("skills").is_dir() {
                root.join("skills")
            } else {
                target.clone()
            };
            let mut files = Vec::new();
            collect_markdown_files(&scan_dir, &mut files);
            files
        };

        let mut total_fixes = 0;
        let mut files_modified = 0;

        for file in files_to_scan {
            if let Ok(content) = std::fs::read_to_string(&file)
                && content.contains('\u{2014}')
            {
                let count = content.matches('\u{2014}').count();
                let sanitized = content.replace('\u{2014}', "-");
                if std::fs::write(&file, sanitized).is_ok() {
                    total_fixes += count;
                    files_modified += 1;
                }
            }
        }

        if should_print_fix_banner(files_modified, format) {
            println!("Fixed {total_fixes} issue(s) across {files_modified} file(s).");
        }
    }

    let linter = SkillLinter::new();
    let report = if target.is_file() {
        linter.lint_file(&target)?
    } else {
        linter.lint_repository(&target)?
    };

    if format == OutputFormat::Json {
        let json = serde_json::to_string_pretty(&report.issues).map_err(|e| SkillError::Json {
            path: root.clone(),
            source: e,
        })?;
        println!("{json}");
    } else if format == OutputFormat::Yaml {
        let yaml = serialize_lint_issues_yaml(&root, &report.issues)?;
        println!("{yaml}");
    } else {
        for issue in &report.issues {
            let tag = match issue.severity {
                LintSeverity::Error => "[ERROR]".red().bold(),
                LintSeverity::Warning => "[WARN]".yellow().bold(),
            };
            println!(
                "{} {}:{}:{} - [{}] {}",
                tag,
                issue.file.display(),
                issue.line.unwrap_or(1),
                issue.column.unwrap_or(1),
                issue.rule,
                issue.message
            );
        }
        println!(
            "Found {} error(s) and {} warning(s).",
            report.error_count(),
            report.warning_count()
        );
    }

    if report.has_errors() {
        return Err(SkillError::Lint {
            count: report.error_count(),
            details: format!("Found {} lint error(s)", report.error_count()),
        }
        .into());
    }

    Ok(())
}

fn is_linked_git_worktree(root: &Path) -> bool {
    root.join(".git").is_file()
}

/// Resolves the targets for bulk and sync operations.
///
/// Without an explicit target, only standard targets whose agent tool is
/// present on this machine are used, so sync never creates configuration
/// directories for tools that are not installed.
fn resolve_sync_targets(target: Option<&str>) -> Vec<TargetEnvironment> {
    target.map_or_else(
        || {
            for skipped in TargetEnvironment::all_standard()
                .iter()
                .filter(|standard| !standard.is_detected(None))
            {
                println!(
                    "Skipping {}: tool not detected on this machine.",
                    skipped.display_name()
                );
            }
            TargetEnvironment::detected_standard(None)
        },
        |t| vec![resolve_target_environment(Some(t))],
    )
}

/// Removes this repository's links from directories earlier releases installed into.
fn prune_legacy_targets(root: &Path, dry_run: bool) {
    for dir in TargetEnvironment::legacy_skills_dirs(None) {
        match skills_core::sync::prune_legacy_target_dir(&dir, root, dry_run) {
            Ok(0) => {}
            Ok(count) => println!(
                "  [Delete] {count} stale link(s) in legacy directory {} (no agent reads it)",
                dir.display()
            ),
            Err(error) => eprintln!(
                "Warning: could not clean legacy directory {}: {error}",
                dir.display()
            ),
        }
    }
}

fn should_sync_repo_only(dry_run: bool, repo_only_flag: bool, root: &Path) -> bool {
    !dry_run
        && (repo_only_flag
            || std::env::var("SKILLS_REPO_ONLY").is_ok()
            || std::env::var("PRE_COMMIT").is_ok()
            || std::env::var("CI").is_ok()
            || is_linked_git_worktree(root))
}

fn build_skill_syncer(
    root: &Path,
    catalog_dir: PathBuf,
    options: SyncCommandOptions<'_>,
) -> SkillSyncer {
    SkillSyncer::new(catalog_dir)
        .with_targets(resolve_sync_targets(options.target))
        .with_mode(options.mode.into())
        .with_conflict_strategy(options.strategy.into())
        .with_prune_orphans(options.prune_orphans)
        .with_prune_source(root.join("skills-archive"))
        .with_dry_run(options.dry_run)
}

#[allow(clippy::unused_async)]
async fn run_sync(options: SyncCommandOptions<'_>) -> Result<(), CliError> {
    let root = resolve_root()?;
    let catalog_dir = if root.join("skills").is_dir() {
        root.join("skills")
    } else {
        root.clone()
    };
    let repo_only = should_sync_repo_only(options.dry_run, options.repo_only, &root);

    if repo_only {
        println!("Repository-only sync active: skipping machine target synchronization.");
    } else {
        let syncer = build_skill_syncer(&root, catalog_dir, options);

        let plan = syncer.create_plan().map_err(SkillError::from)?;

        println!("Synchronization Plan (actions: {}):", plan.actions.len());
        println!(
            "Repository is authoritative: {} conflicting target(s) will be replaced with backups.",
            plan.conflicts().count()
        );
        for action in &plan.actions {
            println!(
                "  [{}] {} for {}: {}",
                if action.kind == SyncActionKind::Conflict {
                    "Replace".to_string()
                } else {
                    format!("{:?}", action.kind)
                },
                action.skill_id,
                action.target_env.display_name(),
                action.reason
            );
        }

        if options.target.is_none() {
            prune_legacy_targets(&root, options.dry_run);
        }

        let summary = syncer.execute_plan(&plan).map_err(SkillError::from)?;

        println!(
            "Sync complete (dry_run: {}): {} installed, {} updated, {} deleted, {} up-to-date.",
            summary.dry_run, summary.installed, summary.updated, summary.deleted, summary.no_ops
        );
    }

    let artifacts = if options.dry_run {
        None
    } else {
        Some(ArtifactsEngine::from_env(&root).generate_all()?)
    };

    if let Some(art) = artifacts {
        let mut repo_files = 0;
        if art.readme_updated {
            repo_files += 1;
        }
        if art.agents_updated {
            repo_files += 1;
        }
        if art.skills_sh_updated {
            repo_files += 1;
        }
        let dashboard_pages = if art.dashboard_generated {
            art.live_skills_count + art.archived_skills_count
        } else {
            0
        };
        println!(
            "Artifacts synchronized: {repo_files} repository files updated, {dashboard_pages} dashboard pages generated."
        );
    }

    Ok(())
}

async fn run_download(url: &str) -> Result<(), CliError> {
    let content = SkillDownloader::new().fetch_url(url).await?;
    let root = resolve_root()?;
    let cache_dir = root.join(".cache").join("skills");
    std::fs::create_dir_all(&cache_dir)?;

    let filename = SkillDownloader::smart_slugify(url, None);
    let destination = cache_dir.join(&filename);
    std::fs::write(&destination, &content)?;

    println!("Cached remote skill to {}", destination.display());
    println!("{content}");
    Ok(())
}

async fn run_download_resources(
    _force: bool,
    vendors_only: bool,
    pending_ref: Option<&str>,
    format: OutputFormat,
) -> Result<(), CliError> {
    let root = resolve_root()?;
    let vendor_root = root.clone();
    let pending = pending_ref.map(str::to_string);
    let report = tokio::task::spawn_blocking(move || {
        skills_core::vendors::update_vendors(&vendor_root, pending.as_deref())
    })
    .await
    .map_err(|e| SkillError::validation(&root, e.to_string()))??;
    let skills = SkillParser::discover_skills(&root)?;
    let resources = if vendors_only {
        ResourceDownloadReport::default()
    } else {
        SkillDownloader::new().download_all_resources(&skills).await
    };
    ArtifactsEngine::with_options(
        &root,
        ArtifactsOptions {
            no_stage: std::env::var("SKILLS_NO_STAGE").is_ok(),
            ..Default::default()
        },
    )
    .generate_all()?;
    if format == OutputFormat::Json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(SkillError::GeneralJson)?
        );
    } else {
        println!("## Vendor skill updates\n");
        for (id, snapshot) in &report.fetched {
            let commit = &snapshot.commit;
            if snapshot.repository.starts_with("https://github.com/") {
                let repository = snapshot.repository.trim_end_matches(".git");
                println!("- Refreshed **{id}** at [{commit}]({repository}/commit/{commit}).");
            } else {
                println!("- Refreshed **{id}** at `{commit}`.");
            }
        }
        for id in &report.removed {
            println!("- Removed undeclared source **{id}**.");
        }
        for (id, error) in &report.skipped {
            println!("- Skipped **{id}**: {}", error.replace(['\n', '\r'], " "));
        }
        for id in &report.retained_pending {
            println!("- Preserved **{id}** from the existing update PR.");
        }
        if !vendors_only {
            println!("\n## Documentation resources\n");
            println!(
                "Downloaded {} files across {} skills.",
                resources.file_count(),
                resources.files.len()
            );
            for (skill, error) in &resources.failed {
                println!(
                    "- Kept the previous files for **{skill}**: {}",
                    error.replace(['\n', '\r'], " ")
                );
            }
        }
    }
    Ok(())
}

#[allow(clippy::unused_async)]
async fn run_clean_resources() -> Result<(), CliError> {
    let root = resolve_root()?;
    let skills = SkillParser::discover_skills(&root)?;
    let count = SkillDownloader::new().clean_all_resources(&skills)?;
    println!("Cleaned auto resources across {count} skill directories.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_serialize_lint_issues_yaml_empty() {
        let yaml = serialize_lint_issues_yaml(Path::new("."), &[]).unwrap();
        let parsed: Vec<LintIssue> = serde_yaml::from_str(&yaml).unwrap();
        assert!(parsed.is_empty());
        assert_eq!(yaml.trim(), "[]");
    }

    #[test]
    fn test_serialize_lint_issues_yaml_round_trip() {
        let issues = vec![
            LintIssue::builder()
                .file("skills/tooling/demo/SKILL.md")
                .line(Some(4))
                .column(Some(12))
                .rule("no-em-dashes")
                .message("Contains prohibited punctuation.")
                .severity(LintSeverity::Error)
                .build(),
            LintIssue::builder()
                .file("skills/custom/demo/SKILL.md")
                .rule("valid-category")
                .message("Unrecognized or custom skill category 'custom'")
                .severity(LintSeverity::Warning)
                .build(),
        ];

        let yaml = serialize_lint_issues_yaml(Path::new("."), &issues).unwrap();
        let round_trip: Vec<LintIssue> = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(round_trip, issues);
    }

    #[test]
    fn test_should_print_fix_banner_excludes_json_and_yaml() {
        assert!(!should_print_fix_banner(0, OutputFormat::Plain));
        assert!(!should_print_fix_banner(0, OutputFormat::Table));
        assert!(!should_print_fix_banner(0, OutputFormat::Json));
        assert!(!should_print_fix_banner(0, OutputFormat::Yaml));

        assert!(should_print_fix_banner(2, OutputFormat::Plain));
        assert!(should_print_fix_banner(2, OutputFormat::Table));
        assert!(!should_print_fix_banner(2, OutputFormat::Json));
        assert!(!should_print_fix_banner(2, OutputFormat::Yaml));
    }

    #[test]
    fn test_sync_enum_conversions() {
        assert_eq!(InstallMode::from(SyncInstallMode::Auto), InstallMode::Auto);
        assert_eq!(
            InstallMode::from(SyncInstallMode::Symlink),
            InstallMode::Symlink
        );
        assert_eq!(InstallMode::from(SyncInstallMode::Copy), InstallMode::Copy);

        assert_eq!(
            ConflictStrategy::from(SyncConflictStrategy::LocalWins),
            ConflictStrategy::LocalWins
        );
        assert_eq!(
            ConflictStrategy::from(SyncConflictStrategy::RemoteWins),
            ConflictStrategy::RemoteWins
        );
        assert_eq!(
            ConflictStrategy::from(SyncConflictStrategy::PromptUser),
            ConflictStrategy::PromptUser
        );
    }

    #[test]
    fn test_resolve_sync_targets_default_and_single() {
        assert_eq!(
            resolve_sync_targets(None),
            TargetEnvironment::detected_standard(None)
        );
        assert_eq!(
            resolve_sync_targets(Some("cursor")),
            vec![TargetEnvironment::Cursor]
        );
    }

    #[test]
    fn test_build_skill_syncer_applies_options() {
        let root = Path::new("/tmp/repo-root");
        let catalog_dir = root.join("skills");
        let options = SyncCommandOptions {
            target: Some("claude"),
            mode: SyncInstallMode::Copy,
            strategy: SyncConflictStrategy::RemoteWins,
            prune_orphans: false,
            repo_only: false,
            dry_run: true,
        };

        let syncer = build_skill_syncer(root, catalog_dir.clone(), options);
        assert_eq!(syncer.catalog_dir, catalog_dir);
        assert_eq!(syncer.targets, vec![TargetEnvironment::ClaudeCode]);
        assert_eq!(syncer.mode, InstallMode::Copy);
        assert_eq!(syncer.conflict_strategy, ConflictStrategy::RemoteWins);
        assert!(!syncer.prune_orphans);
        assert_eq!(syncer.prune_sources, vec![root.join("skills-archive")]);
        assert!(syncer.dry_run);
    }

    #[test]
    fn test_should_sync_repo_only_respects_flag_and_dry_run() {
        let temp = tempdir().unwrap();
        assert!(should_sync_repo_only(false, true, temp.path()));
        assert!(!should_sync_repo_only(true, true, temp.path()));
    }

    #[tokio::test]
    async fn test_run_action_rejects_invalid_target_and_source_combinations() {
        let list_with_target = SkillsArgs {
            action: Some("list".to_string()),
            source: None,
            target: Some("cursor".to_string()),
            dry_run: false,
            command: None,
        };
        let err = run_action("list", &list_with_target, OutputFormat::Plain)
            .await
            .unwrap_err();
        match err {
            CliError::Io(io_err) => {
                assert_eq!(io_err.kind(), std::io::ErrorKind::InvalidInput);
            }
            other => panic!("Expected InvalidInput Io error, got {other:?}"),
        }

        let sync_with_source = SkillsArgs {
            action: Some("sync".to_string()),
            source: Some("some-skill".to_string()),
            target: None,
            dry_run: false,
            command: None,
        };
        let err = run_action("sync", &sync_with_source, OutputFormat::Plain)
            .await
            .unwrap_err();
        match err {
            CliError::Io(io_err) => {
                assert_eq!(io_err.kind(), std::io::ErrorKind::InvalidInput);
            }
            other => panic!("Expected InvalidInput Io error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_run_lint_yaml_format_and_fix() {
        let temp = tempdir().unwrap();

        let valid_dir = temp.path().join("skills/in-progress/valid-skill");
        std::fs::create_dir_all(&valid_dir).unwrap();
        let valid_file = valid_dir.join("SKILL.md");
        std::fs::write(
            &valid_file,
            "---\nname: valid-skill\ndescription: A valid skill description\n---\n# Valid Skill\n",
        )
        .unwrap();

        run_lint(Some(&valid_file), false, OutputFormat::Yaml)
            .await
            .unwrap();

        let invalid_dir = temp.path().join("skills/in-progress/invalid-skill");
        std::fs::create_dir_all(&invalid_dir).unwrap();
        let invalid_file = invalid_dir.join("SKILL.md");
        std::fs::write(
            &invalid_file,
            "---\ndescription: Missing name field\n---\n# Invalid Skill\n",
        )
        .unwrap();

        let err = run_lint(Some(&invalid_file), false, OutputFormat::Yaml)
            .await
            .unwrap_err();
        assert!(matches!(err, CliError::Skill(SkillError::Lint { .. })));

        let fixable_dir = temp.path().join("skills/in-progress/fixable-skill");
        std::fs::create_dir_all(&fixable_dir).unwrap();
        let fixable_file = fixable_dir.join("SKILL.md");
        std::fs::write(
            &fixable_file,
            "---\nname: fixable-skill\ndescription: A valid skill description\n---\n# Content \u{2014} with em dash\n",
        )
        .unwrap();

        run_lint(Some(&fixable_file), true, OutputFormat::Yaml)
            .await
            .unwrap();

        let sanitized = std::fs::read_to_string(&fixable_file).unwrap();
        assert!(!sanitized.contains('\u{2014}'));
        assert!(sanitized.contains("# Content - with em dash"));
    }

    #[test]
    fn test_collect_markdown_files_skips_auto_resources_and_vendor() {
        let temp = tempdir().unwrap();
        let skill_dir = temp.path().join("skills/tooling/demo");
        let auto_dir = skill_dir.join("resources/auto");
        let manual_dir = skill_dir.join("resources/manual");
        let vendor_dir = temp.path().join("skills/vendor/upstream/demo");

        std::fs::create_dir_all(&auto_dir).unwrap();
        std::fs::create_dir_all(&manual_dir).unwrap();
        std::fs::create_dir_all(&vendor_dir).unwrap();

        let skill_md = skill_dir.join("SKILL.md");
        let manual_md = manual_dir.join("notes.md");
        let auto_md = auto_dir.join("third-party.md");
        let vendor_md = vendor_dir.join("SKILL.md");

        std::fs::write(&skill_md, "# Skill\n").unwrap();
        std::fs::write(&manual_md, "# Manual\n").unwrap();
        std::fs::write(&auto_md, "# Auto \u{2014} third party\n").unwrap();
        std::fs::write(&vendor_md, "# Vendor \u{2014} upstream\n").unwrap();

        let mut files = Vec::new();
        collect_markdown_files(&temp.path().join("skills"), &mut files);

        assert!(files.contains(&skill_md));
        assert!(files.contains(&manual_md));
        assert!(!files.contains(&auto_md));
        assert!(!files.contains(&vendor_md));
    }
}
