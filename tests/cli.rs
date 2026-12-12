//! End-to-end tests

use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Output;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// A throwaway git repository under the OS temp dir, removed on drop.
struct Repo {
    dir: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("gloc-it-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp repo dir");
        git(&dir, ["init", "-b", "main"]);
        git(&dir, ["config", "user.email", "gloc@example.com"]);
        git(&dir, ["config", "user.name", "gloc"]);
        Repo { dir }
    }

    fn commit(&self, path: &str, contents: &str, message: &str) {
        self.write(path, contents);
        git(&self.dir, ["add", path]);
        git(&self.dir, ["commit", "-m", message]);
    }

    /// Write a file and track it even if ignore rules cover it.
    fn commit_forced(&self, path: &str, contents: &str, message: &str) {
        self.write(path, contents);
        git(&self.dir, ["add", "--force", path]);
        git(&self.dir, ["commit", "-m", message]);
    }

    fn write(&self, path: &str, contents: &str) {
        let file = self.dir.join(path);
        fs::create_dir_all(file.parent().expect("path has a parent")).expect("create dirs");
        fs::write(&file, contents).expect("write file");
    }

    fn branch(&self, name: &str) {
        git(&self.dir, ["checkout", "-b", name]);
    }

    fn rename(&self, from: &str, to: &str, message: &str) {
        git(&self.dir, ["mv", from, to]);
        git(&self.dir, ["commit", "-m", message]);
    }

    fn delete(&self, path: &str, message: &str) {
        git(&self.dir, ["rm", path]);
        git(&self.dir, ["commit", "-m", message]);
    }

    fn gloc(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_gloc"))
            .current_dir(&self.dir)
            .args(args)
            .output()
            .expect("run gloc")
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn git<'a>(dir: &Path, args: impl IntoIterator<Item = &'a str> + std::fmt::Debug) {
    let args: Vec<&str> = args.into_iter().collect();
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "commit.gpgsign=false"])
        .args(&args)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn unclassified_files_fall_back_to_non_blank_counting() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a() {}\n\nfn b() {}\n", "base");
    repo.branch("feature");
    repo.commit(
        "src/lib.rs",
        "fn a() {}\n\nfn b() {}\nfn c() {}\nfn d() {}\n\n",
        "grow",
    );

    let out = repo.gloc(&["--base", "main"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Two code lines and one trailing blank of churn.
    let within = repo.gloc(&["--base", "main", "--max-total", "3"]);
    assert!(within.status.success());
    let over = repo.gloc(&["--base", "main", "--max-total", "2"]);
    assert_eq!(over.status.code(), Some(1));
}

#[test]
fn stub_language_splits_source_and_test_churn() {
    let repo = Repo::new();
    repo.commit("src/lib.stub", "code a\ncode b\n", "base");
    repo.commit("tests/lib.stub", "assert a\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.stub", "code a\ncode b\ncode c\n", "grow");
    repo.commit("tests/lib.stub", "assert a\nassert b\n\nassert c\n", "grow");

    // src/ is source churn; tests/ matches the stub language's test globs,
    // so its non-blank lines are test churn and its blank line is blank churn.

    // The gate counts every bucket: churn is 4.
    let over = repo.gloc(&["--base", "main", "--max-total", "3"]);
    assert_eq!(over.status.code(), Some(1));
    let within = repo.gloc(&["--base", "main", "--max-total", "4"]);
    assert!(within.status.success());
}

#[test]
fn fails_over_the_max_total_threshold() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a() {}\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a() {}\nfn b() {}\nfn c() {}\n", "grow");

    let under = repo.gloc(&["--base", "main", "--max-total", "2"]);
    assert!(under.status.success());

    let over = repo.gloc(&["--base", "main", "--max-total", "1"]);
    assert_eq!(over.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&over.stderr).contains("max-total"));
}

