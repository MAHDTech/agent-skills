// cspell:words unpromoted
//! Skill static analysis and linting engine.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use typed_builder::TypedBuilder;
use walkdir::WalkDir;

use crate::error::Result;
use crate::models::{LintIssue, LintReport, LintSeverity, Skill, SkillCategory, SkillTree};
use crate::parser::{CodeFenceTracker, FenceTransition, SkillParser};

/// Configurable static analysis and linting engine for Agent Skills.
#[derive(Debug, Clone, Default, TypedBuilder)]
pub struct SkillLinter {
    /// Base repository root for relative path resolution and link target validation.
    #[builder(default, setter(into))]
    pub base_path: Option<PathBuf>,

    /// Whether to check relative file links against disk (default: true).
    #[builder(default = true)]
    pub check_relative_links: bool,

    /// Whether to check resources directory layout (default: true).
    #[builder(default = true)]
    pub check_resources: bool,
}

impl SkillLinter {
    /// Creates a new `SkillLinter` with default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a linter configured with a base repository directory.
    #[must_use]
    pub fn with_base_path(base_path: impl Into<PathBuf>) -> Self {
        Self::builder().base_path(Some(base_path.into())).build()
    }

    /// Lints a single in-memory [`Skill`] instance.
    #[must_use]
    pub fn lint_skill(&self, skill: &Skill) -> LintReport {
        let mut report = LintReport::new();

        Self::check_yaml_errors(skill, &mut report);
        if skill.vendor_source().is_some() {
            return report;
        }
        Self::check_frontmatter(skill, &mut report);
        Self::check_naming(skill, &mut report);
        Self::check_category(skill, &mut report);
        Self::check_archived_metadata(skill, &mut report);
        Self::check_em_dashes(&skill.raw, &skill.path, &mut report);
        self.check_links(skill, &mut report);
        Self::check_code_blocks(skill, &mut report);
        Self::check_headings(skill, &mut report);
        Self::check_frontmatter_slop(skill, &mut report);
        Self::check_content_slop(skill, &mut report);

        if self.check_resources
            && let Some(parent) = skill.path.parent()
        {
            self.check_resources_layout(parent, &skill.path, &mut report);
        }

        report
    }

    /// Parses and lints a skill file from disk at the specified path.
    pub fn lint_file(&self, path: impl AsRef<Path>) -> Result<LintReport> {
        let path_ref = path.as_ref();
        let parser = SkillParser::builder()
            .lenient(true)
            .load_resource_contents(true)
            .build();
        let skill = parser.parse_file_with_options(path_ref)?;
        Ok(self.lint_skill(&skill))
    }

    /// Lints a collection of skills and runs inter-skill cross-checks (such as duplicate name detection).
    #[must_use]
    pub fn lint_all(&self, skills: &[Skill]) -> LintReport {
        let mut aggregated = LintReport::new();

        for skill in skills {
            let report = self.lint_skill(skill);
            for issue in report.issues {
                aggregated.add(issue);
            }
        }

        Self::check_duplicate_names(skills, &mut aggregated);
        Self::check_archived_replaced_by(skills, &mut aggregated);
        Self::check_meta_skill_metadata(skills, &mut aggregated);
        Self::check_cross_references(skills, &mut aggregated);
        aggregated
    }

    /// Traverses a repository root directory, discovers all skills, and lints them.
    pub fn lint_repository(&self, root: impl AsRef<Path>) -> Result<LintReport> {
        let root_path = root.as_ref();
        let skills = SkillParser::discover_skills(root_path)?;
        let linter = Self::builder()
            .base_path(Some(root_path.to_path_buf()))
            .build();
        Ok(linter.lint_all(&skills))
    }

    // ------------------------------------------------------------------------
    // Rule Checkers
    // ------------------------------------------------------------------------

