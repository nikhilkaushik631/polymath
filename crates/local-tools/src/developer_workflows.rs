//! Offline developer references and deterministic schedule previews. Nothing is executed.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use jiff::{
    Timestamp,
    civil::Date,
    tz::{AmbiguousOffset, Offset, TimeZone},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const GIT_CATEGORIES: &[&str] = &[
    "All",
    "Start",
    "Everyday",
    "Inspect",
    "Branches",
    "Rewrite",
    "Remote",
    "Save work",
    "Undo",
    "Release",
    "Advanced",
];
pub static TOOLS: &[Tool] = &[
    Tool {
        id: "git-commands",
        name: "Git Command Reference",
        category: "Developer",
        description: "Search practical Git commands, examples and effects. Commands are reference text and are never executed.",
        input_label: "Find a command",
        input_hint: "Leave empty to browse; try stash, branch or undo",
        fields: &[Field {
            key: "category",
            label: "Category",
            default: "All",
            kind: FieldKind::Choice(GIT_CATEGORIES),
        }],
    },
    Tool {
        id: "gitignore-generator",
        name: "Gitignore Generator",
        category: "Developer",
        description: "Combine local language, platform and editor templates with your own ordered rules. Copy or save a new .gitignore; no repository is changed.",
        input_label: "Additional rules",
        input_hint: "# Project rules\nprivate/\n!private/example.txt",
        fields: &[Field {
            key: "templates",
            label: "Templates",
            default: "node,nextjs,macos,vscode",
            kind: FieldKind::Text,
        }],
    },
    Tool {
        id: "cron-helper",
        name: "Cron Expression Helper",
        category: "Developer",
        description: "Explain five-field or leading-seconds cron expressions and preview upcoming runs in an explicit time zone. No job is scheduled.",
        input_label: "Cron expression",
        input_hint: "0 9 * * MON-FRI",
        fields: &[
            Field {
                key: "timezone",
                label: "Time zone",
                default: "UTC",
                kind: FieldKind::Text,
            },
            Field {
                key: "start",
                label: "After this instant",
                default: "",
                kind: FieldKind::Text,
            },
            Field {
                key: "count",
                label: "Upcoming runs",
                default: "8",
                kind: FieldKind::Number,
            },
        ],
    },
];

#[derive(Clone, Debug, Serialize)]
pub struct GitignoreTemplate {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub description: &'static str,
    pub rules: &'static [&'static str],
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GitCommand {
    id: &'static str,
    category: &'static str,
    command: &'static str,
    description: &'static str,
    example: &'static str,
    risk: &'static str,
    source: &'static str,
}

