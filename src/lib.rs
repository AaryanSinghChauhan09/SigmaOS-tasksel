// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! tasksel-style task selection model.
//!
//! Debian tasksel organizes packages into tasks defined by
//! `/usr/share/tasksel/tasks/<name>.desc` files with `Task:`, `Relevance:`,
//! `Section:` and `Description:` fields (continuation lines form the long
//! description). Each task resolves to a `task-<name>` pseudo-package in the
//! package archive, which tasksel installs via apt.

use std::collections::BTreeMap;

/// A single task definition from a `.desc` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDef {
    /// Task name (from `Task:` field).
    pub name: String,
    /// Relevance score (higher = more likely preselected).
    pub relevance: u32,
    /// Section the task belongs to.
    pub section: String,
    /// Short one-line description.
    pub short_desc: String,
    /// Long description (continuation lines).
    pub long_desc: String,
}

impl TaskDef {
    /// The pseudo-package name tasksel installs for this task.
    pub fn pseudo_package(&self) -> String {
        format!("task-{}", self.name)
    }
}

/// Registry of all known tasks, indexed by name.
#[derive(Debug, Default, Clone)]
pub struct TaskRegistry {
    tasks: BTreeMap<String, TaskDef>,
}

impl TaskRegistry {
    /// Empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse `.desc` file contents into a `TaskDef`.
    ///
    /// Format: `Task:`/`Relevance:`/`Section:`/`Description:` header fields,
    /// then indented continuation lines forming the long description.
    /// Returns `Err` when required fields are missing.
    pub fn parse_desc(name_hint: &str, text: &str) -> Result<TaskDef, String> {
        let mut task = String::new();
        let mut relevance = 0u32;
        let mut section = String::new();
        let mut short = String::new();
        let mut long_lines: Vec<String> = Vec::new();
        let mut in_desc = false;
        let mut seen_desc = false;

        for raw in text.lines() {
            if let Some(rest) = raw.strip_prefix("Task:") {
                task = rest.trim().to_string();
                in_desc = false;
                continue;
            }
            if let Some(rest) = raw.strip_prefix("Relevance:") {
                relevance = rest
                    .trim()
                    .parse()
                    .map_err(|_| format!("bad Relevance value: {:?}", rest.trim()))?;
                in_desc = false;
                continue;
            }
            if let Some(rest) = raw.strip_prefix("Section:") {
                section = rest.trim().to_string();
                in_desc = false;
                continue;
            }
            if let Some(rest) = raw.strip_prefix("Description:") {
                short = rest.trim().to_string();
                in_desc = true;
                seen_desc = true;
                continue;
            }
            // Continuation: indented lines after Description belong to the
            // long description; a fully unindented unknown `Key:` line ends it.
            if in_desc && (raw.starts_with(' ') || raw.starts_with('\t')) {
                let line = raw.trim();
                if !line.is_empty() {
                    long_lines.push(line.to_string());
                }
                continue;
            }
            if !raw.trim().is_empty() && !raw.starts_with(' ') && !raw.starts_with('\t') {
                in_desc = false;
            }
        }

        if task.is_empty() {
            task = name_hint.to_string();
        }
        if !seen_desc {
            return Err(format!("task {task:?}: missing Description field"));
        }
        if section.is_empty() {
            return Err(format!("task {task:?}: missing Section field"));
        }

        Ok(TaskDef {
            name: task,
            relevance,
            section,
            short_desc: short,
            long_desc: long_lines.join("\n"),
        })
    }

    /// Insert a task definition; `name` is the registry key.
    pub fn insert(&mut self, def: TaskDef) {
        self.tasks.insert(def.name.clone(), def);
    }

    /// Insert a task parsed from `.desc` contents.
    pub fn load_desc(&mut self, name_hint: &str, text: &str) -> Result<(), String> {
        let def = Self::parse_desc(name_hint, text)?;
        self.insert(def);
        Ok(())
    }

    /// Look up a task by name.
    pub fn get(&self, name: &str) -> Option<&TaskDef> {
        self.tasks.get(name)
    }