    fn check_yaml_errors(skill: &Skill, report: &mut LintReport) {
        if let Some(ref err) = skill.yaml_error {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("frontmatter-syntax")
                    .message(format!("Frontmatter YAML syntax error: {err}"))
                    .severity(LintSeverity::Error)
                    .build(),
            );
        }
    }

    fn check_frontmatter(skill: &Skill, report: &mut LintReport) {
        let fm = &skill.frontmatter;

        if fm.name.trim().is_empty() {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("frontmatter-required")
                    .message("Missing or empty mandatory frontmatter field 'name'")
                    .severity(LintSeverity::Error)
                    .build(),
            );
        } else if fm.name.len() > 64 {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("frontmatter-limits")
                    .message(format!(
                        "Skill name length ({}) exceeds maximum 64 characters",
                        fm.name.len()
                    ))
                    .severity(LintSeverity::Error)
                    .build(),
            );
        }

        if fm.description.trim().is_empty() {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("frontmatter-required")
                    .message("Missing or empty mandatory frontmatter field 'description'")
                    .severity(LintSeverity::Error)
                    .build(),
            );
        } else if fm.description.len() > 1024 {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("frontmatter-limits")
                    .message(format!(
                        "Skill description length ({}) exceeds maximum 1024 characters",
                        fm.description.len()
                    ))
                    .severity(LintSeverity::Error)
                    .build(),
            );
        }
    }

    fn check_naming(skill: &Skill, report: &mut LintReport) {
        let name = &skill.frontmatter.name;

        // Check directory matching
        if !skill.dir_name.is_empty() && skill.dir_name != "." && name != &skill.dir_name {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("naming-dir-mismatch")
                    .message(format!(
                        "Skill name '{name}' does not match enclosing directory name '{}'",
                        skill.dir_name
                    ))
                    .severity(LintSeverity::Error)
                    .build(),
            );
        }

        // Check kebab-case pattern
        let is_valid_kebab = !name.is_empty()
            && !name.starts_with('-')
            && !name.ends_with('-')
            && !name.contains("--")
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

        if !is_valid_kebab && !name.is_empty() {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("naming-kebab-case")
                    .message(format!(
                        "Skill name '{name}' must be lowercase kebab-case (e.g. 'my-skill-name')"
                    ))
                    .severity(LintSeverity::Error)
                    .build(),
            );
        }

        // Check reserved words
        let lower = name.to_ascii_lowercase();
        if lower.contains("anthropic") || lower.contains("claude") {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("naming-no-reserved")
                    .message(format!(
                        "Skill name '{name}' cannot contain reserved words 'anthropic' or 'claude'"
                    ))
                    .severity(LintSeverity::Error)
                    .build(),
            );
        }
    }

    fn check_category(skill: &Skill, report: &mut LintReport) {
        if let SkillCategory::Custom(ref cat) = skill.category {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .rule("valid-category")
                    .message(format!("Unrecognized or custom skill category '{cat}'"))
                    .severity(LintSeverity::Warning)
                    .build(),
            );
        }
    }

    fn check_archived_metadata(skill: &Skill, report: &mut LintReport) {
        match skill.tree {
            SkillTree::Archive => {
                if let Some(ref date_str) = skill.archived {
                    if chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d").is_err() {
                        report.add(
                            LintIssue::builder()
                                .file(skill.path.clone())
                                .rule("archived-metadata")
                                .message(format!(
                                    "Invalid archived date '{date_str}': expected ISO format YYYY-MM-DD"
                                ))
                                .severity(LintSeverity::Error)
                                .build(),
                        );
                    }
                } else {
                    report.add(
                        LintIssue::builder()
                            .file(skill.path.clone())
                            .rule("archived-metadata")
                            .message("Archived skill must declare 'metadata.archived' ISO date string (YYYY-MM-DD)")
                            .severity(LintSeverity::Error)
                            .build(),
                    );
                }
            }
            SkillTree::Live => {
                if skill.archived.is_some() {
                    report.add(
                        LintIssue::builder()
                            .file(skill.path.clone())
                            .rule("archived-metadata")
                            .message("Live skill must not declare 'metadata.archived'; retired skills belong under skills-archive/")
                            .severity(LintSeverity::Error)
                            .build(),
                    );
                }
            }
        }
    }

    /// Checks text content for prohibited Unicode U+2014 em-dash characters.
    pub fn check_em_dashes(content: &str, file: &Path, report: &mut LintReport) {
        for (line_num, line) in (1..).zip(content.split('\n')) {
            if line.contains('\u{2014}') {
                for (col_num, c) in (1..).zip(line.chars()) {
                    if c == '\u{2014}' {
                        report.add(
                            LintIssue::builder()
                                .file(file.to_path_buf())
                                .line(Some(line_num))
                                .column(Some(col_num))
                                .rule("no-em-dashes")
                                .message(
                                    "Contains em-dash (Unicode U+2014). Never use em-dashes. Use hyphens ('-'), colons, commas, or parentheses instead."
                                )
                                .severity(LintSeverity::Error)
                                .build(),
                        );
                    }
                }
            }
        }
    }

    fn check_links(&self, skill: &Skill, report: &mut LintReport) {
        let stripped = Self::strip_code_blocks(&skill.content);

        for (line_num, line) in (1..).zip(stripped.split('\n')) {
            // Check absolute file links: file:/// or absolute paths
            if line.contains("file:///") || line.contains("file://") {
                report.add(
                    LintIssue::builder()
                        .file(skill.path.clone())
                        .line(Some(line_num))
                        .rule("no-absolute-file-links")
                        .message(
                            "Absolute 'file://' links are prohibited. Use relative repository paths instead."
                        )
                        .severity(LintSeverity::Error)
                        .build(),
                );
            }

            // Check relative links if disk checking is enabled
            if self.check_relative_links
                && let Some(parent) = skill.path.parent()
            {
                let base_dir = if let Some(ref base) = self.base_path {
                    base.join(parent)
                } else {
                    parent.to_path_buf()
                };

                Self::scan_relative_links(line, line_num, skill, &base_dir, report);
            }
        }
    }

    fn scan_relative_links(
        line: &str,
        line_num: usize,
        skill: &Skill,
        base_dir: &Path,
        report: &mut LintReport,
    ) {
        let mut remaining = line;

        while let Some(start_bracket) = remaining.find('[') {
            let after_bracket = &remaining[start_bracket + 1..];
            if let Some(close_bracket) = after_bracket.find(']') {
                let after_close = &after_bracket[close_bracket + 1..];
                if after_close.starts_with('(')
                    && let Some(close_paren) = after_close.find(')')
                {
                    let link_target = after_close[1..close_paren].trim();

                    if !link_target.is_empty()
                        && !link_target.starts_with("http://")
                        && !link_target.starts_with("https://")
                        && !link_target.starts_with("mailto:")
                        && !link_target.starts_with('#')
                        && !link_target.starts_with('/')
                        && !link_target.starts_with("@/")
                    {
                        let clean_target = link_target.split('#').next().unwrap_or(link_target);
                        if !clean_target.is_empty() {
                            let target_path = base_dir.join(clean_target);
                            if target_path.exists() {
                                Self::check_auto_resource_link(
                                    clean_target,
                                    line_num,
                                    skill,
                                    report,
                                );
                            } else {
                                report.add(
                                    LintIssue::builder()
                                        .file(skill.path.clone())
                                        .line(Some(line_num))
                                        .rule("broken-relative-links")
                                        .message(format!(
                                            "Broken relative link: referenced file '{clean_target}' does not exist on disk"
                                        ))
                                        .severity(LintSeverity::Error)
                                        .build(),
                                );
                            }
                        }
                    }

                    remaining = &after_close[close_paren + 1..];
                    continue;
                }
            }
            remaining = after_bracket;
        }
    }

    fn check_auto_resource_link(
        clean_target: &str,
        line_num: usize,
        skill: &Skill,
        report: &mut LintReport,
    ) {
        if skill.tree != SkillTree::Live {
            return;
        }
        let normalized = clean_target.strip_prefix("./").unwrap_or(clean_target);
        if normalized == "resources/auto" || normalized.starts_with("resources/auto/") {
            report.add(
                LintIssue::builder()
                    .file(skill.path.clone())
                    .line(Some(line_num))
                    .rule("fragile-auto-resource-link")
                    .message(format!(
                        "Fragile relative link to auto-downloaded resource '{clean_target}': reference 'resources/auto/' via inline code or directory search instead of Markdown links"
                    ))
                    .severity(LintSeverity::Warning)
                    .build(),
            );
        }
    }

    fn check_code_blocks(skill: &Skill, report: &mut LintReport) {
        let mut fence_tracker = CodeFenceTracker::new();

        for (line_num, line) in (1..).zip(skill.content.split('\n')) {
            if let FenceTransition::Opened {
                marker,
                info_string,
                ..
            } = fence_tracker.observe_line(line)
                && info_string.is_empty()
            {
                report.add(
                    LintIssue::builder()
                        .file(skill.path.clone())
                        .line(Some(line_num))
                        .rule("fenced-code-blocks")
                        .message(format!(
                            "Fenced code block opening with '{marker}' is missing a language identifier"
                        ))
                        .severity(LintSeverity::Warning)
                        .build(),
                );
            }
        }
    }

    fn check_resources_layout(&self, skill_dir: &Path, skill_path: &Path, report: &mut LintReport) {
        let full_skill_dir = if let Some(ref base) = self.base_path {
            base.join(skill_dir)
        } else {
            skill_dir.to_path_buf()
        };

        let resources_dir = full_skill_dir.join("resources");
        if !resources_dir.exists() || !resources_dir.is_dir() {
            return;
        }

        // Scan direct entries inside `resources/`
        let Ok(entries) = fs::read_dir(&resources_dir) else {
            return;
        };

        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name().to_string_lossy().to_string();

            // Ignore hidden files like .gitkeep
            if name.starts_with('.') {
                continue;
            }

            if file_type.is_file() {
                report.add(
                    LintIssue::builder()
                        .file(skill_path.to_path_buf())
                        .rule("resources-folder-structure")
                        .message(format!(
                            "Loose file '{name}' found directly in 'resources/'. All resource files must be placed in 'resources/auto/' or 'resources/manual/'."
                        ))
                        .severity(LintSeverity::Error)
                        .build(),
                );
            } else if file_type.is_dir() && name != "auto" && name != "manual" {
                report.add(
                    LintIssue::builder()
                        .file(skill_path.to_path_buf())
                        .rule("resources-folder-structure")
                        .message(format!(
                            "Disallowed directory 'resources/{name}/'. Only 'resources/auto/' and 'resources/manual/' are permitted."
                        ))
                        .severity(LintSeverity::Error)
                        .build(),
                );
            }
        }

        // Walk only `resources/manual/` for forbidden index filenames and em-dashes.
        // `resources/auto/` holds third-party fetched documentation outside repository
        // control and is exempt from resource linting.
        let manual_dir = resources_dir.join("manual");
        if !manual_dir.is_dir() {
            return;
        }

        for entry in WalkDir::new(&manual_dir).follow_links(false) {
            let Ok(entry) = entry else { continue };

            if entry.file_type().is_file() {
                let file_name = entry.file_name().to_string_lossy();
                let lower_name = file_name.to_ascii_lowercase();

                if lower_name == "index.md" || lower_name == "_index.md" {
                    report.add(
                        LintIssue::builder()
                            .file(skill_path.to_path_buf())
                            .rule("resources-folder-structure")
                            .message(format!(
                                "Resource file '{file_name}' is forbidden to prevent site indexing collisions."
                            ))
                            .severity(LintSeverity::Error)
                            .build(),
                    );
                }

                if let Ok(content) = fs::read_to_string(entry.path()) {
                    Self::check_em_dashes(&content, entry.path(), report);
                }
            }
        }
    }

    fn check_duplicate_names(skills: &[Skill], report: &mut LintReport) {
        let mut names_map: HashMap<&str, Vec<&Skill>> = HashMap::new();

        for skill in skills {
            names_map.entry(&skill.dir_name).or_default().push(skill);
        }

        for (name, skill_group) in names_map {
            if skill_group.len() > 1 {
                let has_live = skill_group.iter().any(|s| s.tree == SkillTree::Live);
                let has_archive = skill_group.iter().any(|s| s.tree == SkillTree::Archive);
                let paths_str = skill_group
                    .iter()
                    .map(|s| s.path.to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");

                if has_live && has_archive {
                    report.add(
                        LintIssue::builder()
                            .file(skill_group[0].path.clone())
                            .rule("duplicate-skill-names")
                            .message(format!(
                                "Duplicate skill name '{name}' detected across trees (live and archive): [{paths_str}]"
                            ))
                            .severity(LintSeverity::Error)
                            .build(),
                    );
                } else {
                    let promoted_count = skill_group.iter().filter(|s| s.promoted).count();
                    if promoted_count > 1 {
                        report.add(
                            LintIssue::builder()
                                .file(skill_group[0].path.clone())
                                .rule("duplicate-skill-names")
                                .message(format!(
                                    "Duplicate skill name '{name}' detected across promoted categories: [{paths_str}]"
                                ))
                                .severity(LintSeverity::Error)
                                .build(),
                        );
                    } else {
                        report.add(
                            LintIssue::builder()
                                .file(skill_group[0].path.clone())
                                .rule("duplicate-skill-names")
                                .message(format!(
                                    "Duplicate skill name '{name}' detected between promoted and lifecycle categories: [{paths_str}]"
                                ))
                                .severity(LintSeverity::Warning)
                                .build(),
                        );
                    }
                }
            }
        }
    }

    fn check_archived_replaced_by(skills: &[Skill], report: &mut LintReport) {
        let mut catalog: HashMap<&str, &Skill> = HashMap::new();
        for skill in skills {
            catalog.insert(&skill.dir_name, skill);
            catalog.insert(skill.name(), skill);
        }

        for skill in skills {
            if skill.tree != SkillTree::Archive {
                continue;
            }

            if let Some(ref replaced_by) = skill.replaced_by {
                if let Some(target) = catalog.get(replaced_by.as_str()) {
                    if target.tree != SkillTree::Live {
                        report.add(
                            LintIssue::builder()
                                .file(skill.path.clone())
                                .rule("archived-replaced-by")
                                .message(format!(
                                    "Archived skill replaces with archived skill '{replaced_by}'; replacement must be a live promoted skill"
                                ))
                                .severity(LintSeverity::Error)
                                .build(),
                        );
                    } else if !target.promoted {
                        report.add(
                            LintIssue::builder()
                                .file(skill.path.clone())
                                .rule("archived-replaced-by")
                                .message(format!(
                                    "Archived skill replaces with unpromoted skill '{replaced_by}'; replacement must be a live promoted skill"
                                ))
                                .severity(LintSeverity::Error)
                                .build(),
                        );
                    }
                } else {
                    report.add(
                        LintIssue::builder()
                            .file(skill.path.clone())
                            .rule("archived-replaced-by")
                            .message(format!(
                                "Archived skill replaces with unknown skill '{replaced_by}'"
                            ))
                            .severity(LintSeverity::Error)
                            .build(),
                    );
                }
            }
        }
    }

    fn check_meta_skill_metadata(skills: &[Skill], report: &mut LintReport) {
        let live_catalog: HashMap<&str, &Skill> = skills
            .iter()
            .filter(|s| s.tree == SkillTree::Live && s.promoted)
            .map(|s| (s.name(), s))
            .collect();

        for skill in skills {
            if skill.tree == SkillTree::Archive || skill.vendor_source().is_some() {
                continue;
            }
            Self::validate_meta_skill_entry(skill, &live_catalog, report);
        }
    }

    fn validate_meta_skill_entry(
        skill: &Skill,
        live_catalog: &HashMap<&str, &Skill>,
        report: &mut LintReport,
    ) {
        let kind = skill.frontmatter.metadata_str("kind");
        let requires = skill.frontmatter.metadata_str("requires");
        if kind.is_none() && requires.is_none() {
            return;
        }

        if let Some(kind_val) = kind
            && kind_val != "meta"
        {
            Self::add_meta_skill_error(
                skill,
                format!("Unsupported metadata.kind '{kind_val}'; expected 'meta'"),
                report,
            );
            return;
        }

        if kind != Some("meta") {
            Self::add_meta_skill_error(
                skill,
                "Skill declares 'metadata.requires' without 'metadata.kind: meta'".to_string(),
                report,
            );
            return;
        }

        if skill.group().is_none() {
            Self::add_meta_skill_error(
                skill,
                "Meta-skill must declare 'metadata.group' matching its required sibling skills"
                    .to_string(),
                report,
            );
        }

        let deps: Vec<&str> = requires
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .collect();
        if deps.is_empty() {
            Self::add_meta_skill_error(
                skill,
                "Meta-skill ('metadata.kind: meta') must list required sibling skills in 'metadata.requires'"
                    .to_string(),
                report,
            );
            return;
        }

        let mut seen = std::collections::HashSet::new();
        for dep in deps {
            Self::validate_meta_skill_requirement(skill, dep, &mut seen, live_catalog, report);
        }
    }

    fn validate_meta_skill_requirement<'a>(
        skill: &Skill,
        dep: &'a str,
        seen: &mut std::collections::HashSet<&'a str>,
        live_catalog: &HashMap<&str, &Skill>,
        report: &mut LintReport,
    ) {
        if !seen.insert(dep) {
            Self::add_meta_skill_error(
                skill,
                format!("Duplicate entry '{dep}' in 'metadata.requires'"),
                report,
            );
            return;
        }
        if dep == skill.name() || dep == skill.dir_name {
            Self::add_meta_skill_error(
                skill,
                format!(
                    "Meta-skill '{}' cannot list itself in 'metadata.requires'",
                    skill.name()
                ),
                report,
            );
            return;
        }
        let Some(&target) = live_catalog.get(dep) else {
            Self::add_meta_skill_error(
                skill,
                format!(
                    "Meta-skill '{}' requires '{dep}', which does not resolve to a live promoted skill",
                    skill.name()
                ),
                report,
            );
            return;
        };
        if skill.group().is_some() && target.group() != skill.group() {
            Self::add_meta_skill_error(
                skill,
                format!(
                    "Meta-skill '{}' (group: {}) requires '{dep}' (group: {}): required skills must share the same 'metadata.group'",
                    skill.name(),
                    skill.group().unwrap_or("none"),
                    target.group().unwrap_or("none"),
                ),
                report,
            );
        }
    }

    fn add_meta_skill_error(skill: &Skill, message: String, report: &mut LintReport) {
        report.add(
            LintIssue::builder()
                .file(skill.path.clone())
                .rule("meta-skill-metadata")
                .message(message)
                .severity(LintSeverity::Error)
                .build(),
        );
    }

    fn check_cross_references(skills: &[Skill], report: &mut LintReport) {
        let mut catalog: HashMap<&str, &Skill> = HashMap::new();
        for skill in skills {
            catalog.insert(&skill.dir_name, skill);
            catalog.insert(skill.name(), skill);
        }

        for source in skills {
            // Archived skills and universal router are exempt as sources
            if source.tree == SkillTree::Archive
                || source.vendor_source().is_some()
                || source.name() == "skill-router"
                || source.dir_name == "skill-router"
            {
                continue;
            }

            let mut fence_tracker = CodeFenceTracker::new();

            for (line_idx, raw_line) in source.content.lines().enumerate() {
                let line_num = line_idx + 1;

                // Skip fenced code blocks
                if fence_tracker.observe_line(raw_line) != FenceTransition::Outside {
                    continue;
                }

                Self::scan_slash_commands(raw_line, line_num, source, &catalog, report);
                Self::scan_cross_reference_links(raw_line, line_num, source, &catalog, report);
            }
        }
    }

    fn is_preceded_by_http_method(prefix: &str) -> bool {
        let trimmed = prefix.trim_end();
        if trimmed.len() == prefix.len() {
            return false;
        }
        let token = trimmed
            .rsplit(|c: char| c.is_whitespace() || matches!(c, '`' | '"' | '\'' | '(' | '['))
            .next()
            .unwrap_or("");
        matches!(
            token,
            "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS"
        )
    }

    fn scan_slash_commands(
        raw_line: &str,
        line_num: usize,
        source: &Skill,
        catalog: &HashMap<&str, &Skill>,
        report: &mut LintReport,
    ) {
        let char_indices: Vec<(usize, char)> = raw_line.char_indices().collect();
        for i in 0..char_indices.len() {
            let (byte_pos, c) = char_indices[i];
            if c != '/' {
                continue;
            }

            // Check preceding character boundary
            if i > 0 {
                let (_, prev_c) = char_indices[i - 1];
                if prev_c.is_ascii_alphanumeric()
                    || prev_c == '_'
                    || prev_c == '.'
                    || prev_c == '/'
                    || prev_c == '-'
                    || Self::is_preceded_by_http_method(&raw_line[..byte_pos])
                {
                    continue;
                }
            }

            // Collect candidate kebab-case name
            let mut end = i + 1;
            while end < char_indices.len() {
                let (_, next_c) = char_indices[end];
                if next_c.is_ascii_lowercase() || next_c.is_ascii_digit() || next_c == '-' {
                    end += 1;
                } else {
                    break;
                }
            }

            if end <= i + 1 {
                continue;
            }

            let start_byte = char_indices[i + 1].0;
            let end_byte = if end < char_indices.len() {
                char_indices[end].0
            } else {
                raw_line.len()
            };
            let candidate_name = &raw_line[start_byte..end_byte];
            let clean_name = candidate_name.trim_end_matches('-');

            // Check succeeding character boundary
            if end < char_indices.len() {
                let (_, next_c) = char_indices[end];
                if next_c.is_ascii_alphanumeric() || next_c == '_' || next_c == '.' || next_c == '/'
                {
                    continue;
                }
            }

            if let Some(&target) = catalog.get(clean_name) {
                Self::validate_cross_reference(source, target, clean_name, line_num, report);
            }
        }
    }

    fn scan_cross_reference_links(
        raw_line: &str,
        line_num: usize,
        source: &Skill,
        catalog: &HashMap<&str, &Skill>,
        report: &mut LintReport,
    ) {
        let mut remaining = raw_line;
        while let Some(open_bracket) = remaining.find('[') {
            let after_open = &remaining[open_bracket + 1..];
            if let Some(close_bracket) = after_open.find(']') {
                let after_close = &after_open[close_bracket + 1..];
                if after_close.starts_with('(')
                    && let Some(close_paren) = after_close.find(')')
                {
                    let link_url = after_close[1..close_paren].trim();
                    if !link_url.starts_with("http://")
                        && !link_url.starts_with("https://")
                        && !link_url.starts_with('#')
                        && !link_url.starts_with("mailto:")
                    {
                        let clean_url = link_url
                            .split('#')
                            .next()
                            .unwrap_or(link_url)
                            .split('?')
                            .next()
                            .unwrap_or(link_url);
                        let path_obj = Path::new(clean_url);

                        // Check if link target is a skill file or contains a skill directory
                        for comp in path_obj.components() {
                            let name_str = comp.as_os_str().to_string_lossy();
                            let clean_name = name_str.as_ref();
                            if let Some(&target) = catalog.get(clean_name)
                                && target.dir_name != source.dir_name
                                && target.name() != source.name()
                            {
                                Self::validate_cross_reference(
                                    source, target, clean_name, line_num, report,
                                );
                                break;
                            }
                        }
                    }
                    remaining = &after_close[close_paren + 1..];
                    continue;
                }
            }
            remaining = after_open;
        }
    }

    fn validate_cross_reference(
        source: &Skill,
        target: &Skill,
        target_name: &str,
        line_num: usize,
        report: &mut LintReport,
    ) {
        // Self-reference is valid
        if source.dir_name == target.dir_name || source.name() == target.name() {
            return;
        }

        // Live skills may never reference archived skills
        if target.tree == SkillTree::Archive {
            report.add(
                LintIssue::builder()
                    .file(source.path.clone())
                    .line(Some(line_num))
                    .rule("cross-reference-group")
                    .message(format!(
                        "Forbidden cross-reference to archived skill '{target_name}' from live skill '{}'",
                        source.name()
                    ))
                    .severity(LintSeverity::Error)
                    .build(),
            );
            return;
        }

        // Must share identical metadata.group
        let src_grp = source.group();
        let tgt_grp = target.group();

        if src_grp.is_none() || tgt_grp.is_none() || src_grp != tgt_grp {
            report.add(
                LintIssue::builder()
                    .file(source.path.clone())
                    .line(Some(line_num))
                    .rule("cross-reference-group")
                    .message(format!(
                        "Forbidden cross-reference from '{}' (group: {}) to '{target_name}' (group: {}): skills are self-contained by default and may only reference skills in the same declared 'metadata.group'",
                        source.name(),
                        src_grp.unwrap_or("none"),
                        tgt_grp.unwrap_or("none"),
                    ))
                    .severity(LintSeverity::Error)
                    .build(),
            );
        }
    }

    fn check_headings(skill: &Skill, report: &mut LintReport) {
        let mut in_frontmatter = false;
        let stripped = Self::strip_code_blocks(&skill.raw);

        for (line_num, line) in (1..).zip(stripped.split('\n')) {
            let trimmed = line.trim();

            if line_num == 1 && trimmed == "---" {
                in_frontmatter = true;
                continue;
            }

            if in_frontmatter {
                if trimmed == "---" {
                    in_frontmatter = false;
                }
                continue;
            }

            if trimmed.starts_with('#') && (trimmed.contains("**") || trimmed.contains("__")) {
                report.add(
                    LintIssue::builder()
                        .file(skill.path.clone())
                        .line(Some(line_num))
                        .rule("heading-formatting")
                        .message(
                            "Heading contains bold markup ('**' or '__'). Headings must use plain text sentence case without bold formatting."
                        )
                        .severity(LintSeverity::Error)
                        .build(),
                );
            }
        }
    }

    fn check_frontmatter_slop(skill: &Skill, report: &mut LintReport) {
        const FORBIDDEN_PREFIXES: &[&str] = &[
            "this skill provides",
            "expert guidance",
            "expert reference",
            "comprehensive guide",
            "a comprehensive",
        ];
        const FORBIDDEN_WORDS: &[&str] = &[
            "comprehensive",
            "delve",
            "seamlessly",
            "furthermore",
            "utilize",
            "utilizes",
            "utilized",
        ];

        let desc = skill.frontmatter.description.trim();
        if desc.is_empty() {
            return;
        }

        for &prefix in FORBIDDEN_PREFIXES {
            if Self::starts_with_case_insensitive(desc, prefix) {
                report.add(
                    LintIssue::builder()
                        .file(skill.path.clone())
                        .rule("frontmatter-slop")
                        .message(format!(
                            "Skill description contains AI slop/puffery opener '{prefix}'. Lead directly with an imperative capability verb phrase (e.g. 'Build...', 'Audit...', 'Manage...')."
                        ))
                        .severity(LintSeverity::Error)
                        .build(),
                );
                return;
            }
        }

        for &word in FORBIDDEN_WORDS {
            if Self::contains_word(desc, word) {
                report.add(
                    LintIssue::builder()
                        .file(skill.path.clone())
                        .rule("frontmatter-slop")
                        .message(format!(
                            "Skill description contains AI slop word '{word}'. Use direct, plain language without corporate or AI puffery."
                        ))
                        .severity(LintSeverity::Error)
                        .build(),
                );
            }
        }
    }

    fn check_content_slop(skill: &Skill, report: &mut LintReport) {
        const FORBIDDEN_WORDS: &[&str] = &[
            "seamlessly",
            "furthermore",
            "utilize",
            "utilizes",
            "utilized",
            "delve",
            "delves",
            "delving",
        ];
        const FORBIDDEN_PHRASES: &[&str] =
            &["testament to", "pivotal moment", "evolving landscape"];

        if skill.tree != SkillTree::Live
            || skill.name() == "unslop"
            || skill.name() == "skill-creator"
        {
            return;
        }

        let mut in_frontmatter = false;
        let stripped = Self::strip_code_blocks(&skill.raw);

        for (line_num, line) in (1..).zip(stripped.split('\n')) {
            let trimmed = line.trim();

            if line_num == 1 && trimmed == "---" {
                in_frontmatter = true;
                continue;
            }

            if in_frontmatter {
                if trimmed == "---" {
                    in_frontmatter = false;
                }
                continue;
            }

            for &word in FORBIDDEN_WORDS {
                if Self::contains_word(trimmed, word) {
                    report.add(
                        LintIssue::builder()
                            .file(skill.path.clone())
                            .line(Some(line_num))
                            .rule("no-slop-content")
                            .message(format!(
                                "Line contains AI slop word '{word}'. Replace with plain, direct operational instructions."
                            ))
                            .severity(LintSeverity::Error)
                            .build(),
                    );
                }
            }

            for &phrase in FORBIDDEN_PHRASES {
                if trimmed.to_ascii_lowercase().contains(phrase) {
                    report.add(
                        LintIssue::builder()
                            .file(skill.path.clone())
                            .line(Some(line_num))
                            .rule("no-slop-content")
                            .message(format!(
                                "Line contains AI slop phrase '{phrase}'. Replace with plain, direct operational instructions."
                            ))
                            .severity(LintSeverity::Error)
                            .build(),
                    );
                }
            }
        }
    }

    fn starts_with_case_insensitive(text: &str, prefix: &str) -> bool {
        text.trim()
            .to_ascii_lowercase()
            .starts_with(&prefix.to_ascii_lowercase())
    }

    fn contains_word(text: &str, word: &str) -> bool {
        let lower_text = text.to_ascii_lowercase();
        let lower_word = word.to_ascii_lowercase();
        let word_len = lower_word.len();

        let mut start = 0;
        while let Some(pos) = lower_text[start..].find(&lower_word) {
            let abs_pos = start + pos;
            let before_ok = lower_text[..abs_pos]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_' && c != '-');

            let after_pos = abs_pos + word_len;
            let after_ok = lower_text[after_pos..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_' && c != '-');

            if before_ok && after_ok {
                return true;
            }

            start = abs_pos + word_len;
        }

        false
    }

    fn strip_code_blocks(content: &str) -> String {
        let mut result = String::with_capacity(content.len());
        let mut fence_tracker = CodeFenceTracker::new();

        for line in content.split('\n') {
            if fence_tracker.observe_line(line) != FenceTransition::Outside {
                result.push('\n');
                continue;
            }

            // Strip inline backtick code spans
            let mut stripped_line = String::with_capacity(line.len());
            let mut in_inline = false;
            for c in line.chars() {
                if c == '`' {
                    in_inline = !in_inline;
                    stripped_line.push(' ');
                } else if in_inline {
                    stripped_line.push(' ');
                } else {
                    stripped_line.push(c);
                }
            }

            result.push_str(&stripped_line);
            result.push('\n');
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::SkillFrontmatter;

    fn make_skill(name: &str, body: &str) -> Skill {
        let raw = format!("---\nname: {name}\ndescription: Build and verify {name}.\n---\n{body}");
        Skill::builder()
            .path(PathBuf::from(format!("skills/engineering/{name}/SKILL.md")))
            .dir_name(name)
            .category(SkillCategory::Engineering)
            .promoted(true)
            .tree(SkillTree::Live)
            .frontmatter(
                SkillFrontmatter::builder()
                    .name(name)
                    .description(format!("Build and verify {name}."))
                    .build(),
            )
            .content(body.to_string())
            .raw(raw)
            .build()
    }

    #[test]
    fn test_check_code_blocks_nested_four_backticks_no_false_positive() {
        let body = "\
# Nested Example

````markdown
Here is an inner code block:

```rust
fn main() {}
```

And markdown text between inner blocks.

```bash
echo ok
```
````
";
        let skill = make_skill("nested-example", body);
        let linter = SkillLinter::builder()
            .check_relative_links(false)
            .check_resources(false)
            .build();
        let report = linter.lint_skill(&skill);
        assert!(
            report.issues.is_empty(),
            "Expected zero lint issues for nested 4-backtick code block, got: {:?}",
            report.issues
        );
    }

    #[test]
    fn test_check_code_blocks_bare_four_backtick_and_tilde_warns_full_marker() {
        let body = "\
# Bare Fences

````
inside four backticks
````

~~~~
inside four tildes
~~~~
";
        let skill = make_skill("bare-fences", body);
        let linter = SkillLinter::builder()
            .check_relative_links(false)
            .check_resources(false)
            .build();
        let report = linter.lint_skill(&skill);
        let code_issues: Vec<_> = report
            .issues
            .iter()
            .filter(|i| i.rule == "fenced-code-blocks")
            .collect();
        assert_eq!(code_issues.len(), 2);
        assert!(
            code_issues[0]
                .message
                .contains("opening with '````' is missing a language identifier")
        );
        assert!(
            code_issues[1]
                .message
                .contains("opening with '~~~~' is missing a language identifier")
        );
    }

    #[test]
    fn test_strip_code_blocks_and_downstream_rules_with_nested_fences() {
        let file_url = format!("{}///tmp/example.md", "file:");
        let body = format!(
            "\
# Clean Outer Skill

````markdown
```rust
let x = 1;
```

# **Bold Heading Inside Outer Fence**
See [local]({file_url}) and [missing](./does-not-exist.md).
This line has seamlessly and delve and /other-skill and [other](../other-skill/SKILL.md).
````
"
        );
        let skill = make_skill("source-skill", &body);
        let other = make_skill("other-skill", "# Other\nContent.");
        let linter = SkillLinter::builder()
            .check_relative_links(true)
            .check_resources(false)
            .build();
        let report = linter.lint_all(&[skill, other]);
        assert!(
            report.issues.is_empty(),
            "Expected zero downstream false positives inside 4-backtick block, got: {:?}",
            report.issues
        );
    }

    #[test]
    fn test_mismatched_fence_chars_and_info_string_on_closing_fence() {
        let file_url = format!("{}///tmp/inside.md", "file:");
        let body = format!(
            "\
# Fence Rules

~~~bash
echo start
```
# **Still Inside Tilde Block**
{file_url}
~~~

```rust
let a = 1;
```other
# **Still Inside Backtick Block Because Closing Fence Has Info String**
{file_url}
```
"
        );
        let skill = make_skill("fence-rules", &body);
        let linter = SkillLinter::builder()
            .check_relative_links(false)
            .check_resources(false)
            .build();
        let report = linter.lint_skill(&skill);
        assert!(
            report.issues.is_empty(),
            "Expected mismatched fence char and closing info string not to close block, got: {:?}",
            report.issues
        );
    }

    #[test]
    fn test_auto_resources_are_exempt_from_linting() {
        let dir = tempfile::tempdir().unwrap();
        let skill_dir = dir.path().join("skills/tooling/sample-tool");
        let auto_dir = skill_dir.join("resources/auto");
        fs::create_dir_all(&auto_dir).unwrap();
        fs::write(
            auto_dir.join("raw-page.md"),
            "<!doctype html>\n<html lang=\"en\"><head></head><body>SPA \u{2014} shell</body></html>\n",
        )
        .unwrap();
        fs::write(
            auto_dir.join("cargo-man.md"),
            "# cargo-doc(1)\n\n{{#options}}\n{{> section-features }}\n",
        )
        .unwrap();
        fs::write(auto_dir.join("index.md"), "# Upstream index\n").unwrap();

        let skill = Skill::builder()
            .path(PathBuf::from("skills/tooling/sample-tool/SKILL.md"))
            .dir_name("sample-tool")
            .category(SkillCategory::Tooling)
            .promoted(true)
            .tree(SkillTree::Live)
            .frontmatter(
                SkillFrontmatter::builder()
                    .name("sample-tool")
                    .description("Run sample tool commands.")
                    .build(),
            )
            .content("# Sample Tool\n\nBody.\n".to_string())
            .raw("---\nname: sample-tool\ndescription: Run sample tool commands.\n---\n# Sample Tool\n\nBody.\n".to_string())
            .build();

        let linter = SkillLinter::with_base_path(dir.path());
        let report = linter.lint_skill(&skill);
        assert!(
            report.issues.is_empty(),
            "Auto-downloaded resources should not produce lint issues, got: {:?}",
            report.issues
        );
    }

    fn build_meta_test_skill(name: &str, metadata: HashMap<String, String>) -> Skill {
        let group = metadata.get("group").cloned();
        Skill::builder()
            .path(PathBuf::from(format!("skills/github/{name}/SKILL.md")))
            .dir_name(name)
            .category(SkillCategory::Github)
            .promoted(true)
            .tree(SkillTree::Live)
            .group(group)
            .frontmatter(
                SkillFrontmatter::builder()
                    .name(name)
                    .description("GitHub workflow helper for testing.")
                    .metadata(metadata)
                    .build(),
            )
            .content("# Test Skill\n\nBody.\n".to_string())
            .raw(format!(
                "---\nname: {name}\ndescription: GitHub workflow helper for testing.\n---\n# Test Skill\n\nBody.\n"
            ))
            .build()
    }

    #[test]
    fn test_meta_skill_metadata_accepts_valid_same_group_dependencies() {
        let leaf = build_meta_test_skill(
            "gh-author-pr",
            HashMap::from([("group".to_string(), "github".to_string())]),
        );
        let meta = build_meta_test_skill(
            "ship-it",
            HashMap::from([
                ("group".to_string(), "github".to_string()),
                ("kind".to_string(), "meta".to_string()),
                ("requires".to_string(), "gh-author-pr".to_string()),
            ]),
        );

        let report = SkillLinter::new().lint_all(&[leaf, meta]);
        assert!(
            report
                .issues
                .iter()
                .all(|i| i.rule != "meta-skill-metadata"),
            "Valid meta-skill should not fail meta-skill-metadata: {:?}",
            report.issues
        );
    }

    #[test]
    fn test_meta_skill_metadata_rejects_invalid_declarations() {
        let same_group = build_meta_test_skill(
            "gh-author-pr",
            HashMap::from([("group".to_string(), "github".to_string())]),
        );
        let other_group = build_meta_test_skill(
            "code-review",
            HashMap::from([("group".to_string(), "review".to_string())]),
        );
        let bad_kind = build_meta_test_skill(
            "bad-kind",
            HashMap::from([("kind".to_string(), "orchestrator".to_string())]),
        );
        let requires_without_kind = build_meta_test_skill(
            "missing-kind",
            HashMap::from([
                ("group".to_string(), "github".to_string()),
                ("requires".to_string(), "gh-author-pr".to_string()),
            ]),
        );
        let empty_requires = build_meta_test_skill(
            "empty-requires",
            HashMap::from([("kind".to_string(), "meta".to_string())]),
        );
        let bad_deps = build_meta_test_skill(
            "bad-deps",
            HashMap::from([
                ("group".to_string(), "github".to_string()),
                ("kind".to_string(), "meta".to_string()),
                (
                    "requires".to_string(),
                    "gh-author-pr, gh-author-pr, bad-deps, nonexistent, code-review".to_string(),
                ),
            ]),
        );

        let report = SkillLinter::new().lint_all(&[
            same_group,
            other_group,
            bad_kind,
            requires_without_kind,
            empty_requires,
            bad_deps,
        ]);
        let meta_issues: Vec<_> = report
            .issues
            .iter()
            .filter(|i| i.rule == "meta-skill-metadata")
            .collect();

        assert!(
            meta_issues
                .iter()
                .any(|i| i.message.contains("Unsupported metadata.kind"))
        );
        assert!(
            meta_issues
                .iter()
                .any(|i| i.message.contains("without 'metadata.kind: meta'"))
        );
        assert!(
            meta_issues
                .iter()
                .any(|i| i.message.contains("must declare 'metadata.group'"))
        );
        assert!(
            meta_issues
                .iter()
                .any(|i| i.message.contains("must list required sibling skills"))
        );
        assert!(
            meta_issues
                .iter()
                .any(|i| i.message.contains("Duplicate entry 'gh-author-pr'"))
        );
        assert!(
            meta_issues
                .iter()
                .any(|i| i.message.contains("cannot list itself"))
        );
        assert!(meta_issues.iter().any(|i| {
            i.message
                .contains("does not resolve to a live promoted skill")
        }));
        assert!(
            meta_issues
                .iter()
                .any(|i| i.message.contains("must share the same 'metadata.group'"))
        );
    }

    #[test]
    fn test_cross_reference_ignores_http_method_paths() {
        let a2a = build_meta_test_skill("a2a", HashMap::new());
        let mut router = build_meta_test_skill(
            "agent-router",
            HashMap::from([("group".to_string(), "nutanix".to_string())]),
        );
        router.content =
            "Expose JSON-RPC task execution on `POST /a2a` and discovery on `GET /a2a`."
                .to_string();

        let report = SkillLinter::new().lint_all(&[a2a.clone(), router]);
        assert!(
            !report
                .issues
                .iter()
                .any(|i| i.rule == "cross-reference-group"),
            "HTTP route paths must not be treated as slash-command cross-references: {:?}",
            report.issues
        );

        let mut bad_router = build_meta_test_skill(
            "agent-router",
            HashMap::from([("group".to_string(), "nutanix".to_string())]),
        );
        bad_router.content = "Run `/a2a` or invoke /a2a directly.".to_string();
        let bad_report = SkillLinter::new().lint_all(&[a2a, bad_router]);
        assert_eq!(
            bad_report
                .issues
                .iter()
                .filter(|i| i.rule == "cross-reference-group")
                .count(),
            2
        );
    }
}
