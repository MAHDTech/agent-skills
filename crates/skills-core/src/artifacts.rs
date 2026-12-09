#![allow(
    clippy::too_many_lines,
    clippy::format_push_string,
    clippy::case_sensitive_file_extension_comparisons,
    clippy::unnecessary_debug_formatting,
    clippy::manual_strip,
    clippy::struct_excessive_bools,
    clippy::items_after_statements
)]

//! Generated-artifact synchronization engine and markdown transformation primitives.
//!
//! Synchronizes repository-level manifests (`agents/AGENTS.md`, `README.md`,
//! `skills.sh.json`), `dashboard/static/.well-known/` discovery manifests, and the Zola
//! documentation dashboard content tree including live categories, sibling reference
//! pages, resources, and archived skills.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::downloader::SkillDownloader;
use crate::error::{Result, SkillError};
use crate::models::{
    SKILLS_DISCOVERY_SCHEMA_V0_2_0, Skill, SkillCategory, SkillGrouping, SkillTree,
    SkillsDiscoveryEntry, SkillsDiscoveryIndex, SkillsManifest,
};
use crate::parser::SkillParser;

/// Repository-relative directory holding tracked `.well-known` discovery manifests.
pub const WELL_KNOWN_STATIC_DIR: &str = "dashboard/static/.well-known";
/// Site-relative directory for RFC v0.2.0 discovery manifests and skill files.
pub const WELL_KNOWN_AGENT_SKILLS_DIR: &str = ".well-known/agent-skills";
/// Site-relative directory for RFC v0.1.0 compatibility discovery manifests and skill files.
pub const WELL_KNOWN_SKILLS_DIR: &str = ".well-known/skills";
/// Canonical skill markdown filename exposed under `.well-known`.
pub const DISCOVERY_SKILL_FILE: &str = "SKILL.md";

/// Selects custom promoted live skills eligible for public discovery, sorted by skill name.
#[must_use]
pub fn select_discovery_skills(skills: &[Skill]) -> Vec<&Skill> {
    let mut selected: Vec<&Skill> = skills
        .iter()
        .filter(|skill| {
            skill.tree == SkillTree::Live
                && skill.promoted
                && skill.vendor_source().is_none()
                && is_discovery_safe_name(skill.name())
        })
        .collect();
    selected.sort_by(|a, b| a.name().cmp(b.name()).then_with(|| a.path.cmp(&b.path)));
    selected
}

fn is_discovery_safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Options controlling artifact synchronization behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactsOptions {
    /// Skip generating Zola dashboard content.
    pub skip_dashboard: bool,
    /// Restrict sync to repository artifacts only.
    pub repo_only: bool,
    /// Do not stage modified files in git.
    pub no_stage: bool,
    /// Filter to a single category name.
    pub category_filter: Option<String>,
    /// Filter to a single skill name or "category/name".
    pub skill_filter: Option<String>,
    /// GitHub repository source identifier (default: "MAHDTech/agent-skills").
    pub github_source: String,
    /// Git default branch for web links (default: "main").
    pub git_branch: String,
    /// Optional staging output root directory (defaults to `workspace_root` when `None`).
    pub output_root: Option<PathBuf>,
}

impl Default for ArtifactsOptions {
    fn default() -> Self {
        Self {
            skip_dashboard: false,
            repo_only: false,
            no_stage: false,
            category_filter: None,
            skill_filter: None,
            github_source: "MAHDTech/agent-skills".to_string(),
            git_branch: "main".to_string(),
            output_root: None,
        }
    }
}

/// Summary report returned after artifact synchronization.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ArtifactsSummary {
    pub agents_updated: bool,
    pub readme_updated: bool,
    pub skills_sh_updated: bool,
    pub dashboard_generated: bool,
    pub discovery_index_updated: bool,
    pub staged_files: Vec<PathBuf>,
    pub live_skills_count: usize,
    pub archived_skills_count: usize,
}

/// Orchestrator for repository artifact generation.
#[derive(Debug, Clone)]
pub struct ArtifactsEngine {
    workspace_root: PathBuf,
    options: ArtifactsOptions,
}

/// Backward-compatible alias for the artifacts orchestrator.
pub type ArtifactsGenerator = ArtifactsEngine;