pub static GITIGNORE_TEMPLATES: &[GitignoreTemplate] = &[
    GitignoreTemplate {
        id: "node",
        name: "Node.js",
        group: "Languages",
        description: "Package downloads, JavaScript caches, local environment files and generated output.",
        rules: &[
            "node_modules/",
            "npm-debug.log*",
            "yarn-debug.log*",
            "yarn-error.log*",
            "pnpm-debug.log*",
            ".pnpm-store/",
            ".npm/",
            ".yarn/cache",
            ".eslintcache",
            "*.tsbuildinfo",
            "coverage/",
            ".env",
            ".env*.local",
            "dist/",
        ],
    },
    GitignoreTemplate {
        id: "nextjs",
        name: "Next.js",
        group: "Languages",
        description: "Next.js output, deployment state, generated declarations and PEM files; review key-file policy.",
        rules: &[".next/", "out/", "next-env.d.ts", ".vercel", "*.pem"],
    },
    GitignoreTemplate {
        id: "react",
        name: "React (Vite / CRA)",
        group: "Languages",
        description: "Common React build output and local configuration artifacts.",
        rules: &["build/", "dist/", "dist-ssr/", "*.local"],
    },
    GitignoreTemplate {
        id: "python",
        name: "Python",
        group: "Languages",
        description: "Python bytecode, virtual environments, build output and test/type-check caches.",
        rules: &[
            "__pycache__/",
            "*.py[cod]",
            "*$py.class",
            "*.so",
            ".Python",
            "build/",
            "dist/",
            "*.egg-info/",
            ".eggs/",
            ".venv/",
            "venv/",
            "env/",
            ".pytest_cache/",
            ".mypy_cache/",
            ".ruff_cache/",
            ".coverage",
            "htmlcov/",
            ".ipynb_checkpoints",
            ".env",
        ],
    },
    GitignoreTemplate {
        id: "go",
        name: "Go",
        group: "Languages",
        description: "Compiled Go artifacts, workspace files and vendor dependencies; retain these when project policy requires them.",
        rules: &[
            "*.exe",
            "*.exe~",
            "*.dll",
            "*.so",
            "*.dylib",
            "*.test",
            "*.out",
            "go.work",
            "go.work.sum",
            "vendor/",
            "bin/",
        ],
    },
    GitignoreTemplate {
        id: "rust",
        name: "Rust",
        group: "Languages",
        description: "Rust build output, compiler backup files and Windows debug symbols; Cargo.lock is intentionally retained.",
        rules: &["target/", "**/*.rs.bk", "*.pdb"],
    },
    GitignoreTemplate {
        id: "java",
        name: "Java / Gradle / Maven",
        group: "Languages",
        description: "Java bytecode, archives and build caches. Review wrapper JAR and vendored-archive rules before saving.",
        rules: &[
            "*.class",
            "*.jar",
            "*.war",
            "*.ear",
            "*.log",
            "target/",
            ".gradle/",
            "build/",
            "!gradle/wrapper/gradle-wrapper.jar",
            ".mvn/wrapper/maven-wrapper.jar",
            "hs_err_pid*",
        ],
    },
    GitignoreTemplate {
        id: "dotnet",
        name: ".NET",
        group: "Languages",
        description: ".NET build output, IDE state, packages and test results.",
        rules: &[
            "bin/",
            "obj/",
            "*.user",
            "*.suo",
            ".vs/",
            "*.nupkg",
            "TestResults/",
        ],
    },
    GitignoreTemplate {
        id: "ruby",
        name: "Ruby / Rails",
        group: "Languages",
        description: "Ruby packages, Rails logs, temporary files and generated assets.",
        rules: &[
            "*.gem",
            ".bundle/",
            "vendor/bundle",
            "log/*.log",
            "tmp/",
            "coverage/",
            ".byebug_history",
            "/storage/*",
            "/public/assets",
        ],
    },
    GitignoreTemplate {
        id: "php",
        name: "PHP / Composer",
        group: "Languages",
        description: "Composer dependencies, test cache and local environment files.",
        rules: &["vendor/", "composer.phar", ".phpunit.result.cache", ".env"],
    },
    GitignoreTemplate {
        id: "swift",
        name: "Swift / Xcode",
        group: "Languages",
        description: "Xcode and Swift build products, user settings and dependency build folders.",
        rules: &[
            "build/",
            "DerivedData/",
            "*.xcuserstate",
            "xcuserdata/",
            "*.ipa",
            "*.dSYM.zip",
            "*.dSYM",
            ".build/",
            "Pods/",
            "Carthage/Build/",
        ],
    },
    GitignoreTemplate {
        id: "android",
        name: "Android",
        group: "Languages",
        description: "Android build products, local SDK settings and keystores; keep signing credentials outside source control.",
        rules: &[
            "*.apk",
            "*.aab",
            "*.ap_",
            ".gradle/",
            "local.properties",
            "build/",
            "captures/",
            ".externalNativeBuild",
            ".cxx/",
            "*.keystore",
        ],
    },
    GitignoreTemplate {
        id: "terraform",
        name: "Terraform",
        group: "Infrastructure",
        description: "Terraform state, caches and variable files; review which nonsecret tfvars belong in your repository.",
        rules: &[
            "**/.terraform/*",
            "*.tfstate",
            "*.tfstate.*",
            "crash.log",
            "*.tfvars",
            "override.tf",
            ".terraformrc",
        ],
    },
    GitignoreTemplate {
        id: "docker",
        name: "Docker",
        group: "Infrastructure",
        description: "Local Docker configuration and Compose override files; this is a Git ignore template, not .dockerignore.",
        rules: &[".docker/", "docker-compose.override.yml"],
    },
    GitignoreTemplate {
        id: "macos",
        name: "macOS",
        group: "Operating systems",
        description: "macOS Finder metadata, resource forks and volume bookkeeping.",
        rules: &[
            ".DS_Store",
            ".AppleDouble",
            ".LSOverride",
            "._*",
            ".Spotlight-V100",
            ".Trashes",
            ".fseventsd",
        ],
    },
    GitignoreTemplate {
        id: "windows",
        name: "Windows",
        group: "Operating systems",
        description: "Windows Explorer metadata, recycle-bin contents and shortcut files.",
        rules: &[
            "Thumbs.db",
            "ehthumbs.db",
            "Desktop.ini",
            "$RECYCLE.BIN/",
            "*.lnk",
        ],
    },
    GitignoreTemplate {
        id: "linux",
        name: "Linux",
        group: "Operating systems",
        description: "Common Linux desktop, trash and temporary-file artifacts.",
        rules: &["*~", ".fuse_hidden*", ".directory", ".Trash-*", ".nfs*"],
    },
    GitignoreTemplate {
        id: "vscode",
        name: "VS Code",
        group: "Editors",
        description: "VS Code state with explicit exceptions for shared settings, tasks, launch and extension configuration.",
        rules: &[
            ".vscode/*",
            "!.vscode/settings.json",
            "!.vscode/tasks.json",
            "!.vscode/launch.json",
            "!.vscode/extensions.json",
            "*.code-workspace",
            ".history/",
        ],
    },
    GitignoreTemplate {
        id: "jetbrains",
        name: "JetBrains IDEs",
        group: "Editors",
        description: "JetBrains project metadata, module files and output directories.",
        rules: &[".idea/", "*.iml", "*.iws", "out/", ".idea_modules/"],
    },
    GitignoreTemplate {
        id: "vim",
        name: "Vim / Emacs",
        group: "Editors",
        description: "Vim and Emacs swap, backup, lock and session files.",
        rules: &["*.swp", "*.swo", "Session.vim", "*~", "\\#*\\#", ".\\#*"],
    },
];
pub fn gitignore_templates() -> &'static [GitignoreTemplate] {
    GITIGNORE_TEMPLATES
}