    /// All tasks sorted by name.
    pub fn all(&self) -> impl Iterator<Item = &TaskDef> {
        self.tasks.values()
    }

    /// Tasks in a section, sorted by descending relevance then name.
    pub fn section(&self, section: &str) -> Vec<&TaskDef> {
        let mut v: Vec<&TaskDef> = self
            .tasks
            .values()
            .filter(|t| t.section == section)
            .collect();
        v.sort_by(|a, b| b.relevance.cmp(&a.relevance).then(a.name.cmp(&b.name)));
        v
    }

    /// Section names with their task counts, sorted by name.
    pub fn sections(&self) -> BTreeMap<String, usize> {
        let mut m = BTreeMap::new();
        for t in self.tasks.values() {
            *m.entry(t.section.clone()).or_insert(0) += 1;
        }
        m
    }

    /// Tasks ordered by descending relevance (the order tasksel presents them
    /// during initial installation).
    pub fn by_relevance(&self) -> Vec<&TaskDef> {
        let mut v: Vec<&TaskDef> = self.tasks.values().collect();
        v.sort_by(|a, b| b.relevance.cmp(&a.relevance).then(a.name.cmp(&b.name)));
        v
    }

    /// Tasks matching a name or short-description substring (case-insensitive).
    pub fn search(&self, query: &str) -> Vec<&TaskDef> {
        let q = query.to_lowercase();
        self.tasks
            .values()
            .filter(|t| {
                t.name.to_lowercase().contains(&q)
                    || t.short_desc.to_lowercase().contains(&q)
                    || t.section.to_lowercase().contains(&q)
            })
            .collect()
    }
}

/// Render a task's long description with section/relevance placeholders
/// expanded (`${section}`, `${relevance}` style tokens used in tasksel
/// descriptions).
pub fn render_description(def: &TaskDef) -> String {
    let mut out = String::new();
    out.push_str(&def.short_desc);
    if !def.long_desc.is_empty() {
        out.push('\n');
        out.push_str(&def.long_desc);
    }
    out.replace("${section}", &def.section)
        .replace("${relevance}", &def.relevance.to_string())
}

/// Build the apt-get install argv tasksel would use for the given task names.
///
/// Tasksel installs `task-<name>` pseudo-packages through the system package
/// manager; `install`/`remove` map to `apt-get install`/`apt-get remove`.
pub fn apt_argv(action: &str, tasks: &[&TaskDef]) -> Vec<String> {
    let mut argv = vec!["apt-get".to_string(), action.to_string()];
    argv.extend(tasks.iter().map(|t| t.pseudo_package()));
    argv
}

/// Tasks currently marked installed — modeled as a set of task names read
/// from a `tasksel` state file (one task name per line).
#[derive(Debug, Default)]
pub struct TaskState {
    installed: std::collections::BTreeSet<String>,
}