#[test]
fn pure_rename_adds_no_churn() {
    let repo = Repo::new();
    repo.commit("old.txt", "one\n", "base");
    repo.branch("feature");
    repo.rename("old.txt", "new.txt", "move");

    let out = repo.gloc(&["--base", "main"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("new.txt"), "table: {stdout}");

    let within = repo.gloc(&["--base", "main", "--max-total", "0"]);
    assert!(within.status.success());
}

#[test]
fn deleted_file_counts_removed_lines() {
    let repo = Repo::new();
    repo.commit("gone.txt", "one\ntwo\nthree\n", "base");
    repo.branch("feature");
    repo.delete("gone.txt", "drop");

    let out = repo.gloc(&["--base", "main"]);
    assert!(out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("gone.txt"),
        "table: {}",
        String::from_utf8_lossy(&out.stdout)
    );

    let over = repo.gloc(&["--base", "main", "--max-total", "2"]);
    assert_eq!(over.status.code(), Some(1));
}

#[test]
fn unknown_base_ref_is_an_error_not_a_crash() {
    let repo = Repo::new();
    repo.commit("a.txt", "x\n", "base");

    let out = repo.gloc(&["--base", "does-not-exist"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("failed"));
}

#[test]
fn exclude_glob_drops_files_from_the_table_and_total() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.commit("Cargo.lock", "one\ntwo\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn b()\n", "grow");
    repo.commit("Cargo.lock", "one\ntwo\nthree\nfour\n", "bump");

    // Three lines of churn: 2 from the lockfile, 1 from the source file.
    let over = repo.gloc(&["--base", "main", "--max-total", "2"]);
    assert_eq!(over.status.code(), Some(1));

    let out = repo.gloc(&["--base", "main", "--exclude", "**/*.lock"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("src/lib.rs"), "table: {stdout}");
    assert!(!stdout.contains("Cargo.lock"), "table: {stdout}");

    let within = repo.gloc(&[
        "--base",
        "main",
        "--exclude",
        "**/*.lock",
        "--max-total",
        "2",
    ]);
    assert!(within.status.success());
}

#[test]
fn include_glob_acts_as_an_allowlist() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.commit("doc/guide.md", "# guide\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn b()\n", "grow");
    repo.commit("doc/guide.md", "# guide\n# more\n", "grow");

    let out = repo.gloc(&["--base", "main", "--include", "src/**"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("src/lib.rs"), "table: {stdout}");
    assert!(!stdout.contains("doc/guide.md"), "table: {stdout}");
    // Total churn is 1, so a stricter gate passes only because doc/ is out.
    let within = repo.gloc(&["--base", "main", "--include", "src/**", "--max-total", "1"]);
    assert!(within.status.success());
}

#[test]
fn regex_flags_filter_paths() {
    let repo = Repo::new();
    repo.commit("src/gen/old.rs", "fn a()\n", "base");
    repo.commit("src/app.rs", "fn a()\n", "base");
    repo.branch("feature");
    repo.commit("src/gen/old.rs", "fn a()\nfn b()\n", "grow");
    repo.commit("src/app.rs", "fn a()\nfn b()\n", "grow");

    let out = repo.gloc(&["--base", "main", "--exclude-re", "^src/gen/"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("src/gen/old.rs"), "table: {stdout}");
    assert!(stdout.contains("src/app.rs"), "table: {stdout}");

    let out = repo.gloc(&["--base", "main", "--include-re", "gen"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("src/gen/old.rs"), "table: {stdout}");
    assert!(!stdout.contains("src/app.rs"), "table: {stdout}");
}

#[test]
fn config_file_applies_and_cli_overrides_per_option() {
    let repo = Repo::new();
    repo.commit(".gloc.toml", "exclude = [\"**/*.lock\"]\n", "config");
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.commit("Cargo.lock", "one\ntwo\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn b()\n", "grow");
    repo.commit("Cargo.lock", "one\ntwo\nthree\nfour\n", "bump");

    // The config file's exclude keeps the lockfile out on its own.
    let out = repo.gloc(&["--base", "main"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("Cargo.lock"), "table: {stdout}");

    // A CLI --exclude replaces the config list for that option, so the
    // lockfile (no longer excluded) shows up while src/ is dropped.
    let out = repo.gloc(&["--base", "main", "--exclude", "src/**"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Cargo.lock"), "table: {stdout}");
    assert!(!stdout.contains("src/lib.rs"), "table: {stdout}");
}

#[test]
fn config_file_sets_the_churn_limits_and_cli_overrides_them() {
    let repo = Repo::new();
    repo.commit(".gloc.toml", "max-total = 1\n", "config");
    repo.commit("a.txt", "one\ntwo\n", "base");
    repo.branch("feature");
    repo.commit("a.txt", "one\ntwo\nthree\nfour\n", "grow");

    // The file's limit alone fails the gate.
    let over = repo.gloc(&["--base", "main"]);
    assert_eq!(over.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&over.stderr).contains("max-total"),
        "stderr: {}",
        String::from_utf8_lossy(&over.stderr)
    );

    // A looser CLI limit overrides the file's.
    let looser = repo.gloc(&["--base", "main", "--max-total", "10"]);
    assert!(
        looser.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&looser.stderr)
    );
}

#[test]
fn gitignore_skips_tracked_but_ignored_files() {
    let repo = Repo::new();
    repo.commit(".gitignore", "secret*\n", "ignore rules");
    repo.commit_forced("secret.txt", "one\ntwo\n", "force add");
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.branch("feature");
    repo.commit_forced("secret.txt", "one\ntwo\nthree\n", "grow");
    repo.commit("src/lib.rs", "fn a()\nfn b()\n", "grow");

    // Default: the ignored file's churn does not count.
    let out = repo.gloc(&["--base", "main"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("secret.txt"), "table: {stdout}");
    let within = repo.gloc(&["--base", "main", "--max-total", "1"]);
    assert!(within.status.success());

    // --no-gitignore counts it after all.
    let out = repo.gloc(&["--base", "main", "--no-gitignore"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("secret.txt"), "table: {stdout}");
    let over = repo.gloc(&["--base", "main", "--no-gitignore", "--max-total", "1"]);
    assert_eq!(over.status.code(), Some(1));
}

#[test]
fn nested_gitignore_whitelist_applies() {
    let repo = Repo::new();
    repo.commit(".gitignore", "*.log\n", "ignore rules");
    repo.commit("sub/.gitignore", "!keep.log\n", "whitelist");
    repo.commit_forced("sub/keep.log", "a\n", "force add");
    repo.commit_forced("sub/other.log", "x\n", "force add");
    repo.branch("feature");
    repo.commit_forced("sub/keep.log", "a\nb\n", "grow");
    repo.commit_forced("sub/other.log", "x\ny\n", "grow");

    let out = repo.gloc(&["--base", "main"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("sub/keep.log"), "table: {stdout}");
    assert!(!stdout.contains("sub/other.log"), "table: {stdout}");
}

#[test]
fn invalid_patterns_are_errors_not_crashes() {
    let repo = Repo::new();
    repo.commit("a.txt", "x\n", "base");

    let out = repo.gloc(&["--base", "main", "--exclude-re", "("]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid regex"));

    let out = repo.gloc(&["--base", "main", "--exclude", "["]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid glob"));
}

#[test]
fn malformed_config_file_is_an_error() {
    let repo = Repo::new();
    repo.commit("a.txt", "x\n", "base");
    repo.commit(".gloc.toml", "exclude = [", "broken toml");

    let out = repo.gloc(&["--base", "main"]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(".gloc.toml"), "stderr: {stderr}");
}

#[test]
fn unknown_config_keys_are_ignored() {
    let repo = Repo::new();
    repo.commit("a.txt", "x\n", "base");
    repo.commit(".gloc.toml", "future-option = true\n", "from the future");

    let out = repo.gloc(&["--base", "main"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn whitespace_only_changes_count_by_default_and_with_the_flag() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a() {}\nfn b() {}\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a() {}\n    fn b() {}\n", "reindent");

    // The reindentation is two lines of churn by default.
    let over = repo.gloc(&["--base", "main", "--max-total", "0"]);
    assert_eq!(over.status.code(), Some(1));

    // --ignore-whitespace drops it to zero.
    let out = repo.gloc(&["--base", "main", "--ignore-whitespace", "--max-total", "0"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn config_file_can_ignore_whitespace_changes() {
    let repo = Repo::new();
    repo.commit(".gloc.toml", "ignore-whitespace = true\n", "config");
    repo.commit("src/lib.rs", "fn a() {}\nfn b() {}\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a() {}\n    fn b() {}\n", "reindent");

    let out = repo.gloc(&["--base", "main", "--max-total", "0"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(all(feature = "css", feature = "html"))]
#[test]
fn html_and_css_churn_counts_comments_as_comments() {
    let repo = Repo::new();
    repo.commit(
        "src/index.html",
        concat!(
            "<html>\n",
            "  <body>\n",
            "    <h1>Hi</h1>\n",
            "  </body>\n",
            "</html>\n",
        ),
        "base",
    );
    repo.commit("src/site.css", "body {\n  margin: 0;\n}\n", "base");
    repo.branch("feature");
    repo.commit(
        "src/index.html",
        concat!(
            "<html>\n",
            "  <body>\n",
            "    <h1>Hi</h1>\n",
            "    <!-- nav goes here -->\n", // comment
            "    <nav>Menu</nav>\n",        // source
            "  </body>\n",
            "</html>\n",
        ),
        "nav",
    );
    repo.commit(
        "src/site.css",
        concat!(
            "body {\n",
            "  margin: 0;\n",
            "}\n",
            "\n",                        // blank
            "/* brand color */\n",       // comment
            "h1 {\n",                    // source
            "  color: rebeccapurple;\n", // source
            "}\n",                       // source
        ),
        "brand",
    );

    // Churn is 7: one comment + one source line in index.html, then one
    // blank + one comment + three source lines in site.css.
    let within = repo.gloc(&["--base", "main", "--max-total", "7"]);
    assert!(
        within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&within.stderr)
    );
    let over = repo.gloc(&["--base", "main", "--max-total", "6"]);
    assert_eq!(over.status.code(), Some(1));
}

#[cfg(feature = "ini")]
#[test]
fn ini_pr_splits_comment_and_source_churn() {
    let repo = Repo::new();
    repo.commit("app.conf", "[server]\n", "base");
    repo.branch("feature");
    repo.commit(
        "app.conf",
        concat!(
            "[server]\n",                       // code: unchanged
            "\n",                               // blank
            "; Where it listens.\n",            // comment: semicolon style
            "host = localhost\n",               // source
            "port = 8080  # the listen port\n", // source: trailing comment
            "color = \"#not-a-comment\"\n",     // source: hash inside a value
        ),
        "serve",
    );

    // Churn is 5: a blank, a comment, and three source lines (the trailing
    // comment and the hash inside a value both stay source).
    let within = repo.gloc(&["--base", "main", "--max-total", "5"]);
    assert!(
        within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&within.stderr)
    );
    let over = repo.gloc(&["--base", "main", "--max-total", "4"]);
    assert_eq!(over.status.code(), Some(1));

    let src_over = repo.gloc(&["--base", "main", "--max-src", "2"]);
    assert_eq!(src_over.status.code(), Some(1));
}

#[cfg(feature = "json")]
#[test]
fn json_churn_counts_jsonc_comments_as_comments() {
    let repo = Repo::new();
    repo.commit(
        "config.json",
        concat!(
            "{\n",
            "  \"name\": \"app\",\n",
            "  \"deps\": {\"x\": 1},\n",
            "}\n",
        ),
        "base",
    );
    repo.branch("feature");
    repo.commit(
        "config.json",
        concat!(
            "{\n",
            "  // the app name\n",                   // comment
            "  \"name\": \"app\",\n",                // source
            "  \"deps\": {\"x\": 1},\n",             // source
            "  \"url\": \"https://example.com\",\n", // source: // inside a string
            "}\n",
            "\n", // blank
        ),
        "grow",
    );

    // Churn is 3: one comment, one source, and one blank line.
    let within = repo.gloc(&["--base", "main", "--max-total", "3"]);
    assert!(
        within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&within.stderr)
    );
    let over = repo.gloc(&["--base", "main", "--max-total", "2"]);
    assert_eq!(over.status.code(), Some(1));

    // The source gate sees its own bucket; a `//` inside a string value
    // stays source, so source churn is 1.
    let src_within = repo.gloc(&["--base", "main", "--max-src", "1"]);
    assert!(
        src_within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&src_within.stderr)
    );
    let src_over = repo.gloc(&["--base", "main", "--max-src", "0"]);
    assert_eq!(src_over.status.code(), Some(1));
}

#[cfg(feature = "python")]
#[test]
fn python_pr_splits_source_test_and_comment_churn() {
    let repo = Repo::new();
    repo.commit(
        "src/app.py",
        concat!(
            "def greet(name):\n",
            "    \"\"\"Greet someone.\"\"\"\n",
            "    return f\"hello {name}\"\n",
        ),
        "base",
    );
    repo.branch("feature");
    repo.commit(
        "src/app.py",
        concat!(
            "def greet(name):\n",
            "    \"\"\"Greet someone.\"\"\"\n",
            "    return f\"hello {name}\"\n",
            "\n",                               // blank
            "# A loud greeting.\n",             // comment
            "def shout(name):\n",               // source
            "    return greet(name).upper()\n", // source
        ),
        "shout",
    );
    repo.commit(
        "tests/test_app.py",
        concat!(
            "from app import greet\n",
            "\n",
            "def test_greets():\n",
            "    assert greet(\"x\") == \"hello x\"\n",
        ),
        "integration test",
    );

    // Churn is 8: blank + comment + two source lines in app.py, then
    // three test lines and a blank in tests/test_app.py.
    let within = repo.gloc(&["--base", "main", "--max-total", "8"]);
    assert!(
        within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&within.stderr)
    );
    let over = repo.gloc(&["--base", "main", "--max-total", "7"]);
    assert_eq!(over.status.code(), Some(1));

    // The source and test gates see their own buckets.
    let src_over = repo.gloc(&["--base", "main", "--max-src", "1"]);
    assert_eq!(src_over.status.code(), Some(1));
    let test_over = repo.gloc(&["--base", "main", "--max-test", "2"]);
    assert_eq!(test_over.status.code(), Some(1));
}

#[cfg(feature = "xml")]
#[test]
fn xml_pr_splits_comment_and_source_churn() {
    let repo = Repo::new();
    repo.commit("conf.xml", "<config>\n</config>\n", "base");
    repo.branch("feature");
    repo.commit(
        "conf.xml",
        concat!(
            "<config>\n",                // code: unchanged
            "\n",                        // blank
            "<!-- Where it\n",           // comment: block comment start
            "     listens. -->\n",       // comment: block comment end
            "<server port=\"8080\"/>\n", // source
            "<debug on=\"false\"/>\n",   // source
            "</config>\n",               // code: unchanged
        ),
        "serve",
    );

    // Churn is 5: a blank, a two-line block comment, and two source lines.
    let within = repo.gloc(&["--base", "main", "--max-total", "5"]);
    assert!(
        within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&within.stderr)
    );
    let over = repo.gloc(&["--base", "main", "--max-total", "4"]);
    assert_eq!(over.status.code(), Some(1));

    let src_over = repo.gloc(&["--base", "main", "--max-src", "1"]);
    assert_eq!(src_over.status.code(), Some(1));
}

#[cfg(feature = "rust")]
#[test]
fn rust_pr_splits_source_test_comment_and_blank_churn() {
    let repo = Repo::new();
    repo.commit(
        "src/lib.rs",
        concat!(
            "fn greet(name: &str) -> String {\n",
            "    format!(\"hello {name}\")\n",
            "}\n",
        ),
        "base",
    );
    repo.branch("feature");
    repo.commit(
        "src/lib.rs",
        concat!(
            "fn greet(name: &str) -> String {\n",
            "    format!(\"hello {name}\")\n",
            "}\n",
            "\n",                                               // blank
            "/// Greets loudly.\n",                             // comment
            "fn shout(name: &str) -> String {\n",               // source
            "    format!(\"HELLO {name}\") // note\n",          // source: trailing comment
            "}\n",                                              // source
            "\n",                                               // blank
            "#[cfg(test)]\n",                                   // test
            "mod tests {\n",                                    // test
            "    use super::*;\n",                              // test
            "\n",                                               // blank
            "    #[test]\n",                                    // test
            "    fn greets() {\n",                              // test
            "        assert_eq!(greet(\"x\"), \"hello x\");\n", // test
            "    }\n",                                          // test
            "}\n",                                              // test
        ),
        "shout and inline tests",
    );
    repo.commit(
        "tests/it.rs",
        concat!(
            "#[test]\n",
            "fn it_works() {\n",
            "    assert_eq!(2 + 2, 4);\n",
            "}\n",
        ),
        "integration test",
    );
    repo.commit(
        "src/shape.rs",
        concat!(
            "#[derive(Debug)]\n", // an attribute that is not about tests
            "struct Shape;\n",
            "\n",
            "fn area(w: u64, h: u64) -> u64 {\n",
            "    w * h\n",
            "}\n",
        ),
        "shape",
    );

    // Total churn is 25 across the three files: eight test lines, three
    // source, one comment, and three blanks in src/lib.rs, then shape.rs
    // and tests/it.rs.
    let within = repo.gloc(&["--base", "main", "--max-total", "25"]);
    assert!(within.status.success());
    let over = repo.gloc(&["--base", "main", "--max-total", "24"]);
    assert_eq!(over.status.code(), Some(1));
}

#[cfg(feature = "rust")]
#[test]
fn block_comment_spanning_hunks_counts_as_comment() {
    let repo = Repo::new();
    repo.commit(
        "src/lib.rs",
        concat!(
            "fn a() {}\n",
            "/* long block\n",
            "   comment\n",
            "   end */\n",
            "fn b() {}\n",
        ),
        "base",
    );
    repo.branch("feature");
    // Lines inserted inside the comment, plus code appended after it: two
    // hunks, with the comment's delimiters outside both hunks' context.
    repo.commit(
        "src/lib.rs",
        concat!(
            "fn a() {}\n",
            "/* long block\n",
            "   comment\n",
            "   inserted one\n",
            "   inserted two\n",
            "   end */\n",
            "fn b() {}\n",
            "fn c() {}\n",
        ),
        "grow",
    );

    let out = repo.gloc(&["--base", "main"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Two comment lines inserted inside the block comment plus one source
    // line appended after it.
    let within = repo.gloc(&["--base", "main", "--max-total", "3"]);
    assert!(within.status.success());
    let over = repo.gloc(&["--base", "main", "--max-total", "2"]);
    assert_eq!(over.status.code(), Some(1));
}

#[cfg(feature = "rust")]
#[test]
fn crlf_file_classifies_comments_and_code() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a() {}\r\n", "base");
    repo.branch("feature");
    repo.commit(
        "src/lib.rs",
        "fn a() {}\r\n// note\r\n\r\nfn b() {}\r\n",
        "grow",
    );

    let out = repo.gloc(&["--base", "main"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // A comment, a blank, and a code line of churn across CRLF line endings.
    let within = repo.gloc(&["--base", "main", "--max-total", "3"]);
    assert!(within.status.success());
    let over = repo.gloc(&["--base", "main", "--max-total", "2"]);
    assert_eq!(over.status.code(), Some(1));
}

#[test]
fn style_flag_picks_the_table_border_style() {
    let repo = Repo::new();
    repo.commit("a.txt", "one\n", "base");
    repo.branch("feature");
    repo.commit("a.txt", "one\ntwo\n", "grow");

    // The default style is borderless.
    let plain = repo.gloc(&["--base", "main"]);
    assert!(
        plain.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&plain.stderr)
    );
    assert!(
        !String::from_utf8_lossy(&plain.stdout).contains('|'),
        "table: {}",
        String::from_utf8_lossy(&plain.stdout)
    );

    let bordered = repo.gloc(&["--base", "main", "--style", "ascii"]);
    assert!(
        bordered.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&bordered.stderr)
    );
    assert!(
        String::from_utf8_lossy(&bordered.stdout).contains('|'),
        "table: {}",
        String::from_utf8_lossy(&bordered.stdout)
    );

    let out = repo.gloc(&["--base", "main", "--style", "nonsense"]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn depth_flag_rolls_files_up_into_directories() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.commit("src/app.rs", "fn b()\n", "base");
    repo.commit("README.md", "# gloc\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn a2()\n", "grow");
    repo.commit("src/app.rs", "fn b()\nfn b2()\n", "grow");
    repo.commit("README.md", "# gloc\n# more\n", "grow");

    // Depth 1: one row per top-level folder; the root file stands alone.
    // Total churn is 3, one added line in each file, unchanged by the
    // rollup.
    let out = repo.gloc(&["--base", "main", "--depth", "1"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("README.md"), "table: {stdout}");
    assert!(!stdout.contains("src/lib.rs"), "table: {stdout}");
    assert!(!stdout.contains("src/app.rs"), "table: {stdout}");
    let within = repo.gloc(&["--base", "main", "--depth", "1", "--max-total", "3"]);
    assert!(within.status.success());
    let over = repo.gloc(&["--base", "main", "--depth", "1", "--max-total", "2"]);
    assert_eq!(over.status.code(), Some(1));

    // Depth 0 has no meaning while --total-only does not exist yet.
    let out = repo.gloc(&["--base", "main", "--depth", "0"]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn total_only_prints_the_repo_churn_as_a_single_number() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.commit("README.md", "# gloc\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn a2()\n", "grow");
    repo.commit("README.md", "# gloc\n# more\n", "grow");

    let out = repo.gloc(&["--base", "main", "--total-only"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "2");

    // The gate still applies.
    let over = repo.gloc(&["--base", "main", "--total-only", "--max-total", "1"]);
    assert_eq!(over.status.code(), Some(1));

    // --total-only and --depth are two answers to the same question.
    let out = repo.gloc(&["--base", "main", "--total-only", "--depth", "1"]);
    assert_eq!(out.status.code(), Some(2));
}

#[cfg(feature = "rust")]
#[test]
fn max_src_and_max_test_gate_their_buckets() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.commit("tests/x.rs", "assert a()\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn b()\nfn c()\n", "grow");
    repo.commit(
        "tests/x.rs",
        "assert a()\nassert b()\nassert c()\nassert d()\n",
        "grow",
    );

    // Source churn is 2, test churn is 3, and the gates are inclusive.
    let within = repo.gloc(&["--base", "main", "--max-src", "2", "--max-test", "3"]);
    assert!(
        within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&within.stderr)
    );

    let src_over = repo.gloc(&["--base", "main", "--max-src", "1"]);
    assert_eq!(src_over.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&src_over.stderr).contains("max-src"),
        "stderr: {}",
        String::from_utf8_lossy(&src_over.stderr)
    );

    let test_over = repo.gloc(&["--base", "main", "--max-test", "2"]);
    assert_eq!(test_over.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&test_over.stderr).contains("max-test"),
        "stderr: {}",
        String::from_utf8_lossy(&test_over.stderr)
    );

    // Every violated gate is reported, not just the first.
    let both = repo.gloc(&["--base", "main", "--max-src", "1", "--max-test", "2"]);
    assert_eq!(both.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&both.stderr);
    assert!(stderr.contains("max-src"), "stderr: {stderr}");
    assert!(stderr.contains("max-test"), "stderr: {stderr}");
}

#[test]
fn config_file_can_request_the_simple_table() {
    let repo = Repo::new();
    repo.commit(".gloc.toml", "simple = true\n", "config");
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn b()\n", "grow");

    // No flag needed: the config file switches to the compact table.
    let out = repo.gloc(&["--base", "main"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("source +/-"), "table: {stdout}");
    assert!(!stdout.contains("blank +"), "table: {stdout}");
}

#[test]
fn markdown_style_emits_a_valid_gfm_table() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn b()\n", "grow");

    let out = repo.gloc(&["--base", "main", "--style", "markdown"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);

    // Every row of a GFM table must have the same number of cells, or
    // GitHub refuses to render the block at all. The grouped two-row
    // header (with its column spans) broke this; the flat header with
    // signed column names is the markdown shape.
    let cell_counts: Vec<usize> = stdout
        .lines()
        .map(|line| line.matches('|').count())
        .collect();
    assert!(
        cell_counts.windows(2).all(|pair| pair[0] == pair[1]),
        "table: {stdout}"
    );
    assert!(stdout.contains("blank +"), "table: {stdout}");
    assert!(!stdout.contains("| blank |"), "table: {stdout}");
}

#[test]
fn simple_flag_prints_the_source_columns_only() {
    let repo = Repo::new();
    repo.commit("src/lib.rs", "fn a()\n", "base");
    repo.branch("feature");
    repo.commit("src/lib.rs", "fn a()\nfn b()\nfn c()\n", "grow");

    // The default table carries every bucket.
    let out = repo.gloc(&["--base", "main"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("blank +"), "table: {stdout}");
    assert!(stdout.contains("source +"), "table: {stdout}");

    // --simple collapses them into one signed source column plus its sum.
    let out = repo.gloc(&["--base", "main", "--simple"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("source +/-"), "table: {stdout}");
    assert!(stdout.contains("+2 / -0"), "table: {stdout}");
    assert!(stdout.contains("source churn"), "table: {stdout}");
    assert!(!stdout.contains("blank"), "table: {stdout}");
    assert!(!stdout.contains("comment"), "table: {stdout}");
}

#[cfg(feature = "toml")]
#[test]
fn toml_pr_splits_comment_and_source_churn() {
    let repo = Repo::new();
    repo.commit("Cargo.toml", "[package]\nname = \"demo\"\n", "base");
    repo.branch("feature");
    repo.commit(
        "Cargo.toml",
        concat!(
            "[package]\n",                      // code: unchanged
            "name = \"demo\"\n",                // code: unchanged
            "\n",                               // blank
            "# Where the demo listens.\n",      // comment
            "[server]\n",                       // source
            "port = 8080  # the listen port\n", // source: trailing comment
            "host = \"#not-a-comment\"\n",      // source: hash inside a string
        ),
        "serve",
    );

    // Churn is 5: a blank, a comment, and three source lines (the trailing
    // comment and the in-string hash both stay source).
    let within = repo.gloc(&["--base", "main", "--max-total", "5"]);
    assert!(
        within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&within.stderr)
    );
    let over = repo.gloc(&["--base", "main", "--max-total", "4"]);
    assert_eq!(over.status.code(), Some(1));

    let src_over = repo.gloc(&["--base", "main", "--max-src", "2"]);
    assert_eq!(src_over.status.code(), Some(1));
}

#[cfg(feature = "yaml")]
#[test]
fn yaml_pr_splits_comment_and_source_churn() {
    let repo = Repo::new();
    repo.commit("ci.yml", "service:\n  name: demo\n", "base");
    repo.branch("feature");
    repo.commit(
        "ci.yml",
        concat!(
            "service:\n",                        // code: unchanged
            "  name: demo\n",                    // code: unchanged
            "\n",                                // blank
            "# Where the job runs.\n",           // comment
            "  port: 8080  # the listen port\n", // source: trailing comment
            "  color: \"#not-a-comment\"\n",     // source: hash inside a string
            "  script: |\n",                     // source
            "    # not a comment\n",             // source: block scalar content
        ),
        "serve",
    );

    // Churn is 6: a blank, a comment, and four source lines (the trailing
    // comment, the in-string hash, and the block scalar all stay source).
    let within = repo.gloc(&["--base", "main", "--max-total", "6"]);
    assert!(
        within.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&within.stderr)
    );
    let over = repo.gloc(&["--base", "main", "--max-total", "5"]);
    assert_eq!(over.status.code(), Some(1));

    let src_over = repo.gloc(&["--base", "main", "--max-src", "3"]);
    assert_eq!(src_over.status.code(), Some(1));
}
