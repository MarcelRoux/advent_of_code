# Advent of Code

Herein my collection of submissions related to the advent of code.

## Progress

| Submission | Completed |
| :--------- | --------: |
| 1          |           |
| 2          |           |

## Structure

A workspace provides consistent tooling, dependency resolution and a shared lockfile for all submissions.

Annual crates house individual binaries per submission.

## Command Reference

Format check:

```bash
cargo fmt --all -- --check
```

Clippy check:

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

Test suite:

```bash
cargo test --workspace
```

Run a binary:

```bash
cargo run -p aoc-2026 --bin day01
```