impl ArtifactsEngine {
    /// Creates a new engine instance with default options.
    #[must_use]
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        Self::with_options(workspace_root, ArtifactsOptions::default())
    }

    /// Creates a new engine instance with explicit options.
    #[must_use]
    pub fn with_options(workspace_root: impl Into<PathBuf>, options: ArtifactsOptions) -> Self {
        Self {
            workspace_root: workspace_root.into(),
            options,
        }
    }

    /// Creates a new engine instance with options derived from environment variables.
    #[must_use]
    pub fn from_env(workspace_root: impl Into<PathBuf>) -> Self {
        let mut options = ArtifactsOptions::default();
        if std::env::var("SKILLS_SKIP_DASHBOARD").is_ok() {
            options.skip_dashboard = true;
        }
        if std::env::var("SKILLS_REPO_ONLY").is_ok()
            || std::env::var("PRE_COMMIT").is_ok()
            || std::env::var("CI").is_ok()
        {
            options.repo_only = true;
        }
        if std::env::var("SKILLS_NO_STAGE").is_ok() {
            options.no_stage = true;
        }
        Self::with_options(workspace_root, options)
    }

    /// Returns a reference to the active options.
    #[must_use]
    pub fn options(&self) -> &ArtifactsOptions {
        &self.options
    }

    /// Returns a reference to the workspace root path.
    #[must_use]
    pub fn workspace_root(&self) -> &Path {
        &self.workspace_root
    }

    /// Returns a reference to the target output root path (defaults to `workspace_root`).
    #[must_use]
    pub fn output_root(&self) -> &Path {
        self.options
            .output_root
            .as_deref()
            .unwrap_or(&self.workspace_root)
    }

    /// Runs all artifact generation tasks and git staging.
    pub fn generate_all(&self) -> Result<ArtifactsSummary> {
        let all_skills = SkillParser::discover_skills(&self.workspace_root)?;
        let mut live_skills = Vec::new();
        let mut archived_skills = Vec::new();

        for skill in all_skills {
            if skill.tree == SkillTree::Archive {
                archived_skills.push(skill);
            } else {
                live_skills.push(skill);
            }
        }

        let mut summary = ArtifactsSummary {
            live_skills_count: live_skills.len(),
            archived_skills_count: archived_skills.len(),
            ..Default::default()
        };

        let output_root = self.output_root();
        let mut files_to_stage = Vec::new();

        if self.generate_agents_md(&live_skills)? {
            summary.agents_updated = true;
            files_to_stage.push(output_root.join("agents").join("AGENTS.md"));
        }

        if self.generate_readme(&live_skills)? {
            summary.readme_updated = true;
            files_to_stage.push(output_root.join("README.md"));
        }

        if self.generate_skills_sh_json(&live_skills)? {
            summary.skills_sh_updated = true;
            files_to_stage.push(output_root.join("skills.sh.json"));
        }

        if !self.options.skip_dashboard
            && !self.options.repo_only
            && self.generate_dashboard_content(&live_skills, &archived_skills)?
        {
            summary.dashboard_generated = true;
            let dashboard_dir = output_root.join("dashboard").join("content").join("skills");
            files_to_stage.push(dashboard_dir);
        }

        if self.generate_discovery_index(&live_skills)? {
            summary.discovery_index_updated = true;
            files_to_stage.push(output_root.join(WELL_KNOWN_STATIC_DIR));
        }

        if !self.options.no_stage && self.options.output_root.is_none() {
            summary.staged_files = self.stage_files(&files_to_stage)?;
        }

        Ok(summary)
    }

    /// Generates `agents/AGENTS.md` index.
    pub fn generate_agents_md(&self, live_skills: &[Skill]) -> Result<bool> {
        if self.options.category_filter.is_some() || self.options.skill_filter.is_some() {
            return Ok(false);
        }

        let source_agents_file = self.workspace_root.join("agents").join("AGENTS.md");
        let out_agents_file = self.output_root().join("agents").join("AGENTS.md");
        let frontmatter = if source_agents_file.is_file() {
            let existing = fs::read_to_string(&source_agents_file)
                .map_err(|e| SkillError::io(&source_agents_file, e))?;
            let normalized = normalize_crlf(&existing);
            extract_yaml_frontmatter(&normalized)
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };

        let mut body = String::from("\n# Available Skills\n");
        let mut vendor_heading = false;
        for category in &catalog_categories(live_skills) {
            let mut matching: Vec<&Skill> = live_skills
                .iter()
                .filter(|s| s.tree == SkillTree::Live && s.promoted && s.category == *category)
                .collect();

            if matching.is_empty() {
                continue;
            }

            matching.sort_by(|a, b| a.dir_name.cmp(&b.dir_name));

            let heading = if category.as_str().starts_with("vendor/") {
                if !vendor_heading {
                    body.push_str("\n## Vendor Skills\n");
                    vendor_heading = true;
                }
                "###"
            } else {
                "##"
            };
            body.push_str(&format!("\n{heading} {}\n\n", category.title()));
            for s in matching {
                let desc = s.frontmatter.description.trim();
                body.push_str(&format!("- **{}**: {}\n", s.dir_name, desc));
            }
        }

        let full_content = format!("{frontmatter}{body}");
        atomic_write(&out_agents_file, &full_content)?;
        Ok(true)
    }

    /// Generates `README.md` catalog.
    pub fn generate_readme(&self, live_skills: &[Skill]) -> Result<bool> {
        if self.options.category_filter.is_some() || self.options.skill_filter.is_some() {
            return Ok(false);
        }

        let readme_file = self.output_root().join("README.md");
        let docs_dir = self.workspace_root.join("docs");

        let mut docs_list = Vec::new();
        if docs_dir.is_dir()
            && let Ok(entries) = fs::read_dir(&docs_dir)
        {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file()
                    && let Some(name) = path.file_name().and_then(|n| n.to_str())
                    && name.ends_with(".md")
                {
                    docs_list.push(name.to_string());
                }
            }
        }
        docs_list.sort();

        let docs_content = if docs_list.is_empty() {
            String::new()
        } else {
            let lines: Vec<String> = docs_list
                .iter()
                .map(|doc| {
                    let stem = doc.strip_suffix(".md").unwrap_or(doc);
                    format!("- [{stem}](docs/{doc})")
                })
                .collect();
            format!("## Documentation\n\n{}\n\n", lines.join("\n"))
        };

        let mut category_blocks = Vec::new();
        let mut vendor_heading = false;
        for category in &catalog_categories(live_skills) {
            let mut matching: Vec<&Skill> = live_skills
                .iter()
                .filter(|s| s.tree == SkillTree::Live && s.promoted && s.category == *category)
                .collect();

            if matching.is_empty() {
                continue;
            }

            matching.sort_by(|a, b| a.dir_name.cmp(&b.dir_name));

            let skills_list: Vec<String> = matching
                .iter()
                .map(|s| {
                    let desc = s.frontmatter.description.trim();
                    let posix_path = to_posix_path(&s.path);
                    format!("- **[{}]({})** - {}", s.dir_name, posix_path, desc)
                })
                .collect();

            let heading = if category.as_str().starts_with("vendor/") {
                if !vendor_heading {
                    category_blocks.push("### Vendor Skills".to_string());
                    vendor_heading = true;
                }
                "####"
            } else {
                "###"
            };
            category_blocks.push(format!(
                "{heading} {}\n\n{}\n\n{}",
                category.title(),
                category.description(),
                skills_list.join("\n")
            ));
        }

        let catalog_content = category_blocks.join("\n\n");
        let source = &self.options.github_source;

        let readme_content = format!(
            "# Agent Skills\n\n\
            [![skills.sh](https://skills.sh/b/{source})](https://skills.sh/{source})\n\n\
            Working on my _skill issues_.\n\n\
            <p align=\"center\">\n  \
            <img src=\"./docs/images/skill-issues.png\" alt=\"skill issues\" width=\"400\">\n\
            </p>\n\n\
            These are my personal agent skills and attempt to be cross-compatible with Antigravity, Claude Code, Goose and OpenCode.\n\n\
            ## Status\n\n\
            [![CI][badge-ci]][workflow-ci]\n\
            [![Cargo CRAP CI][badge-crap-ci]][workflow-crap]\n\
            [![Release Automation][badge-release]][workflow-release]\n\
            [![Dashboard Deployment][badge-deploy]][workflow-deploy]\n\
            [![SecOps][badge-secops]][workflow-secops]\n\
            [![License][badge-license]](LICENSE)\n\n\
            [badge-ci]: https://img.shields.io/github/actions/workflow/status/MAHDTech/agent-skills/ci.yaml?branch=trunk&event=push&label=CI&style=flat-square\n\
            [workflow-ci]: https://github.com/MAHDTech/agent-skills/actions/workflows/ci.yaml\n\
            [badge-crap-ci]: https://img.shields.io/github/actions/workflow/status/MAHDTech/agent-skills/cargo-crap.yaml?branch=trunk&event=push&label=Cargo%20CRAP%20CI&style=flat-square\n\
            [workflow-crap]: https://github.com/MAHDTech/agent-skills/actions/workflows/cargo-crap.yaml\n\
            [badge-release]: https://img.shields.io/github/actions/workflow/status/MAHDTech/agent-skills/release.yaml?branch=trunk&event=push&label=Release%20Automation&style=flat-square\n\
            [workflow-release]: https://github.com/MAHDTech/agent-skills/actions/workflows/release.yaml\n\
            [badge-deploy]: https://img.shields.io/github/actions/workflow/status/MAHDTech/agent-skills/deploy.yaml?branch=trunk&event=push&label=Dashboard&style=flat-square\n\
            [workflow-deploy]: https://github.com/MAHDTech/agent-skills/actions/workflows/deploy.yaml\n\
            [badge-secops]: https://img.shields.io/github/actions/workflow/status/MAHDTech/agent-skills/secops.yaml?branch=trunk&label=SecOps&style=flat-square\n\
            [workflow-secops]: https://github.com/MAHDTech/agent-skills/actions/workflows/secops.yaml\n\
            [badge-license]: https://img.shields.io/github/license/MAHDTech/agent-skills?style=flat-square\n\n\
            ## Install\n\n\
            ```bash\n\
            # Using npm\n\
            npx skills add {source}\n\n\
            # Using Bun\n\
            bunx skills add {source}\n\
            ```\n\n\
            ## CLI and TUI\n\n\
            The unified `ask` binary provides command-line catalog management and an interactive terminal interface.\n\n\
            ```bash\n\
            # Launch interactive terminal user interface\n\
            ask\n\n\
            # Or explicitly launch the TUI\n\
            ask tui\n\
            ```\n\n\
            ### Global Options\n\n\
            - `-v, --verbose`: Increase logging verbosity.\n\
            - `-q, --quiet`: Suppress logging output.\n\
            - `-f, --format <FORMAT>`: Output format (plain, json, yaml, table).\n\
            - `-c, --config <PATH>`: Path to optional configuration file.\n\
            - `-h, --help`: Print help information.\n\
            - `-V, --version`: Print version information.\n\n\
            ### Skills Commands\n\n\
            - `ask skills list`: List discovered skills in table, plain, json, or yaml formats.\n\
            - `ask skills show <NAME>`: Display skill metadata, arguments, and full instructions.\n\
            - `ask skills install <SOURCE>`: Install or symlink skills into detected agent environments.\n\
            - `ask skills uninstall <SKILL>`: Remove installed skill symlinks from target environments.\n\
            - `ask skills lint`: Validate frontmatter schema, file structure, and naming rules.\n\
            - `ask skills sync`: Reconcile tool symlinks and regenerate derived documentation.\n\
            - `ask skills download-resources`: Fetch external referenced resources across all skills.\n\
            - `ask skills clean-resources`: Remove downloaded resources to return to clean state.\n\n\
            ### Dashboard Commands\n\n\
            - `ask dashboard summary`: Display catalog metrics, category counts, and tree distribution.\n\
            - `ask dashboard build`: Generate static documentation site with search index.\n\
            - `ask dashboard serve`: Launch local preview server and Tailwind watcher.\n\
            - `ask dashboard css`: Compile Tailwind CSS stylesheets.\n\
            - `ask dashboard lint`: Verify committed documentation matches generated artifacts.\n\n\
            ### TUI View Modes\n\n\
            - `Explorer`: Navigate skills by category with live preview and filter support.\n\
            - `Inspector`: Inspect detailed metadata, frontmatter, and skill instructions.\n\
            - `Linter`: Review catalog validation issues and rule violations interactively.\n\
            - `Runner`: Execute skill workflows and catalog synchronization directly.\n\n\
            ## Development\n\n\
            Enter the development shell or execute test suites using devenv:\n\n\
            ```bash\n\
            # Enter interactive development shell\n\
            devenv --no-tui shell\n\n\
            # Run workspace test suite and pre-commit checks\n\
            devenv --no-tui test\n\
            ```\n\n\
            {docs_content}## Available Skills\n\n\
            {catalog_content}\n"
        );

        let final_readme = format!("{}\n", readme_content.trim_end());
        atomic_write(&readme_file, &final_readme)?;
        Ok(true)
    }

    /// Generates `skills.sh.json` manifest.
    pub fn generate_skills_sh_json(&self, live_skills: &[Skill]) -> Result<bool> {
        if self.options.category_filter.is_some() || self.options.skill_filter.is_some() {
            return Ok(false);
        }

        let manifest_file = self.output_root().join("skills.sh.json");
        let mut groupings = Vec::new();

        for category in &catalog_categories(live_skills) {
            let mut matching: Vec<&Skill> = live_skills
                .iter()
                .filter(|s| s.tree == SkillTree::Live && s.promoted && s.category == *category)
                .collect();

            if matching.is_empty() {
                continue;
            }

            matching.sort_by(|a, b| a.dir_name.cmp(&b.dir_name));

            let skills: Vec<String> = matching.iter().map(|s| s.dir_name.clone()).collect();
            groupings.push(SkillGrouping {
                title: if category.as_str().starts_with("vendor/") {
                    format!("Vendor Skills / {}", category.title())
                } else {
                    category.title().to_string()
                },
                description: category.description().to_string(),
                skills,
            });
        }

        let manifest = SkillsManifest {
            schema: "https://skills.sh/schemas/skills.sh.schema.json".to_string(),
            not_grouped: Some("bottom".to_string()),
            groupings,
        };

        write_pretty_json(&manifest_file, &manifest)?;
        Ok(true)
    }

    /// Generates RFC v0.2.0 and v0.1.0 discovery manifests under `dashboard/static/.well-known/`.
    pub fn generate_discovery_index(&self, live_skills: &[Skill]) -> Result<bool> {
        if self.options.category_filter.is_some() || self.options.skill_filter.is_some() {
            return Ok(false);
        }
        if self.options.skip_dashboard || self.options.repo_only {
            return Ok(false);
        }

        let selected = select_discovery_skills(live_skills);
        let mut v020_entries = Vec::with_capacity(selected.len());
        let mut v010_entries = Vec::with_capacity(selected.len());

        for skill in selected {
            let name = skill.name().to_string();
            let description = skill.description().trim().to_string();
            let digest = format!("sha256:{}", self.skill_md_sha256(skill));

            v020_entries.push(SkillsDiscoveryEntry {
                name: name.clone(),
                entry_type: Some("skill-md".to_string()),
                description: description.clone(),
                url: Some(format!(
                    "/{WELL_KNOWN_AGENT_SKILLS_DIR}/{name}/{DISCOVERY_SKILL_FILE}"
                )),
                digest: Some(digest),
                files: Vec::new(),
            });

            v010_entries.push(SkillsDiscoveryEntry {
                name,
                entry_type: None,
                description,
                url: None,
                digest: None,
                files: vec![DISCOVERY_SKILL_FILE.to_string()],
            });
        }

        let v020_index = SkillsDiscoveryIndex {
            schema: Some(SKILLS_DISCOVERY_SCHEMA_V0_2_0.to_string()),
            skills: v020_entries,
        };
        let v010_index = SkillsDiscoveryIndex {
            schema: None,
            skills: v010_entries,
        };

        let static_dir = self.output_root().join("dashboard").join("static");
        let v020_file = static_dir
            .join(WELL_KNOWN_AGENT_SKILLS_DIR)
            .join("index.json");
        let v010_file = static_dir.join(WELL_KNOWN_SKILLS_DIR).join("index.json");

        write_pretty_json(&v020_file, &v020_index)?;
        write_pretty_json(&v010_file, &v010_index)?;
        Ok(true)
    }

    fn skill_md_sha256(&self, skill: &Skill) -> String {
        let on_disk_path = self.workspace_root.join(&skill.path);
        match fs::read(&on_disk_path) {
            Ok(bytes) => SkillDownloader::compute_sha256(&bytes),
            Err(_) => SkillDownloader::compute_sha256(skill.raw.as_bytes()),
        }
    }

    /// Generates dashboard content tree under `dashboard/content/skills/`.
    pub fn generate_dashboard_content(
        &self,
        live_skills: &[Skill],
        archived_skills: &[Skill],
    ) -> Result<bool> {
        if self.options.skip_dashboard || self.options.repo_only {
            return Ok(false);
        }

        let target_dir = self
            .output_root()
            .join("dashboard")
            .join("content")
            .join("skills");
        let category_filter = self.options.category_filter.as_deref();
        let skill_filter = self.options.skill_filter.as_deref();
        let has_filter = category_filter.is_some() || skill_filter.is_some();

        // A full regeneration renders into a scratch directory and is then
        // mirrored into place. Rewriting every file in place makes file
        // watchers such as `zola serve` rebuild the site once per batch of
        // events, even when nothing changed.
        if !has_filter {
            let scratch =
                std::env::temp_dir().join(format!("ask-dashboard-content-{}", generate_nonce()));
            let rendered = self
                .render_dashboard_content(&scratch, live_skills, archived_skills, has_filter)
                .and_then(|()| mirror_tree(&scratch, &target_dir));
            let _ = fs::remove_dir_all(&scratch);
            return rendered.map(|()| true);
        }

        self.render_dashboard_content(&target_dir, live_skills, archived_skills, has_filter)?;
        Ok(true)
    }

    /// Renders the dashboard content tree into `dashboard_content_dir`.
    fn render_dashboard_content(
        &self,
        dashboard_content_dir: &Path,
        live_skills: &[Skill],
        archived_skills: &[Skill],
        has_filter: bool,
    ) -> Result<()> {
        let category_filter = self.options.category_filter.as_deref();
        let skill_filter = self.options.skill_filter.as_deref();

        prepare_dashboard_dir(dashboard_content_dir, has_filter)?;

        let skills_root = self.workspace_root.join("skills");
        let archive_root = self.workspace_root.join("skills-archive");

        let mut weight = 1usize;
        self.generate_live_categories(
            dashboard_content_dir,
            live_skills,
            category_filter,
            skill_filter,
            &skills_root,
            &archive_root,
            &mut weight,
        )?;

        self.generate_archive_section(
            dashboard_content_dir,
            archived_skills,
            category_filter,
            skill_filter,
            &skills_root,
            &archive_root,
            has_filter,
            weight,
        )?;

        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn generate_live_categories(
        &self,
        dashboard_content_dir: &Path,
        live_skills: &[Skill],
        category_filter: Option<&str>,
        skill_filter: Option<&str>,
        skills_root: &Path,
        archive_root: &Path,
        weight: &mut usize,
    ) -> Result<()> {
        if live_skills
            .iter()
            .any(|skill| skill.vendor_source().is_some())
        {
            let vendor_dir = dashboard_content_dir.join("vendor");
            fs::create_dir_all(&vendor_dir)?;
            atomic_write(
                &vendor_dir.join("_index.md"),
                &format!(
                    "+++\ntitle = \"Vendor Skills\"\nsort_by = \"title\"\ntemplate = \"section.html\"\nweight = {}\n+++\n",
                    *weight
                ),
            )?;
        }
        for category in &catalog_categories(live_skills) {
            let mut matching: Vec<&Skill> = live_skills
                .iter()
                .filter(|s| {
                    s.tree == SkillTree::Live
                        && s.category == *category
                        && should_include_skill(s, category_filter, skill_filter)
                })
                .collect();

            if matching.is_empty() {
                continue;
            }

            let cat_dir = dashboard_content_dir.join(category.as_str());
            fs::create_dir_all(&cat_dir).map_err(|e| SkillError::io(&cat_dir, e))?;

            let is_vendor_category = category.as_str().starts_with("vendor/");
            let cat_index = cat_dir.join("_index.md");
            let cat_meta = format!(
                "+++\ntitle = {}\ndescription = {}\nsort_by = \"title\"\ntemplate = \"section.html\"\nweight = {}\n+++\n",
                to_toml_string(category.title()),
                to_toml_string(category.description()),
                *weight
            );
            atomic_write(&cat_index, &cat_meta)?;
            if !is_vendor_category || *weight < 13 {
                *weight += 1;
            }

            matching.sort_by(|a, b| a.dir_name.cmp(&b.dir_name));

            for s in matching {
                let skill_src_dir = if s.path.is_absolute() {
                    s.path
                        .parent()
                        .unwrap_or(&self.workspace_root)
                        .to_path_buf()
                } else {
                    let candidate = self.workspace_root.join(&s.path);
                    candidate
                        .parent()
                        .unwrap_or(&self.workspace_root)
                        .to_path_buf()
                };

                let content_base = format!("skills/{}/{}", category.as_str(), s.dir_name);
                let out_dir = cat_dir.join(&s.dir_name);
                fs::create_dir_all(&out_dir).map_err(|e| SkillError::io(&out_dir, e))?;

                let skill_body = rewrite_skill_links(
                    &s.content,
                    &content_base,
                    &skill_src_dir,
                    skills_root,
                    Some(archive_root),
                );
                let skill_mermaid = contains_mermaid(&skill_body);
                let safe_body = escape_zola_shortcodes(&skill_body);

                let skill_index = out_dir.join("_index.md");
                let skill_content = format!(
                    "+++\ntitle = {}\ndescription = {}\nsort_by = \"title\"\ntemplate = \"skill.html\"\n[extra]\nskill = true\ncategory = {}\nmermaid = {}\n+++\n\n{}\n",
                    to_toml_string(&s.dir_name),
                    to_toml_string(s.frontmatter.description.trim()),
                    to_toml_string(category.as_str()),
                    skill_mermaid,
                    safe_body
                );
                atomic_write(&skill_index, &skill_content)?;

                // Process sibling markdown files
                if skill_src_dir.is_dir() {
                    let sibling_ctx = SiblingDocsContext {
                        category: category.as_str(),
                        skill_name: &s.dir_name,
                        content_base: &content_base,
                        skills_root,
                        archive_root: Some(archive_root),
                        extra_meta: "",
                    };
                    write_sibling_docs(&skill_src_dir, &out_dir, &sibling_ctx)?;

                    if s.vendor_source().is_some() {
                        for entry in fs::read_dir(&skill_src_dir)? {
                            let entry = entry?;
                            if entry.file_type()?.is_dir() && entry.file_name() != "resources" {
                                let name = entry.file_name().to_string_lossy().into_owned();
                                sync_resources(
                                    &entry.path(),
                                    &out_dir.join(&name),
                                    &format!("{content_base}/{name}"),
                                    category.as_str(),
                                    &s.dir_name,
                                    false,
                                    None,
                                )?;
                            }
                        }
                    }

                    // Mirror resources if present
                    let resources_src = skill_src_dir.join("resources");
                    if resources_src.is_dir() {
                        let resources_dest = out_dir.join("resources");
                        let res_content_base = format!("{content_base}/resources");
                        sync_resources(
                            &resources_src,
                            &resources_dest,
                            &res_content_base,
                            category.as_str(),
                            &s.dir_name,
                            false,
                            None,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn generate_archive_section(
        &self,
        dashboard_content_dir: &Path,
        archived_skills: &[Skill],
        category_filter: Option<&str>,
        skill_filter: Option<&str>,
        skills_root: &Path,
        archive_root: &Path,
        has_filter: bool,
        weight: usize,
    ) -> Result<()> {
        let matching_archived: Vec<&Skill> = archived_skills
            .iter()
            .filter(|s| {
                s.tree == SkillTree::Archive
                    && should_include_skill(s, category_filter, skill_filter)
            })
            .collect();

        if matching_archived.is_empty() && (has_filter || archived_skills.is_empty()) {
            return Ok(());
        }

        let archive_dir = dashboard_content_dir.join("archive");
        fs::create_dir_all(&archive_dir).map_err(|e| SkillError::io(&archive_dir, e))?;

        let archive_root_index = archive_dir.join("_index.md");
        let archive_root_meta = format!(
            "+++\ntitle = \"Archive\"\ndescription = \"Retired skills kept for reference.\"\nsort_by = \"title\"\ntemplate = \"section.html\"\nweight = {weight}\n+++\n"
        );
        atomic_write(&archive_root_index, &archive_root_meta)?;

        // Discover distinct categories in archived skills preserving standard order
        let mut seen_categories = HashSet::new();
        let mut ordered_categories = Vec::new();

        for cat in SkillCategory::standard_promoted() {
            if matching_archived.iter().any(|s| s.category == *cat) {
                seen_categories.insert(cat.as_str().to_string());
                ordered_categories.push(cat.clone());
            }
        }

        for s in &matching_archived {
            let cat_str = s.category.as_str().to_string();
            if !seen_categories.contains(&cat_str) {
                seen_categories.insert(cat_str);
                ordered_categories.push(s.category.clone());
            }
        }

        for category in ordered_categories {
            let mut cat_skills: Vec<&Skill> = matching_archived
                .iter()
                .filter(|s| s.category == category)
                .copied()
                .collect();

            if cat_skills.is_empty() {
                continue;
            }

            let cat_dir = archive_dir.join(category.as_str());
            fs::create_dir_all(&cat_dir).map_err(|e| SkillError::io(&cat_dir, e))?;

            let cat_index = cat_dir.join("_index.md");
            let cat_meta = format!(
                "+++\ntitle = {}\ndescription = {}\nsort_by = \"title\"\ntemplate = \"section.html\"\n+++\n",
                to_toml_string(category.title()),
                to_toml_string(category.description())
            );
            atomic_write(&cat_index, &cat_meta)?;

            cat_skills.sort_by(|a, b| a.dir_name.cmp(&b.dir_name));

            for s in cat_skills {
                let skill_src_dir = if s.path.is_absolute() {
                    s.path
                        .parent()
                        .unwrap_or(&self.workspace_root)
                        .to_path_buf()
                } else {
                    let candidate = self.workspace_root.join(&s.path);
                    candidate
                        .parent()
                        .unwrap_or(&self.workspace_root)
                        .to_path_buf()
                };

                let content_base = format!("skills/archive/{}/{}", category.as_str(), s.dir_name);
                let out_dir = cat_dir.join(&s.dir_name);
                fs::create_dir_all(&out_dir).map_err(|e| SkillError::io(&out_dir, e))?;

                let archived_date = s
                    .archived
                    .as_deref()
                    .or_else(|| s.frontmatter.metadata_str("archived"))
                    .unwrap_or("");

                let replaced_by = s.replaced_by.as_deref().or_else(|| {
                    s.frontmatter
                        .metadata_str("replaced-by")
                        .or_else(|| s.frontmatter.metadata_str("replaced_by"))
                });

                let prefix = concat!("https://", "github.com");
                let source_url = format!(
                    "{prefix}/{}/tree/{}/skills-archive/{}/{}",
                    self.options.github_source,
                    self.options.git_branch,
                    category.as_str(),
                    s.dir_name
                );

                let skill_body = rewrite_skill_links(
                    &s.content,
                    &content_base,
                    &skill_src_dir,
                    skills_root,
                    Some(archive_root),
                );
                let skill_mermaid = contains_mermaid(&skill_body);
                let safe_body = escape_zola_shortcodes(&skill_body);

                let replaced_by_toml = if let Some(rep) = replaced_by {
                    if rep.is_empty() {
                        String::new()
                    } else {
                        format!("replaced_by = {}\n", to_toml_string(rep))
                    }
                } else {
                    String::new()
                };

                let skill_index = out_dir.join("_index.md");
                let skill_content = format!(
                    "+++\ntitle = {}\ndescription = {}\nsort_by = \"title\"\ntemplate = \"skill.html\"\n[extra]\nskill = true\ncategory = {}\nmermaid = {}\narchived = {}\n{}source_url = {}\n+++\n\n{}\n",
                    to_toml_string(&s.dir_name),
                    to_toml_string(s.frontmatter.description.trim()),
                    to_toml_string(category.as_str()),
                    skill_mermaid,
                    to_toml_string(archived_date),
                    replaced_by_toml,
                    to_toml_string(&source_url),
                    safe_body
                );
                atomic_write(&skill_index, &skill_content)?;

                // Sibling files for archived skill
                if skill_src_dir.is_dir() {
                    let archive_extra = format!(
                        "archived = {}\n{}source_url = {}\n",
                        to_toml_string(archived_date),
                        replaced_by_toml,
                        to_toml_string(&source_url)
                    );
                    let sibling_ctx = SiblingDocsContext {
                        category: category.as_str(),
                        skill_name: &s.dir_name,
                        content_base: &content_base,
                        skills_root,
                        archive_root: Some(archive_root),
                        extra_meta: &archive_extra,
                    };
                    write_sibling_docs(&skill_src_dir, &out_dir, &sibling_ctx)?;

                    // Mirror resources with archive metadata
                    let resources_src = skill_src_dir.join("resources");
                    if resources_src.is_dir() {
                        let resources_dest = out_dir.join("resources");
                        let res_content_base = format!("{content_base}/resources");
                        let meta_tuple = (archived_date, replaced_by, source_url.as_str());
                        sync_resources(
                            &resources_src,
                            &resources_dest,
                            &res_content_base,
                            category.as_str(),
                            &s.dir_name,
                            true,
                            Some(meta_tuple),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Stages updated files in the git index.
    pub fn stage_files(&self, files: &[PathBuf]) -> Result<Vec<PathBuf>> {
        if self.options.no_stage {
            return Ok(Vec::new());
        }

        let existing_files: Vec<PathBuf> = files.iter().filter(|f| f.exists()).cloned().collect();
        if existing_files.is_empty() {
            return Ok(Vec::new());
        }

        let status = Command::new("git")
            .arg("add")
            .arg("--")
            .args(&existing_files)
            .current_dir(&self.workspace_root)
            .status();

        match status {
            Ok(s) if s.success() => Ok(existing_files),
            Ok(_) | Err(_) => {
                eprintln!("Warning: git add failed; proceeding without staging.");
                Ok(Vec::new())
            }
        }
    }
}

/// Makes `dst` match `src`: writes files that are new or whose bytes differ,
/// then removes files and directories that `src` no longer has. Files that are
/// already identical are left untouched, so their modification times survive.
fn mirror_tree(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst).map_err(|e| SkillError::io(dst, e))?;

    let mut expected = std::collections::HashSet::new();
    for entry in fs::read_dir(src).map_err(|e| SkillError::io(src, e))? {
        let entry = entry.map_err(|e| SkillError::io(src, e))?;
        let name = entry.file_name();
        let from = entry.path();
        let to = dst.join(&name);
        expected.insert(name);

        // Never follow a symlink in the destination: recursing or writing
        // through one would modify, and later prune, files outside `dst`.
        // The link itself is removed and replaced with a real entry.
        let to_kind = fs::symlink_metadata(&to).ok().map(|meta| meta.file_type());
        if to_kind.is_some_and(|kind| kind.is_symlink()) {
            fs::remove_file(&to).map_err(|e| SkillError::io(&to, e))?;
        }
        let to_is_dir = to_kind.is_some_and(|kind| kind.is_dir());

        if from.is_dir() {
            if to_kind.is_some_and(|kind| kind.is_file()) {
                fs::remove_file(&to).map_err(|e| SkillError::io(&to, e))?;
            }
            mirror_tree(&from, &to)?;
            continue;
        }

        let wanted = fs::read(&from).map_err(|e| SkillError::io(&from, e))?;
        if to_is_dir {
            fs::remove_dir_all(&to).map_err(|e| SkillError::io(&to, e))?;
        } else if fs::read(&to).is_ok_and(|current| current == wanted) {
            continue;
        }
        let tmp = to.with_extension(format!("tmp.{}", generate_nonce()));
        fs::write(&tmp, &wanted).map_err(|e| SkillError::io(&tmp, e))?;
        fs::rename(&tmp, &to).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            SkillError::io(&to, e)
        })?;
    }

    for entry in fs::read_dir(dst).map_err(|e| SkillError::io(dst, e))? {
        let entry = entry.map_err(|e| SkillError::io(dst, e))?;
        if expected.contains(&entry.file_name()) {
            continue;
        }
        let stale = entry.path();
        // `file_type` does not follow symlinks, so a stale link is unlinked
        // and its target is left alone.
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            fs::remove_dir_all(&stale).map_err(|e| SkillError::io(&stale, e))?;
        } else {
            fs::remove_file(&stale).map_err(|e| SkillError::io(&stale, e))?;
        }
    }
    Ok(())
}

fn prepare_dashboard_dir(dashboard_content_dir: &Path, has_filter: bool) -> Result<()> {
    if has_filter {
        fs::create_dir_all(dashboard_content_dir)
            .map_err(|e| SkillError::io(dashboard_content_dir, e))?;
        let root_index = dashboard_content_dir.join("_index.md");
        if !root_index.exists() {
            atomic_write(
                &root_index,
                "+++\ntitle = \"Skills Catalog\"\nsort_by = \"title\"\ntemplate = \"section.html\"\nweight = 1\n+++\n\nWelcome to the agent skills catalog.\n",
            )?;
        }
    } else {
        if dashboard_content_dir.exists() {
            let _ = fs::remove_dir_all(dashboard_content_dir);
        }
        fs::create_dir_all(dashboard_content_dir)
            .map_err(|e| SkillError::io(dashboard_content_dir, e))?;
        let root_index = dashboard_content_dir.join("_index.md");
        atomic_write(
            &root_index,
            "+++\ntitle = \"Skills Catalog\"\nsort_by = \"title\"\ntemplate = \"section.html\"\nweight = 1\n+++\n\nWelcome to the agent skills catalog.\n",
        )?;
    }
    Ok(())
}

/// Context for rendering sibling documentation markdown files alongside a skill.
struct SiblingDocsContext<'a> {
    category: &'a str,
    skill_name: &'a str,
    content_base: &'a str,
    skills_root: &'a Path,
    archive_root: Option<&'a Path>,
    extra_meta: &'a str,
}

fn write_sibling_docs(
    skill_src_dir: &Path,
    out_dir: &Path,
    ctx: &SiblingDocsContext<'_>,
) -> Result<()> {
    if !skill_src_dir.is_dir() {
        return Ok(());
    }
    let mut siblings = Vec::new();
    if let Ok(entries) = fs::read_dir(skill_src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && let Some(fname) = path.file_name().and_then(|n| n.to_str())
                && fname.ends_with(".md")
                && !fname.eq_ignore_ascii_case("SKILL.md")
            {
                siblings.push(fname.to_string());
            }
        }
    }
    siblings.sort();

    for file in siblings {
        let sib_path = skill_src_dir.join(&file);
        let raw = fs::read_to_string(&sib_path).map_err(|e| SkillError::io(&sib_path, e))?;
        let normalized = normalize_crlf(&raw);
        let stripped = strip_legacy_raw_wrapper(&normalized);
        let body = rewrite_skill_links(
            &stripped,
            ctx.content_base,
            skill_src_dir,
            ctx.skills_root,
            ctx.archive_root,
        );
        let sib_mermaid = contains_mermaid(&body);
        let safe_sib_body = escape_zola_shortcodes(&body);
        let sib_title = file.strip_suffix(".md").unwrap_or(&file);

        let dest_sib = out_dir.join(&file);
        let sib_content = format!(
            "+++\ntitle = {}\n[extra]\nskill = false\ncategory = {}\nmermaid = {}\nskill_name = {}\n{}+++\n\n{}\n",
            to_toml_string(sib_title),
            to_toml_string(ctx.category),
            sib_mermaid,
            to_toml_string(ctx.skill_name),
            ctx.extra_meta,
            safe_sib_body
        );
        atomic_write(&dest_sib, &sib_content)?;
    }
    Ok(())
}

/// Strips legacy `{% raw %}` outer wrapper blocks when present.
#[must_use]
pub fn strip_legacy_raw_wrapper(content: &str) -> String {
    let trimmed = content.trim();
    if let Some(stripped_start) = trimmed.strip_prefix("{% raw %}")
        && (stripped_start.starts_with('\n') || stripped_start.starts_with("\r\n"))
    {
        let inner_candidate = if stripped_start.starts_with("\r\n") {
            &stripped_start[2..]
        } else {
            &stripped_start[1..]
        };
        if let Some(inner) = inner_candidate.strip_suffix("{% endraw %}")
            && (inner.ends_with('\n') || inner.ends_with("\r\n"))
        {
            let final_inner = if inner.ends_with("\r\n") {
                &inner[..inner.len() - 2]
            } else if inner.ends_with('\n') {
                &inner[..inner.len() - 1]
            } else {
                inner
            };
            return final_inner.to_string();
        }
    }
    content.to_string()
}

/// Word joiner character used to split shortcode delimiters.
const WORD_JOINER: char = '\u{2060}';

/// Escapes or neutralizes Zola shortcodes in markdown body text.
#[must_use]
pub fn escape_zola_shortcodes(content: &str) -> String {
    // Step 1: Escape inline shortcode calls `{{-? name(args) -?}}`
    let mut inline_escaped = String::with_capacity(content.len());
    let mut cursor = 0;

    while cursor < content.len() {
        if let Some(open_rel) = content[cursor..].find("{{") {
            let open_idx = cursor + open_rel;
            inline_escaped.push_str(&content[cursor..open_idx]);

            let has_dash = content[open_idx..].starts_with("{{-");
            let tag_content_start = if has_dash { open_idx + 3 } else { open_idx + 2 };

            if let Some(close_rel) = content[tag_content_start..].find("}}") {
                let close_idx = tag_content_start + close_rel;
                let candidate = &content[tag_content_start..close_idx];
                let inner = if candidate.ends_with('-') {
                    &candidate[..candidate.len() - 1]
                } else {
                    candidate
                };

                if is_inline_shortcode_call(inner) && !inner.contains("{{") {
                    inline_escaped.push_str("{{/*");
                    inline_escaped.push_str(inner);
                    inline_escaped.push_str("*/}}");
                    cursor = close_idx + 2;
                    continue;
                }
            }

            inline_escaped.push_str("{{");
            cursor = open_idx + 2;
        } else {
            inline_escaped.push_str(&content[cursor..]);
            break;
        }
    }

    // Step 2: Process body shortcodes `{%-? ... -?%}`
    #[derive(Debug, PartialEq, Eq)]
    enum TagKind {
        Open,
        End,
    }

    struct TagToken {
        start: usize,
        end: usize,
        kind: TagKind,
        inner: String,
    }

    let mut tokens = Vec::new();
    let mut search_cursor = 0;

    while search_cursor < inline_escaped.len() {
        if let Some(open_rel) = inline_escaped[search_cursor..].find("{%") {
            let open_idx = search_cursor + open_rel;
            let has_dash = inline_escaped[open_idx..].starts_with("{%-");
            let tag_content_start = if has_dash { open_idx + 3 } else { open_idx + 2 };

            if let Some(close_rel) = inline_escaped[tag_content_start..].find("%}") {
                let close_idx = tag_content_start + close_rel;
                let candidate = &inline_escaped[tag_content_start..close_idx];
                let inner = if candidate.ends_with('-') {
                    &candidate[..candidate.len() - 1]
                } else {
                    candidate
                };

                if !inner.contains("{%") {
                    let trimmed = inner.trim();
                    if trimmed == "end" {
                        tokens.push(TagToken {
                            start: open_idx,
                            end: close_idx + 2,
                            kind: TagKind::End,
                            inner: inner.to_string(),
                        });
                        search_cursor = close_idx + 2;
                        continue;
                    } else if is_body_open_shortcode(inner) {
                        tokens.push(TagToken {
                            start: open_idx,
                            end: close_idx + 2,
                            kind: TagKind::Open,
                            inner: inner.to_string(),
                        });
                        search_cursor = close_idx + 2;
                        continue;
                    }
                }
            }

            search_cursor = open_idx + 2;
        } else {
            break;
        }
    }

    if tokens.is_empty() {
        return inline_escaped;
    }

    tokens.sort_by_key(|t| t.start);

    let mut depth = 0isize;
    let mut balanced = true;
    for t in &tokens {
        match t.kind {
            TagKind::Open => depth += 1,
            TagKind::End => depth -= 1,
        }
        if !(0..=1).contains(&depth) {
            balanced = false;
            break;
        }
    }
    if depth != 0 {
        balanced = false;
    }

    let mut final_result = String::with_capacity(inline_escaped.len() + 32);
    let mut last_end = 0;

    for t in &tokens {
        final_result.push_str(&inline_escaped[last_end..t.start]);
        if balanced {
            final_result.push_str("{%/*");
            final_result.push_str(&t.inner);
            final_result.push_str("*/%}");
        } else {
            final_result.push('{');
            final_result.push(WORD_JOINER);
            final_result.push_str(&inline_escaped[t.start + 1..t.end]);
        }
        last_end = t.end;
    }
    final_result.push_str(&inline_escaped[last_end..]);

    final_result
}

fn is_inline_shortcode_call(inner: &str) -> bool {
    let trimmed = inner.trim();
    if let Some(paren_idx) = trimmed.find('(') {
        let ident = trimmed[..paren_idx].trim();
        if is_valid_shortcode_ident(ident) && trimmed.ends_with(')') {
            return true;
        }
    }
    false
}

fn is_body_open_shortcode(inner: &str) -> bool {
    let trimmed = inner.trim();
    if let Some(paren_idx) = trimmed.find('(') {
        let ident = trimmed[..paren_idx].trim();
        if is_valid_shortcode_ident(ident) && trimmed.ends_with(')') {
            return true;
        }
    }
    false
}

fn is_valid_shortcode_ident(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let mut chars = s.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_alphabetic() && first != '_' {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn rewrite_single_link_target(
    raw_target: &str,
    content_base: &str,
    src_dir: &Path,
    canonical_skills: Option<&Path>,
    canonical_archive: Option<&Path>,
) -> Option<String> {
    let (rel_path, anchor) = if let Some(hash_pos) = raw_target.find('#') {
        (&raw_target[..hash_pos], Some(&raw_target[hash_pos..]))
    } else {
        (raw_target, None)
    };

    if !rel_path.ends_with(".md") {
        return None;
    }

    let target_full_path = src_dir.join(rel_path);
    if !target_full_path.exists() {
        return None;
    }

    let canonical_target = target_full_path.canonicalize().ok()?;
    let is_valid_tree = |root: Option<&Path>| -> Option<bool> {
        let r = root?;
        let rel = canonical_target.strip_prefix(r).ok()?;
        let cat = rel.iter().next().and_then(|c| c.to_str()).unwrap_or("");
        Some(cat != "in-progress")
    };

    let eligible = is_valid_tree(canonical_skills).or_else(|| is_valid_tree(canonical_archive))?;
    if !eligible {
        return None;
    }

    let combined = format!("{content_base}/{rel_path}");
    let normalized = posix_normalize(&combined);
    let zola_path = if normalized.ends_with("/SKILL.md") {
        format!("{}/_index.md", &normalized[..normalized.len() - 9])
    } else if normalized == "SKILL.md" {
        "_index.md".to_string()
    } else {
        normalized
    };

    let anchor_str = anchor.unwrap_or("");
    Some(format!("@/{zola_path}{anchor_str}"))
}

/// Rewrites relative `.md` links pointing to existing files into Zola internal links.
#[must_use]
pub fn rewrite_skill_links(
    content: &str,
    content_base: &str,
    src_dir: &Path,
    skills_root: &Path,
    archive_root: Option<&Path>,
) -> String {
    let mut placeholders: Vec<String> = Vec::new();
    let placeholder_prefix = "\x00_CODE_SPAN_PLACEHOLDER_";

    // Step 1: Protect code blocks and spans
    let mut protected_content = String::with_capacity(content.len());
    let mut cursor = 0;
    let bytes = content.as_bytes();

    while cursor < bytes.len() {
        if content[cursor..].starts_with("```") {
            let start = cursor;
            cursor += 3;
            if let Some(pos) = content[cursor..].find("```") {
                let end = cursor + pos + 3;
                let id = placeholders.len();
                placeholders.push(content[start..end].to_string());
                protected_content.push_str(&format!("{placeholder_prefix}{id}\x00"));
                cursor = end;
            } else {
                protected_content.push_str(&content[start..]);
                break;
            }
        } else if content[cursor..].starts_with("``") {
            let start = cursor;
            cursor += 2;
            if let Some(pos) = content[cursor..].find("``") {
                let end = cursor + pos + 2;
                let id = placeholders.len();
                placeholders.push(content[start..end].to_string());
                protected_content.push_str(&format!("{placeholder_prefix}{id}\x00"));
                cursor = end;
            } else {
                protected_content.push_str(&content[start..]);
                break;
            }
        } else if content[cursor..].starts_with('`') {
            let start = cursor;
            cursor += 1;
            let line_end = content[cursor..]
                .find(['\n', '\r'])
                .unwrap_or(content.len() - cursor);
            if let Some(pos) = content[cursor..cursor + line_end].find('`') {
                let end = cursor + pos + 1;
                let id = placeholders.len();
                placeholders.push(content[start..end].to_string());
                protected_content.push_str(&format!("{placeholder_prefix}{id}\x00"));
                cursor = end;
            } else {
                protected_content.push('`');
            }
        } else {
            let ch = content[cursor..].chars().next().unwrap();
            protected_content.push(ch);
            cursor += ch.len_utf8();
        }
    }

    // Step 2: Rewrite markdown links
    let mut output = String::with_capacity(protected_content.len());
    let mut search_cursor = 0;

    let canonical_skills = skills_root.canonicalize().ok();
    let canonical_archive = archive_root.and_then(|a| a.canonicalize().ok());

    while let Some(start_idx) = protected_content[search_cursor..].find("](") {
        let link_open = search_cursor + start_idx;
        output.push_str(&protected_content[search_cursor..link_open + 2]);
        let target_start = link_open + 2;

        let after_target_open = &protected_content[target_start..];
        let has_excluded_prefix = after_target_open.starts_with("http://")
            || after_target_open.starts_with("https://")
            || after_target_open.starts_with("@/")
            || after_target_open.starts_with('#')
            || after_target_open.starts_with("mailto:")
            || after_target_open.starts_with('/');

        if has_excluded_prefix {
            search_cursor = target_start;
            continue;
        }

        let link_end = after_target_open
            .find(')')
            .filter(|&pos| !after_target_open[..pos].contains([' ', '\n', '\r', '\t']));

        if let Some(end_offset) = link_end {
            let raw_target = &after_target_open[..end_offset];
            if let Some(rewritten) = rewrite_single_link_target(
                raw_target,
                content_base,
                src_dir,
                canonical_skills.as_deref(),
                canonical_archive.as_deref(),
            ) {
                output.push_str(&rewritten);
            } else {
                output.push_str(raw_target);
            }
            search_cursor = target_start + end_offset;
        } else {
            search_cursor = target_start;
        }
    }
    output.push_str(&protected_content[search_cursor..]);

    // Step 3: Restore code spans
    let mut restored = output;
    for (id, span) in placeholders.iter().enumerate() {
        let placeholder = format!("{placeholder_prefix}{id}\x00");
        restored = restored.replace(&placeholder, span);
    }

    restored
}

fn infer_roots_from_src(src: &Path) -> (PathBuf, PathBuf) {
    let mut skills_root = PathBuf::from("skills");
    let mut archive_root = PathBuf::from("skills-archive");
    let mut current = src;
    while let Some(parent) = current.parent() {
        if parent.ends_with("skills") {
            skills_root = parent.to_path_buf();
            if let Some(ws) = parent.parent() {
                archive_root = ws.join("skills-archive");
            }
            break;
        } else if parent.ends_with("skills-archive") {
            archive_root = parent.to_path_buf();
            if let Some(ws) = parent.parent() {
                skills_root = ws.join("skills");
            }
            break;
        }
        current = parent;
    }
    (skills_root, archive_root)
}

fn resolve_resource_file_type(
    entry: &fs::DirEntry,
    fallback_dir: &Path,
) -> Result<Option<(PathBuf, PathBuf, bool, bool)>> {
    let src_path = entry.path();
    let file_type = entry
        .file_type()
        .map_err(|e| SkillError::io(&src_path, e))?;
    let mut real_src_path = src_path.clone();
    let mut link_src_dir = fallback_dir.to_path_buf();
    let mut is_dir = file_type.is_dir();
    let mut is_file = file_type.is_file();

    if file_type.is_symlink() {
        match fs::canonicalize(&src_path) {
            Ok(canonical) => match fs::metadata(&canonical) {
                Ok(meta) => {
                    is_dir = meta.is_dir();
                    is_file = meta.is_file();
                    if is_file && let Some(p) = canonical.parent() {
                        link_src_dir = p.to_path_buf();
                    }
                    real_src_path = canonical;
                }
                Err(err) => {
                    eprintln!("Warning: Broken symlink {src_path:?}: {err}");
                    return Ok(None);
                }
            },
            Err(err) => {
                eprintln!("Warning: Broken symlink {src_path:?}: {err}");
                return Ok(None);
            }
        }
    }

    Ok(Some((real_src_path, link_src_dir, is_dir, is_file)))
}

/// Recursively mirrors skill resource assets into dashboard directory.
pub fn sync_resources(
    src: &Path,
    dest: &Path,
    content_base: &str,
    category: &str,
    skill_name: &str,
    is_archive: bool,
    archive_metadata: Option<(&str, Option<&str>, &str)>,
) -> Result<()> {
    if !src.exists() {
        return Ok(());
    }

    fs::create_dir_all(dest).map_err(|e| SkillError::io(dest, e))?;

    let index_marker = dest.join("_index.md");
    atomic_write(&index_marker, "+++\nrender = false\n+++\n")?;

    let (skills_root, archive_root) = infer_roots_from_src(src);

    let entries = fs::read_dir(src).map_err(|e| SkillError::io(src, e))?;
    for entry in entries.flatten() {
        let file_name = entry.file_name().to_string_lossy().to_string();
        if file_name == "_index.md" {
            continue;
        }

        let dest_path = dest.join(&file_name);
        let Some((real_src_path, link_src_dir, is_dir, is_file)) =
            resolve_resource_file_type(&entry, src)?
        else {
            continue;
        };

        if is_dir {
            let next_content_base = format!("{content_base}/{file_name}");
            sync_resources(
                &real_src_path,
                &dest_path,
                &next_content_base,
                category,
                skill_name,
                is_archive,
                archive_metadata,
            )?;
        } else if is_file {
            let output_name = if file_name.eq_ignore_ascii_case("index.md") {
                "index-page.md"
            } else {
                &file_name
            };
            let final_dest_path = dest.join(output_name);

            if file_name.ends_with(".md") {
                let raw = fs::read_to_string(&real_src_path)
                    .map_err(|e| SkillError::io(&real_src_path, e))?;
                let normalized = normalize_crlf(&raw);
                let unwrapped = strip_legacy_raw_wrapper(&normalized);
                let body = rewrite_skill_links(
                    &unwrapped,
                    content_base,
                    &link_src_dir,
                    &skills_root,
                    Some(&archive_root),
                );
                let sib_mermaid = contains_mermaid(&body);
                let safe_body = escape_zola_shortcodes(&body);
                let title = output_name.strip_suffix(".md").unwrap_or(output_name);

                let content = if is_archive {
                    let (archived_date, replaced_by, source_url) =
                        archive_metadata.unwrap_or(("", None, ""));
                    let rep_line = if let Some(rep) = replaced_by {
                        if rep.is_empty() {
                            String::new()
                        } else {
                            format!("replaced_by = {}\n", to_toml_string(rep))
                        }
                    } else {
                        String::new()
                    };
                    format!(
                        "+++\ntitle = {}\n[extra]\nskill = false\ncategory = {}\nmermaid = {}\nskill_name = {}\narchived = {}\n{}source_url = {}\n+++\n\n{}\n",
                        to_toml_string(title),
                        to_toml_string(category),
                        sib_mermaid,
                        to_toml_string(skill_name),
                        to_toml_string(archived_date),
                        rep_line,
                        to_toml_string(source_url),
                        safe_body
                    )
                } else {
                    format!(
                        "+++\ntitle = {}\n[extra]\nskill = false\ncategory = {}\nmermaid = {}\nskill_name = {}\n+++\n\n{}\n",
                        to_toml_string(title),
                        to_toml_string(category),
                        sib_mermaid,
                        to_toml_string(skill_name),
                        safe_body
                    )
                };
                atomic_write(&final_dest_path, &content)?;
            } else {
                fs::copy(&real_src_path, &final_dest_path)
                    .map_err(|e| SkillError::io(&final_dest_path, e))?;
            }
        }
    }

    Ok(())
}

fn write_pretty_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let mut buf = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"  ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
    value.serialize(&mut ser).map_err(SkillError::GeneralJson)?;

    let mut json_str =
        String::from_utf8(buf).map_err(|e| SkillError::validation(path, e.to_string()))?;
    json_str.push('\n');

    atomic_write(path, &json_str)
}

fn atomic_write(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| SkillError::io(parent, e))?;
    }
    let nonce = generate_nonce();
    let tmp_path = path.with_extension(format!("tmp.{nonce}"));
    {
        use std::io::Write;
        let mut file = fs::File::create(&tmp_path).map_err(|e| SkillError::io(&tmp_path, e))?;
        file.write_all(content.as_bytes())
            .map_err(|e| SkillError::io(&tmp_path, e))?;
        file.flush().map_err(|e| SkillError::io(&tmp_path, e))?;
        file.sync_all().ok();
    }
    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        SkillError::io(path, e)
    })?;
    Ok(())
}

fn generate_nonce() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}_{}", std::process::id(), now.as_nanos())
}

fn normalize_crlf(input: &str) -> String {
    input.replace("\r\n", "\n")
}

fn extract_yaml_frontmatter(content: &str) -> Option<&str> {
    if !content.starts_with("---\n") {
        return None;
    }
    let after_first = &content[4..];
    if let Some(idx) = after_first.find("\n---\n") {
        let end = 4 + idx + 5;
        Some(&content[..end])
    } else {
        None
    }
}

fn contains_mermaid(content: &str) -> bool {
    content.contains("```mermaid")
}

fn matches_skill_filter(skill: &Skill, filter: &str) -> bool {
    if let Some((cat, name)) = filter.split_once('/') {
        skill.category.as_str() == cat && (skill.dir_name == name || skill.frontmatter.name == name)
    } else {
        skill.dir_name == filter || skill.frontmatter.name == filter
    }
}

fn should_include_skill(
    skill: &Skill,
    category_filter: Option<&str>,
    skill_filter: Option<&str>,
) -> bool {
    if category_filter.is_none() && skill_filter.is_none() {
        return true;
    }
    if let Some(cat) = category_filter
        && skill.category.as_str() != cat
    {
        return false;
    }
    if let Some(name) = skill_filter
        && !matches_skill_filter(skill, name)
    {
        return false;
    }
    true
}

fn to_posix_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn posix_normalize(path: &str) -> String {
    let mut parts = Vec::new();
    for seg in path.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            if !parts.is_empty() && parts.last() != Some(&"..") {
                parts.pop();
            } else {
                parts.push("..");
            }
        } else {
            parts.push(seg);
        }
    }
    parts.join("/")
}

