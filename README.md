# gloc (git lines of code)

AI has made it easy to submit 10k+ LOC PRs, but it is extremely difficult to reason
about and properly review these. I want a quick signal in CI that indicates to me
that a PR might be overscoped and needs to be split.

This is a tool that reports source, test, comment, and blank line churn between
a PR branch and its base branch. It is meant to be used as a CI gates to warn
against PRs that add too much code.

Why not use something like `git diff --stat`? Git cannot differentiate between
source, tests, and comments. A typical PR will have a bit of all of these. I am
most concerned about PR *source* churn. Having lots of tests, comments, or
whitespace doesn't change the core business logic and is generally a lot easier
to review than source code, so this just adds noise to the signal. 

## Usage

Build:
```bash
cargo b --release
```

Download: 
```bash
cargo install gloc-diff                # rust support only
cargo install gloc-diff --features all # all supported languages
```

Primary usage is to check how much a branch differs from the default branch:
```bash
gloc --base origin/main [--head HEAD]
```

You can also use it to look at the difference between any two commits:
```bash
gloc --base HEAD~9 --head HEAD~3
```

By default, `gloc` respects your `.gitignore` but this is configurable as well:
```bash
gloc --base origin/main --exclude '*.snap'        # globs are gitignore-style
gloc --base origin/main --exclude 'vendor/'       # a named directory covers its contents
gloc --base origin/main --exclude-re '\.pb\.go$'  # regexes are searched against the whole path
gloc --base origin/main --include-re '\.(rs|py)$' # includes act as an allowlist; excludes beat includes
```

There are many more options you can explore with:
```bash
gloc --help
```

### CI

We ship a reusable GitHub Action, [`action.yaml`](action.yaml):

```yaml
name: gloc

on: [pull_request]

permissions:
  contents: read
  pull-requests: write

concurrency:
  group: gloc-${{ github.event.pull_request.number }}
  cancel-in-progress: true

jobs:
  gloc:
    runs-on: ubuntu-latest
    steps:
      - uses: NoahSchiro/gloc-diff@v1
```

Various defaults are set but you can change the behavior by passing inputs to the
action. These inputs override a `.gloc.toml`. The full input list is documented
in [`action.yaml`](action.yaml).

```yaml
- uses: NoahSchiro/gloc-diff@v1
  with:
    max-src: 500
```

## Features
- Filter files with globs or regex.
- `.gitignore` rules apply by default.
- Per-project `.gloc.toml` config.
- Return non-zero exit code if too many lines are added.

## Config

`.gloc.toml` at the repo root accepts the same options as the flags, and
flags override it:

```toml
include = ["src/**", "crates/*/src/**"]
exclude = ["**/generated/**"]
ignore-whitespace = true
max-src = 500
max-test = 300
max-total = 1000
```

## Supported languages
- [x] Rust
- [x] Python
- [x] Typescript / Javascript
- [x] HTML / CSS (separate `html` and `css` features)
- [x] C
- [x] C++
- [x] C#
- [x] XML
- [x] Java
- [x] Kotlin
- [x] Swift
- [x] Objective-C
- [x] Go
- [x] Groovy
- [x] YAML
- [x] TOML
- [x] INI
- [x] JSON
- [x] Lua

Each language is a cargo feature, and only Rust is enabled by default. This
can be removed with `--no-default-features`. Otherwise, specify which language
you want to use via `--features "lang1","lang2"` and so on. Or `--features all`
if you want all languages.
