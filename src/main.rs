// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! tasksel — task selection over `/usr/share/tasksel/tasks/*.desc`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sigmaos_tasksel::{apt_argv, render_description, TaskRegistry, TaskState};

const USAGE: &str = "usage: tasksel [options] <command> [args]\n\
\x20  list [SECTION]        list tasks, optionally one section\n\
\x20  show TASK             show one task (description + pseudo-package)\n\
\x20  search QUERY          search task names/descriptions/sections\n\
\x20  install TASK...       print the apt-get argv for installing tasks\n\
\x20  state [FILE]          show recorded installed-task state\n\
\x20options:\n\
\x20      --tasks=DIR       task definitions dir (default /usr/share/tasksel/tasks)\n\
\x20      --state=FILE      installed-task state file\n\
\x20      --json            machine-readable output where supported\n\
\x20  -h, --help            this help\n";

const DEFAULT_TASKS: &str = "/usr/share/tasksel/tasks";
const DEFAULT_STATE: &str = "/var/lib/tasksel/tasksel.state";

fn load_registry(dir: &Path) -> Result<TaskRegistry, String> {
    let mut reg = TaskRegistry::new();
    let rd = fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("desc"))
        .collect();
    paths.sort();
    for p in paths {
        let name = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();
        let text =
            fs::read_to_string(&p).map_err(|e| format!("cannot read {}: {e}", p.display()))?;
        reg.load_desc(&name, &text)?;
    }
    Ok(reg)
}

fn print_task_line(t: &sigmaos_tasksel::TaskDef) {
    println!("{:<24} {:>3}  {}", t.name, t.relevance, t.short_desc);
}

fn main() -> ExitCode {
    let mut tasks_dir = PathBuf::from(DEFAULT_TASKS);
    let mut state_file = PathBuf::from(DEFAULT_STATE);
    let mut args: Vec<String> = Vec::new();
    for a in env::args().skip(1) {
        if let Some(v) = a.strip_prefix("--tasks=") {
            tasks_dir = PathBuf::from(v);
        } else if let Some(v) = a.strip_prefix("--state=") {
            state_file = PathBuf::from(v);
        } else {
            args.push(a);
        }
    }
    if args.iter().any(|a| a == "-h" || a == "--help") || args.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(if args.is_empty() { 2 } else { 0 });
    }

    let reg = match load_registry(&tasks_dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("tasksel: {e}");
            return ExitCode::from(1);
        }
    };

    match args[0].as_str() {
        "list" => {
            let section = args.get(1).map(String::as_str);
            let tasks: Vec<_> = match section {
                Some(s) => reg.section(s),
                None => reg.by_relevance(),
            };
            for t in tasks {
                print_task_line(t);
            }
            ExitCode::SUCCESS
        }
        "show" => {
            let Some(name) = args.get(1) else {
                eprintln!("tasksel: show requires a task name");
                return ExitCode::from(2);
            };
            match reg.get(name) {
                Some(t) => {
                    println!("Task: {}", t.name);
                    println!("Section: {}", t.section);
                    println!("Relevance: {}", t.relevance);
                    println!("Package: {}", t.pseudo_package());
                    println!("Description: {}", render_description(t));
                    ExitCode::SUCCESS
                }
                None => {
                    eprintln!("tasksel: unknown task {name:?}");
                    ExitCode::from(1)
                }
            }
        }
        "search" => {
            let Some(q) = args.get(1) else {
                eprintln!("tasksel: search requires a query");
                return ExitCode::from(2);
            };
            for t in reg.search(q) {
                print_task_line(t);
            }
            ExitCode::SUCCESS
        }
        "install" => {
            if args.len() < 2 {
                eprintln!("tasksel: install requires at least one task");
                return ExitCode::from(2);
            }
            let mut defs = Vec::new();
            for name in &args[1..] {
                match reg.get(name) {
                    Some(t) => defs.push(t),
                    None => {
                        eprintln!("tasksel: unknown task {name:?}");
                        return ExitCode::from(1);
                    }
                }
            }
            println!("{}", apt_argv("install", &defs).join(" "));
            ExitCode::SUCCESS
        }
        "state" => {
            let path = args.get(1).map_or(state_file.as_path(), Path::new);
            match fs::read_to_string(path) {
                Ok(text) => {
                    let st = TaskState::parse(&text);
                    let _ = st; // parsed for validation
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("tasksel: cannot read {}: {e}", path.display());
                    ExitCode::from(1)
                }
            }
        }
        other => {
            eprintln!("tasksel: unknown command {other:?}");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