fn to_toml_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| format!("\"{value}\""))
}

fn catalog_categories(skills: &[Skill]) -> Vec<SkillCategory> {
    let mut categories = SkillCategory::standard_promoted().to_vec();
    let vendors: std::collections::BTreeSet<_> = skills
        .iter()
        .filter(|skill| skill.vendor_source().is_some())
        .map(|skill| skill.category.as_str().to_string())
        .collect();
    categories.extend(vendors.into_iter().map(SkillCategory::Custom));
    categories
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_mirror_tree_writes_only_changes_and_prunes_stale_entries() {
        let temp = tempfile::tempdir().unwrap();
        let src = temp.path().join("src");
        let dst = temp.path().join("dst");
        fs::create_dir_all(src.join("kept")).unwrap();
        fs::write(src.join("kept/same.md"), "same").unwrap();
        fs::write(src.join("kept/changed.md"), "new").unwrap();
        fs::write(src.join("added.md"), "added").unwrap();
        fs::create_dir_all(dst.join("kept")).unwrap();
        fs::create_dir_all(dst.join("stale-dir")).unwrap();
        fs::write(dst.join("kept/same.md"), "same").unwrap();
        fs::write(dst.join("kept/changed.md"), "old").unwrap();
        fs::write(dst.join("kept/stale.md"), "stale").unwrap();
        fs::write(dst.join("stale-dir/gone.md"), "gone").unwrap();

        let untouched = dst.join("kept/same.md");
        let past = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        fs::File::options()
            .write(true)
            .open(&untouched)
            .unwrap()
            .set_modified(past)
            .unwrap();

        mirror_tree(&src, &dst).unwrap();

        assert_eq!(fs::metadata(&untouched).unwrap().modified().unwrap(), past);
        assert_eq!(
            fs::read_to_string(dst.join("kept/changed.md")).unwrap(),
            "new"
        );
        assert_eq!(fs::read_to_string(dst.join("added.md")).unwrap(), "added");
        assert!(!dst.join("kept/stale.md").exists());
        assert!(!dst.join("stale-dir").exists());
        let leftovers: Vec<_> = fs::read_dir(dst.join("kept"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(
            leftovers.len(),
            2,
            "temporary files left behind: {leftovers:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn test_mirror_tree_never_writes_or_prunes_through_destination_symlinks() {
        let temp = tempfile::tempdir().unwrap();
        let src = temp.path().join("src");
        let dst = temp.path().join("dst");
        let outside = temp.path().join("outside");
        fs::create_dir_all(src.join("linked-dir")).unwrap();
        fs::write(src.join("linked-dir/new.md"), "new").unwrap();
        fs::write(src.join("linked-file.md"), "new").unwrap();
        fs::create_dir_all(&dst).unwrap();
        fs::create_dir_all(outside.join("dir")).unwrap();
        fs::write(outside.join("dir/precious.md"), "precious").unwrap();
        fs::write(outside.join("file.md"), "precious").unwrap();
        std::os::unix::fs::symlink(outside.join("dir"), dst.join("linked-dir")).unwrap();
        std::os::unix::fs::symlink(outside.join("file.md"), dst.join("linked-file.md")).unwrap();
        std::os::unix::fs::symlink(outside.join("dir"), dst.join("stale-link")).unwrap();

        mirror_tree(&src, &dst).unwrap();

        assert_eq!(
            fs::read_to_string(outside.join("dir/precious.md")).unwrap(),
            "precious"
        );
        assert!(!outside.join("dir/new.md").exists());
        assert_eq!(
            fs::read_to_string(outside.join("file.md")).unwrap(),
            "precious"
        );
        assert!(!dst.join("linked-dir").is_symlink());
        assert_eq!(
            fs::read_to_string(dst.join("linked-dir/new.md")).unwrap(),
            "new"
        );
        assert!(!dst.join("linked-file.md").is_symlink());
        assert!(dst.join("stale-link").symlink_metadata().is_err());
    }

    #[test]
    fn test_stage_files_no_stage() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.txt");
        fs::write(&file, "content").unwrap();

        let options = ArtifactsOptions {
            no_stage: true,
            ..Default::default()
        };
        let engine = ArtifactsEngine::with_options(dir.path(), options);
        let staged = engine.stage_files(&[file]).unwrap();
        assert!(staged.is_empty());
    }

    #[test]
    fn test_stage_files_empty_and_nonexistent() {
        let dir = tempdir().unwrap();
        let engine = ArtifactsEngine::new(dir.path());

        let staged_empty = engine.stage_files(&[]).unwrap();
        assert!(staged_empty.is_empty());

        let nonexistent = dir.path().join("does_not_exist.txt");
        let staged_nonexistent = engine.stage_files(&[nonexistent]).unwrap();
        assert!(staged_nonexistent.is_empty());
    }

    #[test]
    fn test_stage_files_hyphen_path_argument_injection_prevention() {
        let dir = tempdir().unwrap();
        let workspace = dir.path();

        let init = Command::new("git")
            .arg("init")
            .current_dir(workspace)
            .output();

        if let Ok(output) = init {
            if !output.status.success() {
                return;
            }
        } else {
            return;
        }

        let hyphen_file = workspace.join("--injection-test.txt");
        fs::write(&hyphen_file, "hyphen file content").unwrap();

        let engine = ArtifactsEngine::new(workspace);
        let staged = engine
            .stage_files(std::slice::from_ref(&hyphen_file))
            .unwrap();
        assert_eq!(staged, vec![hyphen_file]);

        let status_output = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(workspace)
            .output()
            .unwrap();
        let status_str = String::from_utf8_lossy(&status_output.stdout);
        assert!(
            status_str.contains("A  --injection-test.txt")
                || status_str.contains("A  \"--injection-test.txt\""),
            "Expected staged hyphen file in git status, got: {status_str}"
        );
    }

    #[test]
    fn test_stage_files_standard_file() {
        let dir = tempdir().unwrap();
        let workspace = dir.path();

        let init = Command::new("git")
            .arg("init")
            .current_dir(workspace)
            .output();

        if let Ok(output) = init {
            if !output.status.success() {
                return;
            }
        } else {
            return;
        }

        let normal_file = workspace.join("normal.txt");
        fs::write(&normal_file, "normal file content").unwrap();

        let engine = ArtifactsEngine::new(workspace);
        let staged = engine
            .stage_files(std::slice::from_ref(&normal_file))
            .unwrap();
        assert_eq!(staged, vec![normal_file]);

        let status_output = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(workspace)
            .output()
            .unwrap();
        let status_str = String::from_utf8_lossy(&status_output.stdout);
        assert!(
            status_str.contains("A  normal.txt"),
            "Expected staged normal file in git status, got: {status_str}"
        );
    }
}