static GIT_COMMANDS: &[GitCommand] = &[
    GitCommand {
        id: "init",
        category: "Start",
        command: "git init",
        description: "Create repository metadata in the current folder. Existing working files remain in place.",
        example: "",
        risk: "Creates .git metadata.",
        source: "https://git-scm.com/docs/git-init",
    },
    GitCommand {
        id: "clone",
        category: "Start",
        command: "git clone <url>",
        description: "Download a repository and create a working checkout.",
        example: "git clone https://example.com/team/project.git",
        risk: "Copies remote content and creates a directory.",
        source: "https://git-scm.com/docs/git-clone",
    },
    GitCommand {
        id: "config-name",
        category: "Start",
        command: "git config --global user.name \"Name\"",
        description: "Set the author name used by future commits for this user account.",
        example: "",
        risk: "Changes global Git configuration; use --local for only this repository.",
        source: "https://git-scm.com/docs/git-config",
    },
    GitCommand {
        id: "status",
        category: "Everyday",
        command: "git status",
        description: "Summarize staged, unstaged and untracked changes.",
        example: "",
        risk: "Read-only.",
        source: "https://git-scm.com/docs/git-status",
    },
    GitCommand {
        id: "add",
        category: "Everyday",
        command: "git add <path>",
        description: "Stage chosen paths or interactively select changed hunks.",
        example: "git add -p",
        risk: "Changes the staging area; inspect with git diff --cached.",
        source: "https://git-scm.com/docs/git-add",
    },
    GitCommand {
        id: "commit",
        category: "Everyday",
        command: "git commit -m \"msg\"",
        description: "Record the staged changes with a short message.",
        example: "git commit -m \"Fix empty search results\"",
        risk: "Creates a local commit from the staging area.",
        source: "https://git-scm.com/docs/git-commit",
    },
    GitCommand {
        id: "amend",
        category: "Everyday",
        command: "git commit --amend",
        description: "Replace the latest commit with an updated message or staged content.",
        example: "",
        risk: "Rewrites commit identity; coordinate before replacing shared history.",
        source: "https://git-scm.com/docs/git-commit",
    },
    GitCommand {
        id: "diff",
        category: "Inspect",
        command: "git diff",
        description: "Inspect unstaged changes relative to the staging area. Use --cached to inspect staged changes.",
        example: "",
        risk: "Read-only.",
        source: "https://git-scm.com/docs/git-diff",
    },
    GitCommand {
        id: "log",
        category: "Inspect",
        command: "git log --oneline --graph --decorate",
        description: "Display a compact graph of commits with branch and tag labels.",
        example: "",
        risk: "Read-only.",
        source: "https://git-scm.com/docs/git-log",
    },
    GitCommand {
        id: "show",
        category: "Inspect",
        command: "git show <commit>",
        description: "Inspect a commit, tag or another object and its content changes.",
        example: "",
        risk: "Read-only; replace the placeholder with an object name.",
        source: "https://git-scm.com/docs/git-show",
    },
    GitCommand {
        id: "blame",
        category: "Inspect",
        command: "git blame <file>",
        description: "Show which commits last changed selected lines of a tracked file.",
        example: "git blame -L 12,36 src/main.rs",
        risk: "Read-only; attribution is based on history, not authorship certainty.",
        source: "https://git-scm.com/docs/git-blame",
    },
    GitCommand {
        id: "branch",
        category: "Branches",
        command: "git branch",
        description: "List local branches and mark the currently checked-out branch.",
        example: "",
        risk: "Read-only without creation or deletion flags.",
        source: "https://git-scm.com/docs/git-branch",
    },
    GitCommand {
        id: "switch-create",
        category: "Branches",
        command: "git switch -c <branch>",
        description: "Create a branch from the current commit and switch to it.",
        example: "git switch -c feature/search",
        risk: "Changes the active branch and working-tree context.",
        source: "https://git-scm.com/docs/git-switch",
    },
    GitCommand {
        id: "switch",
        category: "Branches",
        command: "git switch <branch>",
        description: "Switch to an existing branch. Git normally refuses changes that would overwrite local work.",
        example: "",
        risk: "Changes the active branch; inspect local changes first.",
        source: "https://git-scm.com/docs/git-switch",
    },
    GitCommand {
        id: "merge",
        category: "Branches",
        command: "git merge <branch>",
        description: "Integrate another branch into the current branch, possibly creating a merge commit.",
        example: "",
        risk: "May change files and require conflict resolution; git merge --abort cancels an unfinished merge.",
        source: "https://git-scm.com/docs/git-merge",
    },
    GitCommand {
        id: "rebase",
        category: "Branches",
        command: "git rebase <branch>",
        description: "Replay current-branch commits on a new base.",
        example: "",
        risk: "Rewrites commit identities; avoid uncoordinated rebases of shared history.",
        source: "https://git-scm.com/docs/git-rebase",
    },
    GitCommand {
        id: "rebase-interactive",
        category: "Rewrite",
        command: "git rebase -i HEAD~3",
        description: "Edit, reorder, combine or drop the last three commits through an interactive plan.",
        example: "",
        risk: "Rewrites history; review the plan before applying it. Use git rebase --abort to cancel.",
        source: "https://git-scm.com/docs/git-rebase",
    },
    GitCommand {
        id: "cherry-pick",
        category: "Branches",
        command: "git cherry-pick <commit>",
        description: "Apply the changes introduced by one commit as a new commit on the current branch.",
        example: "",
        risk: "May create conflicts or duplicate changes already present.",
        source: "https://git-scm.com/docs/git-cherry-pick",
    },
    GitCommand {
        id: "fetch",
        category: "Remote",
        command: "git fetch",
        description: "Download remote refs and objects without merging them into the current branch.",
        example: "",
        risk: "Contacts configured remotes and updates remote-tracking refs.",
        source: "https://git-scm.com/docs/git-fetch",
    },
    GitCommand {
        id: "pull-rebase",
        category: "Remote",
        command: "git pull --rebase",
        description: "Fetch the upstream branch, then replay local commits on top of it.",
        example: "",
        risk: "Contacts the remote and rewrites local commits; conflicts may need resolution.",
        source: "https://git-scm.com/docs/git-pull",
    },
    GitCommand {
        id: "push-upstream",
        category: "Remote",
        command: "git push -u origin <branch>",
        description: "Publish a branch to origin and set its upstream tracking relationship.",
        example: "",
        risk: "Writes to a remote repository; verify the destination and branch.",
        source: "https://git-scm.com/docs/git-push",
    },
    GitCommand {
        id: "force-with-lease",
        category: "Remote",
        command: "git push --force-with-lease",
        description: "Replace a remote branch only when its expected current value still matches.",
        example: "",
        risk: "Rewrites remote history. The default lease relies on remote-tracking refs and can be weakened by background fetches.",
        source: "https://git-scm.com/docs/git-push",
    },
    GitCommand {
        id: "remote",
        category: "Remote",
        command: "git remote -v",
        description: "List configured remote names and their fetch and push URLs.",
        example: "",
        risk: "Read-only; remote URLs can contain sensitive information.",
        source: "https://git-scm.com/docs/git-remote",
    },
    GitCommand {
        id: "stash",
        category: "Save work",
        command: "git stash",
        description: "Save tracked staged and unstaged changes, then restore a clean working tree.",
        example: "",
        risk: "Untracked files are excluded unless -u is used. Recover with git stash apply or git stash pop.",
        source: "https://git-scm.com/docs/git-stash",
    },
    GitCommand {
        id: "restore",
        category: "Undo",
        command: "git restore <file>",
        description: "Replace unstaged changes in a tracked file with its staged version.",
        example: "",
        risk: "Destructive: discards unstaged changes in the selected path.",
        source: "https://git-scm.com/docs/git-restore",
    },
    GitCommand {
        id: "reset-soft",
        category: "Undo",
        command: "git reset --soft HEAD~1",
        description: "Move the current branch back one commit while retaining its changes in the staging area.",
        example: "",
        risk: "Rewrites local branch history; the working tree is retained.",
        source: "https://git-scm.com/docs/git-reset",
    },
    GitCommand {
        id: "reset-hard",
        category: "Undo",
        command: "git reset --hard <commit>",
        description: "Move the branch to a commit and reset the staging area and tracked working files.",
        example: "",
        risk: "Destructive: discards tracked changes and may overwrite untracked paths that obstruct checkout.",
        source: "https://git-scm.com/docs/git-reset",
    },
    GitCommand {
        id: "revert",
        category: "Undo",
        command: "git revert <commit>",
        description: "Create a new commit that reverses an earlier commit without deleting history.",
        example: "",
        risk: "Changes files and creates a commit; conflicts may need resolution.",
        source: "https://git-scm.com/docs/git-revert",
    },
    GitCommand {
        id: "reflog",
        category: "Undo",
        command: "git reflog",
        description: "Inspect recent local updates to refs to help locate previous branch tips.",
        example: "",
        risk: "Read-only; local reflog entries expire and are not a backup.",
        source: "https://git-scm.com/docs/git-reflog",
    },
    GitCommand {
        id: "clean",
        category: "Undo",
        command: "git clean -fd",
        description: "Remove untracked files and directories outside ignored paths.",
        example: "",
        risk: "Destructive: preview with git clean -nd first; removed untracked content is not recoverable from Git.",
        source: "https://git-scm.com/docs/git-clean",
    },
    GitCommand {
        id: "tag",
        category: "Release",
        command: "git tag -a v1.2.0 -m \"msg\"",
        description: "Create an annotated tag for a release at the current commit.",
        example: "",
        risk: "Creates a local tag; tags require an explicit push to publish.",
        source: "https://git-scm.com/docs/git-tag",
    },
    GitCommand {
        id: "bisect",
        category: "Inspect",
        command: "git bisect start",
        description: "Begin a binary search through history to identify the commit that introduced a problem.",
        example: "",
        risk: "Follow with known good/bad revisions; git bisect reset restores the original checkout.",
        source: "https://git-scm.com/docs/git-bisect",
    },
    GitCommand {
        id: "worktree",
        category: "Advanced",
        command: "git worktree add ../dir <branch>",
        description: "Create a second checkout of an existing branch in a neighboring directory.",
        example: "",
        risk: "Creates another working directory sharing repository storage.",
        source: "https://git-scm.com/docs/git-worktree",
    },
    GitCommand {
        id: "sparse-checkout",
        category: "Advanced",
        command: "git sparse-checkout set <dir>",
        description: "Restrict the working tree to chosen paths in sparse-checkout mode.",
        example: "",
        risk: "Changes which tracked files are present. Use git sparse-checkout disable to restore the full checkout.",
        source: "https://git-scm.com/docs/git-sparse-checkout",
    },
    GitCommand {
        id: "submodules",
        category: "Advanced",
        command: "git submodule update --init --recursive",
        description: "Initialize missing submodules and update their checkouts recursively.",
        example: "",
        risk: "Can contact multiple remotes and change nested working directories.",
        source: "https://git-scm.com/docs/git-submodule",
    },
    GitCommand {
        id: "shortlog",
        category: "Inspect",
        command: "git shortlog -sn",
        description: "Count commits by author and sort the summary by count.",
        example: "",
        risk: "Read-only; counts depend on selected history and author identity mapping.",
        source: "https://git-scm.com/docs/git-shortlog",
    },
    GitCommand {
        id: "grep",
        category: "Inspect",
        command: "git grep <pattern>",
        description: "Search tracked files for a pattern without scanning unrelated untracked files.",
        example: "",
        risk: "Read-only; quote shell metacharacters in patterns.",
        source: "https://git-scm.com/docs/git-grep",
    },
    GitCommand {
        id: "archive",
        category: "Release",
        command: "git archive -o out.zip HEAD",
        description: "Write an archive of files from the specified commit.",
        example: "",
        risk: "Writes or replaces out.zip; untracked files and independent submodule contents are not included.",
        source: "https://git-scm.com/docs/git-archive",
    },
];