impl TaskState {
    /// Parse a state file body (one task name per line, `#` comments).
    pub fn parse(text: &str) -> Self {
        let installed = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_string)
            .collect();
        Self { installed }
    }

    /// Whether `task` is recorded as installed.
    pub fn is_installed(&self, task: &str) -> bool {
        self.installed.contains(task)
    }

    /// Serialize back to state-file format.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for t in &self.installed {
            s.push_str(t);
            s.push('\n');
        }
        s
    }

    /// Add/remove a task; returns `true` if the set changed.
    pub fn set(&mut self, task: &str, installed: bool) -> bool {
        if installed {
            self.installed.insert(task.to_string())
        } else {
            self.installed.remove(task)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_DESC: &str = "\
Task: web-server
Relevance: 15
Section: web
Description: web server
 This task installs a web server.
 It supports CGI and virtual hosts.
";

    const FULL_DESC: &str = "\
Task: kde-desktop
Relevance: 8
Section: kde
Description: KDE
 The KDE Plasma desktop environment ${section}.
";

    #[test]
    fn parse_desc_fields() {
        let def = TaskRegistry::parse_desc("ignored", SAMPLE_DESC).unwrap();
        assert_eq!(def.name, "web-server");
        assert_eq!(def.relevance, 15);
        assert_eq!(def.section, "web");
        assert_eq!(def.short_desc, "web server");
        assert_eq!(
            def.long_desc,
            "This task installs a web server.\nIt supports CGI and virtual hosts."
        );
        assert_eq!(def.pseudo_package(), "task-web-server");
    }

    #[test]
    fn parse_desc_requires_description_and_section() {
        let err = TaskRegistry::parse_desc("x", "Task: foo\nRelevance: 1\n").unwrap_err();
        assert!(err.contains("Description"));
        let err = TaskRegistry::parse_desc("x", "Task: foo\nRelevance: 1\nDescription: bar\n")
            .unwrap_err();
        assert!(err.contains("Section"));
    }

    #[test]
    fn missing_task_name_falls_back_to_hint() {
        let def = TaskRegistry::parse_desc(
            "gnome",
            "Relevance: 1\nSection: gnome\nDescription: gnome\n",
        )
        .unwrap();
        assert_eq!(def.name, "gnome");
    }

    #[test]
    fn registry_sections_and_relevance_order() {
        let mut reg = TaskRegistry::new();
        reg.load_desc("a", SAMPLE_DESC).unwrap();
        reg.load_desc("b", FULL_DESC).unwrap();
        reg.load_desc(
            "c",
            "Task: mail\nRelevance: 9\nSection: web\nDescription: mail\n long\n",
        )
        .unwrap();
        assert_eq!(reg.sections().get("web"), Some(&2));
        let top = reg.by_relevance();
        assert_eq!(top[0].name, "web-server"); // 15
        assert_eq!(top[1].name, "mail"); // 9
        assert_eq!(top[2].name, "kde-desktop"); // 8
        assert_eq!(reg.section("web")[0].name, "web-server");
    }

    #[test]
    fn search_matches_name_desc_section() {
        let mut reg = TaskRegistry::new();
        reg.load_desc("a", SAMPLE_DESC).unwrap();
        reg.load_desc("b", FULL_DESC).unwrap();
        assert_eq!(reg.search("WEB").len(), 1);
        assert_eq!(reg.search("kde").len(), 1);
        assert_eq!(reg.search("server").len(), 1);
        assert!(reg.search("nomatch").is_empty());
    }

    #[test]
    fn render_expands_placeholders() {
        let def = TaskRegistry::parse_desc("kde-desktop", FULL_DESC).unwrap();
        let rendered = render_description(&def);
        assert!(rendered.contains("KDE Plasma desktop environment kde."));
        assert!(!rendered.contains("${section}"));
    }

    #[test]
    fn apt_argv_maps_to_pseudo_packages() {
        let mut reg = TaskRegistry::new();
        reg.load_desc("a", SAMPLE_DESC).unwrap();
        let def = reg.get("web-server").unwrap();
        assert_eq!(
            apt_argv("install", &[def]),
            vec!["apt-get", "install", "task-web-server"]
        );
        assert_eq!(
            apt_argv("remove", &[def]),
            vec!["apt-get", "remove", "task-web-server"]
        );
    }

    #[test]
    fn state_roundtrip() {
        let mut st = TaskState::parse("# comment\nweb-server\n\nmail\n");
        assert!(st.is_installed("web-server"));
        assert!(!st.is_installed("kde"));
        assert!(st.set("kde", true));
        assert!(!st.set("kde", true)); // no change second time
        assert!(st.set("web-server", false));
        let text = st.to_text();
        assert!(text.contains("kde\n") && text.contains("mail\n"));
        assert!(!text.contains("web-server"));
    }

    #[test]
    fn desc_with_blank_line_ends_long_desc() {
        let text = "Task: t\nRelevance: 1\nSection: s\nDescription: d\n long one\n\nnot part\n";
        let def = TaskRegistry::parse_desc("t", text).unwrap();
        assert_eq!(def.long_desc, "long one");
    }
}