fn git_commands(input: &str, params: &Parameters) -> Result<Output, String> {
    if input.len() > 1024 {
        return Err("Keep a Git search within 1024 bytes.".into());
    }
    let category = parameter(params, "category", "All");
    let query = input.trim().to_lowercase();
    let rows = GIT_COMMANDS
        .iter()
        .filter(|entry| category == "All" || entry.category == category)
        .filter(|entry| {
            query.is_empty()
                || entry.command.to_lowercase().contains(&query)
                || entry.description.to_lowercase().contains(&query)
        })
        .map(|entry| {
            let mut row = serde_json::to_value(entry).map_err(|error| error.to_string())?;
            row["copyValue"] = json!(if entry.example.is_empty() {
                entry.command
            } else {
                entry.example
            });
            Ok(row)
        })
        .collect::<Result<Vec<Value>, String>>()?;
    Output::json(
        &json!({"tool":"git-commands","query":input,"category":category,"total":GIT_COMMANDS.len(),"count":rows.len(),"rows":rows,"columns":[{"key":"command","label":"Command"},{"key":"description","label":"Purpose"},{"key":"category","label":"Category"},{"key":"example","label":"Example"},{"key":"risk","label":"Effect and precautions"},{"key":"source","label":"Git documentation"}],"source":{"label":"Git manual; original Polymath explanations","url":"https://git-scm.com/docs","retrieved":"2026-12-12"},"notes":["These commands are reference text. Polymath does not execute them or inspect your repositories.","Replace angle-bracket placeholders before use. Review commands that discard work or rewrite local or remote history.","Copy uses the concrete example where one is supplied; otherwise it preserves the command template."]}),
    )
}
fn gitignore(input: &str, params: &Parameters) -> Result<Output, String> {
    if input.len() > 64 * 1024 {
        return Err("Keep custom ignore rules within 64 KiB.".into());
    }
    if input.contains('\0') {
        return Err("Git ignore rules cannot contain NUL bytes.".into());
    }
    let selected = parameter(params, "templates", "node,nextjs,macos,vscode");
    if selected.len() > 1024 {
        return Err("Choose templates from the local catalogue.".into());
    }
    let mut ids = Vec::new();
    for id in selected
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
    {
        if !GITIGNORE_TEMPLATES.iter().any(|template| template.id == id) {
            return Err(format!(
                "Unknown ignore template: {id}. Choose a template from the catalogue."
            ));
        }
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let custom = input.replace("\r\n", "\n");
    if ids.is_empty() && custom.is_empty() {
        return Ok(Output {
            text: String::new(),
            extension: "gitignore",
        });
    }
    let mut text =
        String::from("# Generated by Polymath\n# Review project-specific rules before saving.\n");
    for id in ids {
        if let Some(template) = GITIGNORE_TEMPLATES
            .iter()
            .find(|template| template.id == id)
        {
            text.push_str(&format!("\n# {}\n", template.name));
            for rule in template.rules {
                text.push_str(rule);
                text.push('\n');
            }
        }
    }
    if !custom.is_empty() {
        text.push_str("\n# Custom rules\n");
        text.push_str(&custom);
        if !text.ends_with('\n') {
            text.push('\n');
        }
    }
    Ok(Output {
        text,
        extension: "gitignore",
    })
}

/// Call only on an explicit host Calculate/Refresh action. The pure cron runner requires `start`.
pub fn cron_current_utc() -> String {
    Timestamp::now().to_string()
}
pub fn supported_timezone_ids() -> Vec<String> {
    let mut names: Vec<_> = jiff_tzdb::available().map(str::to_owned).collect();
    names.sort();
    names
}
fn cron_timezone(name: &str) -> Result<TimeZone, String> {
    if name.len() > 128 {
        return Err("Choose a bundled IANA time zone, such as Asia/Kolkata or UTC.".into());
    }
    let (canonical,bytes)=jiff_tzdb::get(name).ok_or_else(||format!("Unknown bundled IANA time zone: {name}. Choose a named zone such as Asia/Kolkata or UTC."))?;
    TimeZone::tzif(canonical, bytes)
        .map_err(|error| format!("Could not load bundled time zone: {error}"))
}
pub fn validate_cron_timezone(name: &str) -> Result<(), String> {
    cron_timezone(name).map(|_| ())
}

#[derive(Clone, Debug, Serialize)]
struct CronField {
    key: &'static str,
    label: &'static str,
    token: String,
    min: u8,
    max: u8,
    values: Vec<u8>,
    #[serde(skip)]
    unrestricted: bool,
}
const MONTH_NAMES: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];
const WEEKDAY_NAMES: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
fn field_number(text: &str, key: &str, min: u8, max: u8) -> Result<u8, String> {
    let named = if key == "month" {
        MONTH_NAMES
            .iter()
            .position(|name| name.eq_ignore_ascii_case(text))
            .map(|at| at as u8 + 1)
    } else if key == "day_of_week" {
        WEEKDAY_NAMES
            .iter()
            .position(|name| name.eq_ignore_ascii_case(text))
            .map(|at| at as u8)
    } else {
        None
    };
    let value = if let Some(value) = named {
        value
    } else if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse::<u8>()
            .map_err(|_| format!("{key}: value must be between {min} and {max}."))?
    } else {
        return Err(format!(
            "{key}: '{text}' is not a number or a supported three-letter name."
        ));
    };
    if value < min || value > max {
        return Err(format!("{key}: {value} is outside {min}–{max}."));
    }
    Ok(value)
}
fn cron_field(
    key: &'static str,
    label: &'static str,
    token: &str,
    min: u8,
    max: u8,
) -> Result<CronField, String> {
    let mut included = [false; 64];
    for element in token.split(',') {
        if element.is_empty() {
            return Err(format!("{label}: lists cannot contain an empty item."));
        }
        let mut pieces = element.split('/');
        let base = pieces.next().unwrap_or("");
        let step = match pieces.next() {
            None => 1,
            Some(step) if !step.is_empty() && step.bytes().all(|byte| byte.is_ascii_digit()) => {
                step.parse::<u32>()
                    .ok()
                    .filter(|value| *value > 0)
                    .ok_or_else(|| format!("{label}: step must be a positive integer."))?
            }
            _ => return Err(format!("{label}: step must be a positive integer.")),
        };
        if pieces.next().is_some() {
            return Err(format!("{label}: use only one slash per list item."));
        }
        let (first, last) = if base == "*" || base == "?" {
            (min, max)
        } else if let Some((first, last)) = base.split_once('-') {
            let first = field_number(first, key, min, max)?;
            let last = field_number(last, key, min, max)?;
            if first > last {
                return Err(format!(
                    "{label}: ranges must run from smaller to larger values."
                ));
            }
            (first, last)
        } else {
            let first = field_number(base, key, min, max)?;
            (first, if element.contains('/') { max } else { first })
        };
        for value in first..=last {
            if u32::from(value - first) % step == 0 {
                included[usize::from(if key == "day_of_week" && value == 7 {
                    0
                } else {
                    value
                })] = true;
            }
        }
    }
    let values = included
        .iter()
        .enumerate()
        .filter_map(|(at, yes)| yes.then_some(at as u8))
        .collect();
    Ok(CronField {
        key,
        label,
        token: token.into(),
        min,
        max,
        values,
        unrestricted: matches!(token, "*" | "?"),
    })
}
fn parse_cron(expression: &str) -> Result<(String, Vec<CronField>), String> {
    if expression.len() > 512 {
        return Err("Keep a cron expression within 512 bytes.".into());
    }
    let trimmed = expression.trim();
    let expanded=match trimmed.to_ascii_lowercase().as_str() {
        "@hourly"=>"0 * * * *".into(),"@daily"|"@midnight"=>"0 0 * * *".into(),"@weekly"=>"0 0 * * 0".into(),"@monthly"=>"0 0 1 * *".into(),"@yearly"|"@annually"=>"0 0 1 1 *".into(),
        value if value.starts_with('@')=>return Err("Supported macros are @hourly, @daily, @midnight, @weekly, @monthly, @yearly and @annually. @reboot has no predictable next timestamp.".into()),
        _=>trimmed.to_owned(),
    };
    let tokens: Vec<_> = expanded.split_whitespace().collect();
    if !matches!(tokens.len(), 5 | 6) {
        return Err("Use five fields (minute hour day month weekday), or six fields with seconds first. Do not include a command.".into());
    }
    let definitions = [
        ("second", "Seconds", 0, 59),
        ("minute", "Minutes", 0, 59),
        ("hour", "Hours", 0, 23),
        ("day_of_month", "Day of month", 1, 31),
        ("month", "Month", 1, 12),
        ("day_of_week", "Day of week", 0, 7),
    ];
    let definitions = if tokens.len() == 5 {
        &definitions[1..]
    } else {
        &definitions[..]
    };
    let fields = definitions
        .iter()
        .zip(&tokens)
        .map(|((key, label, min, max), token)| cron_field(key, label, token, *min, *max))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((tokens.join(" "), fields))
}
fn day_matches(date: Date, day: &CronField, weekday: &CronField) -> bool {
    let dom = day.values.contains(&(date.day() as u8));
    let dow = weekday
        .values
        .contains(&(date.weekday().to_sunday_zero_offset() as u8));
    match (day.unrestricted, weekday.unrestricted) {
        (true, true) => true,
        (true, false) => dow,
        (false, true) => dom,
        (false, false) => dom || dow,
    }
}
fn field_description(field: &CronField) -> String {
    if field.unrestricted {
        return format!(
            "every {}",
            match field.key {
                "second" => "second",
                "minute" => "minute",
                "hour" => "hour",
                "day_of_month" => "day of the month",
                "month" => "month",
                _ => "day of the week",
            }
        );
    }
    let values = field
        .values
        .iter()
        .map(|&value| match field.key {
            "month" => MONTH_NAMES[usize::from(value - 1)].to_owned(),
            "day_of_week" => WEEKDAY_NAMES[usize::from(value)].to_owned(),
            _ => value.to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{}: {values}", field.label.to_lowercase())
}
fn cron(input: &str, params: &Parameters) -> Result<Output, String> {
    let (expanded, fields) = parse_cron(input)?;
    let zone_name = parameter(params, "timezone", "UTC").trim();
    let zone = cron_timezone(zone_name)?;
    let start_text = parameter(params, "start", "").trim();
    if start_text.is_empty() {
        return Err("Choose a reference instant, or use Calculate now. Include a UTC offset, such as 2026-12-12T09:00:00+05:30.".into());
    }
    if start_text.len() > 128 {
        return Err("The reference instant is too long.".into());
    }
    let start: Timestamp = start_text.parse().map_err(
        |_| "Use an ISO date and time with an explicit offset, such as 2026-12-12T09:00:00+05:30.",
    )?;
    let requested = parameter(params, "count", "8")
        .parse::<usize>()
        .ok()
        .filter(|count| (1..=32).contains(count))
        .ok_or("Choose between 1 and 32 upcoming runs.")?;
    let has_seconds = fields.len() == 6;
    let zero = vec![0];
    let seconds = if has_seconds {
        &fields[0].values
    } else {
        &zero
    };
    let offset = usize::from(has_seconds);
    let minute = &fields[offset];
    let hour = &fields[offset + 1];
    let day = &fields[offset + 2];
    let month = &fields[offset + 3];
    let weekday = &fields[offset + 4];
    let end = start
        .to_zoned(zone.clone())
        .checked_add(jiff::Span::new().years(8))
        .map_err(|_| "The reference date is too close to the supported calendar limit.")?
        .timestamp();
    // Civil dates are not globally ordered by UTC around historical midnight
    // rollbacks. Include every possible civil date for the instant interval,
    // using Jiff's hard offset bounds rather than assuming modern one-hour DST.
    let mut date = Offset::MIN.to_datetime(start).date();
    let end_date = Offset::MAX.to_datetime(end).date();
    let mut earliest = BTreeSet::new();
    let mut work = 0usize;
    let mut skipped_gaps = 0usize;
    let mut matched_folds = 0usize;
    while date <= end_date {
        if month.values.contains(&(date.month() as u8)) && day_matches(date, day, weekday) {
            for &h in &hour.values {
                for &m in &minute.values {
                    for &s in seconds {
                        work += 1;
                        if work > 1_000_000 {
                            return Err("This schedule exceeds the bounded preview work limit. Narrow the expression or choose a later reference instant.".into());
                        }
                        let civil = date.at(h as i8, m as i8, s as i8, 0);
                        let mut insert = |offset: Offset| {
                            // A conservative boundary date can contain a civil
                            // time outside Timestamp's range; it cannot match.
                            if let Ok(stamp) = offset.to_timestamp(civil)
                                && stamp > start
                                && stamp <= end
                            {
                                earliest.insert(stamp);
                                if earliest.len() > requested {
                                    earliest.pop_last();
                                }
                            }
                        };
                        match zone.to_ambiguous_timestamp(civil).offset() {
                            AmbiguousOffset::Unambiguous { offset } => insert(offset),
                            AmbiguousOffset::Gap { .. } => {
                                skipped_gaps += 1;
                            }
                            AmbiguousOffset::Fold { before, after } => {
                                matched_folds += 1;
                                insert(before);
                                insert(after);
                            }
                        }
                    }
                }
            }
        }
        if date == end_date {
            break;
        }
        let next_date = date.tomorrow().map_err(|error| error.to_string())?;
        // No unvisited civil date can map to a UTC instant earlier than this
        // bound, even if its offset changes or its wall clock repeats a date.
        if earliest.len() == requested
            && let Some(&last) = earliest.last()
            && Offset::MAX
                .to_timestamp(next_date.at(0, 0, 0, 0))
                .ok()
                .is_some_and(|bound| bound > last)
        {
            break;
        }
        date = next_date;
    }
    let runs: Vec<Value> = earliest.into_iter().map(|stamp| {
        let zoned=stamp.to_zoned(zone.clone());
        json!({"utc":stamp.to_string(),"local":stamp.display_with_offset(zoned.offset()).to_string(),"offset":zoned.offset().to_string(),"timezone":zone_name})
    }).collect();
    let mut warnings = Vec::new();
    if runs.len() < requested {
        warnings.push(format!("Found {} of {requested} requested runs within the eight-year search horizon. No later occurrence is claimed.",runs.len()));
    }
    if skipped_gaps > 0 {
        warnings
            .push("Nonexistent local times during clock-forward transitions are skipped.".into());
    }
    if matched_folds > 0 {
        warnings.push("Repeated local times during clock-back transitions produce both distinct UTC instants.".into());
    }
    if !day.unrestricted && !weekday.unrestricted {
        warnings.push("Both day fields are restricted, so either matching day-of-month OR matching weekday is sufficient. A wildcard step such as */2 is restricted in this dialect.".into());
    }
    let timing = if !has_seconds && minute.values.len() == 1 && hour.values.len() == 1 {
        format!("At {:02}:{:02}", hour.values[0], minute.values[0])
    } else {
        let timing = fields[..offset + 2]
            .iter()
            .map(field_description)
            .collect::<Vec<_>>()
            .join("; ");
        format!("Run at {timing}")
    };
    let days = match (day.unrestricted, weekday.unrestricted) {
        (true, true) => "every day".into(),
        (true, false) => field_description(weekday),
        (false, true) => field_description(day),
        (false, false) => format!(
            "{} OR {}",
            field_description(day),
            field_description(weekday)
        ),
    };
    let explanation = format!(
        "{timing}; {days}; {}; in {zone_name}.",
        field_description(month)
    );
    Output::json(
        &json!({"tool":"cron-helper","expression":input.trim(),"expandedExpression":expanded,"explanation":explanation,"timezone":zone_name,"start":start.to_string(),"requestedCount":requested,"count":runs.len(),"fields":fields,"nextRuns":runs,"warnings":warnings,"dayPolicy":"Bare * or ? is unrestricted. When both day fields are restricted, day-of-month OR day-of-week may match; wildcard steps are restricted.","dstPolicy":"Skip nonexistent local times. Include both UTC instants for repeated local times. Results are strictly after the reference instant.","searchHorizonYears":8,"searchEndsAt":end.to_string(),"tzdbVersion":jiff_tzdb::VERSION,"source":{"label":"Cron calendar syntax and bundled IANA time-zone data","url":"https://man7.org/linux/man-pages/man5/crontab.5.html"},"notes":["Preview only: no command is executed, scheduled or installed.","Five fields imply second zero. Six fields add seconds first. Sunday is 0 or 7. ? is an unrestricted-field alias.","This explicit preview dialect is not identical to Cronie, Quartz or every scheduler: confirm day matching and clock-change behavior on the deployment system."]}),
    )
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    match id {
        "git-commands" => git_commands(input, params),
        "gitignore-generator" => gitignore(input, params),
        "cron-helper" => cron(input, params),
        _ => Err("Unknown developer workflow.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn schedule(expression: &str, start: &str, zone: &str, count: &str) -> Value {
        let params = Parameters::from([
            ("start".into(), start.into()),
            ("timezone".into(), zone.into()),
            ("count".into(), count.into()),
        ]);
        serde_json::from_str(&cron(expression, &params).unwrap().text).unwrap()
    }
    fn dates(value: &Value) -> Vec<&str> {
        value["nextRuns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|run| run["utc"].as_str().unwrap())
            .collect()
    }
    #[test]
    fn git_reference_has_all_categories_and_labels_destructive_commands() {
        assert_eq!(GIT_COMMANDS.len(), 38);
        for entry in GIT_COMMANDS {
            assert!(GIT_CATEGORIES.contains(&entry.category));
            assert!(!entry.description.is_empty());
            assert!(!entry.risk.is_empty());
        }
        for id in ["restore", "reset-hard", "clean"] {
            assert!(
                GIT_COMMANDS
                    .iter()
                    .find(|entry| entry.id == id)
                    .unwrap()
                    .risk
                    .starts_with("Destructive:")
            );
        }
        let result: Value = serde_json::from_str(
            &git_commands("  GIT CLONE  ", &Parameters::new())
                .unwrap()
                .text,
        )
        .unwrap();
        assert_eq!(result["count"], 1);
        assert_eq!(
            result["rows"][0]["copyValue"],
            "git clone https://example.com/team/project.git"
        );
    }
    #[test]
    fn gitignore_preserves_negation_order_whitespace_and_template_policy() {
        let custom =
            "  # preserve indentation\r\nsecret/*\r\n!secret/example\r\nsecret/*\r\n\\#literal";
        let output = gitignore(
            custom,
            &Parameters::from([("templates".into(), "vscode,node,vscode".into())]),
        )
        .unwrap();
        assert!(output.text.ends_with(
            "  # preserve indentation\nsecret/*\n!secret/example\nsecret/*\n\\#literal\n"
        ));
        assert_eq!(output.text.matches("# VS Code\n").count(), 1);
        assert!(
            output.text.find(".vscode/*").unwrap()
                < output.text.find("!.vscode/settings.json").unwrap()
        );
        assert!(output.text.find("# VS Code").unwrap() < output.text.find("# Node.js").unwrap());
        assert!(gitignore(&"a".repeat(65537), &Parameters::new()).is_err());
        assert_eq!(
            gitignore("", &Parameters::from([("templates".into(), "".into())]))
                .unwrap()
                .text,
            ""
        );
    }
    #[test]
    fn seconds_lists_steps_and_strictly_future_instants() {
        let result = schedule("*/15 * * * * *", "2026-01-01T00:00:00Z", "UTC", "4");
        assert_eq!(
            dates(&result),
            [
                "2026-01-01T00:00:15Z",
                "2026-01-01T00:00:30Z",
                "2026-01-01T00:00:45Z",
                "2026-01-01T00:01:00Z"
            ]
        );
        assert_eq!(result["fields"][0]["label"], "Seconds");
        let result = schedule("5/20 * * * *", "2026-01-01T00:25:00.500Z", "UTC", "2");
        assert_eq!(
            dates(&result),
            ["2026-01-01T00:45:00Z", "2026-01-01T01:05:00Z"]
        );
    }
    #[test]
    fn restricted_day_fields_use_or_including_wildcard_steps() {
        let result = schedule("0 0 */2 JAN MON", "2026-12-31T23:59:59Z", "UTC", "4");
        assert_eq!(
            dates(&result),
            [
                "2027-01-01T00:00:00Z",
                "2027-01-03T00:00:00Z",
                "2027-01-04T00:00:00Z",
                "2027-01-05T00:00:00Z"
            ]
        );
        assert_eq!(
            dates(&schedule("0 0 * * 7", "2026-01-03T00:00:00Z", "UTC", "1")),
            ["2026-01-04T00:00:00Z"]
        );
    }
    #[test]
    fn leap_days_impossible_dates_and_macros_have_bounded_calendar_results() {
        let result = schedule("0 0 29 FEB *", "2025-01-01T00:00:00Z", "UTC", "8");
        assert_eq!(
            dates(&result),
            ["2028-02-29T00:00:00Z", "2032-02-29T00:00:00Z"]
        );
        assert!(!result["warnings"].as_array().unwrap().is_empty());
        assert!(
            dates(&schedule(
                "0 0 31 FEB *",
                "2026-01-01T00:00:00Z",
                "UTC",
                "1"
            ))
            .is_empty()
        );
        assert_eq!(
            dates(&schedule("@MONTHLY", "2026-12-31T23:59:59Z", "UTC", "1")),
            ["2027-01-01T00:00:00Z"]
        );
    }
    #[test]
    fn timezone_gaps_are_skipped_and_both_fold_instants_are_returned() {
        let spring = schedule(
            "30 2 * * *",
            "2026-03-07T08:00:00Z",
            "America/New_York",
            "2",
        );
        assert_eq!(
            dates(&spring),
            ["2026-03-09T06:30:00Z", "2026-03-10T06:30:00Z"]
        );
        let fall = schedule(
            "30 1 * * *",
            "2026-11-01T00:00:00Z",
            "America/New_York",
            "3",
        );
        assert_eq!(
            dates(&fall),
            [
                "2026-11-01T05:30:00Z",
                "2026-11-01T06:30:00Z",
                "2026-11-02T06:30:00Z"
            ]
        );
        let after_first = schedule(
            "30 1 * * *",
            "2026-11-01T05:45:00Z",
            "America/New_York",
            "1",
        );
        assert_eq!(dates(&after_first), ["2026-11-01T06:30:00Z"]);
    }
    #[test]
    fn parsing_rejects_unsupported_dialects_and_malformed_fields() {
        for input in [
            "",
            "* * * *",
            "* * * * * * *",
            "@reboot",
            "*/0 * * * *",
            "1,,2 * * * *",
            "0 25 * * *",
            "0 0 0 * *",
            "0 0 L * *",
            "0 0 * * MON#2",
            "0 0 * * FRI-MON",
            "0 0 * FOO *",
            "1/2/3 * * * *",
        ] {
            assert!(parse_cron(input).is_err(), "{input}");
        }
        assert!(validate_cron_timezone("/etc/passwd").is_err());
        assert!(validate_cron_timezone("Asia/Kolkata").is_ok());
        assert!(
            supported_timezone_ids()
                .iter()
                .any(|zone| zone == "America/New_York")
        );
        assert!(cron("* * * * *", &Parameters::new()).is_err());
    }
    #[test]
    fn horizon_is_an_exact_local_calendar_instant_not_the_whole_last_day() {
        let result = schedule("0 23 1 1 *", "2026-01-01T12:00:00Z", "UTC", "32");
        assert_eq!(result["searchEndsAt"], "2034-01-01T12:00:00Z");
        assert_eq!(result["count"], 8);
        assert_eq!(dates(&result).last(), Some(&"2033-01-01T23:00:00Z"));
        let exact = schedule("0 12 1 1 *", "2026-01-01T12:00:00Z", "UTC", "32");
        assert_eq!(dates(&exact).last(), Some(&"2034-01-01T12:00:00Z"));
    }
    #[test]
    fn midnight_rollback_orders_instants_globally_and_includes_previous_civil_date() {
        let result = schedule(
            "0,30 0,23 * * *",
            "2010-11-07T01:40:00Z",
            "America/St_Johns",
            "5",
        );
        assert_eq!(
            dates(&result),
            [
                "2010-11-07T02:00:00Z",
                "2010-11-07T02:30:00Z",
                "2010-11-07T03:00:00Z",
                "2010-11-07T03:30:00Z",
                "2010-11-07T04:00:00Z"
            ]
        );
        let after_midnight = schedule(
            "0,30 0,23 * * *",
            "2010-11-07T02:30:00Z",
            "America/St_Johns",
            "1",
        );
        assert_eq!(dates(&after_midnight), ["2010-11-07T03:00:00Z"]);
        let inside_fold = schedule(
            "0,30 0,23 * * *",
            "2010-11-07T02:40:00Z",
            "America/St_Johns",
            "1",
        );
        assert_eq!(dates(&inside_fold), ["2010-11-07T03:00:00Z"]);
    }
}
