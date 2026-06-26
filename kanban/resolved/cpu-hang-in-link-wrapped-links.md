---
id: cpu-hang-in-link-wrapped-links
status: resolved
commit_ref: 152db0f fix type in UnresolvedFile variant name
seq: 100
history:
- status: issue
  commit_ref: c650b77 version bump
- status: resolved
  commit_ref: 152db0f fix type in UnresolvedFile variant name
---

# CPU Hang In Link-wrapped Links

## Summary

When a markdown document contains an inline link whose link text is split
across a newline, and that link is enclosed in parentheses, markdown-oxide
makes the editor's main thread spin at 100%. It cannot recover and must be 
killed with SIGKILL.

## Problem

Line-breaks inside the path portion of a link (or wikilink) cause catastrophic
hang.

## Hypotheses

I have not read the code yet, this is just a guess from past experience.

1. Parsing or completion-testing of the link is accepting the '\n' as part of
   the path, leading to an Err result somewhere that's being interpreted as a
   failure to find rather than an actual unrecoverable error in the path. The loop
   that searches for matching files continues searching, thinking that Err results
   mean that the file wasn't found in the *current* location, but this will
   *never* be found. 
   **Where to look**: link-completion, directory search code.
2. Custom parsing code is trying to segment the input in some way, encounters
   the unexpected newline in a nested parse, and rejects it. The newline is
   pushed back into the parse input to be reattempted, but the only reattempt
   branch is the same one that rejected it.
   **Where to look:** link internal parsing (e.g. looking for '|' separators
   and '#' refinements, etc)
 
## Experiments

- Create a test with the offending pattern, guarded by a timeout. Use this to attach
  a debugger and see exactly where the failure is. 
  - [cpu hang test](../../src/tests/cpu_hang_newline_link.rs)
  - status: RESOLVED. Root cause found by sweeping every LSP handler over every
    cursor position in the offending document with a per-call watchdog thread.
    `semantic_tokens_full` was the culprit (it is disabled when the client sends
    no semantic-tokens capability, which is why the first naive test missed it —
    but it is on by default and enabled by real editors).

## Root Cause

Neither hypothesis was correct. The newline *is* accepted into the parsed
reference (the link `[natus\nerror](#sit)` parses fine), but the resulting
`Reference` has a range that **spans two lines**: `start {line: 2, char: 53}`,
`end {line: 3, char: 12}`.

`src/tokens.rs` computed each semantic token's length as:

```rust
length: range.end.character - range.start.character   // 12 - 53
```

A semantic token may not span lines (LSP spec), so for a wrapped link
`end.character < start.character`, and the `u32` subtraction underflows:

- **debug**: panics (`attempt to subtract with overflow`) — a red herring.
- **release** (shipped): silently wraps to `length: 4294967255`. markdown-oxide
  sends the editor a token claiming to be ~4.3 billion characters long, and the
  **editor's** main thread spins at 100% trying to highlight it. This matches the
  report ("makes the *editor's* main thread spin"); the spin is in the client,
  not in markdown-oxide, and there is no panic to catch in production.

Two sibling latent underflows were also found during the sweep (separate bugs,
panic only in debug, not the reported hang):
- `src/completion/tag_completer.rs:56` — `character - 1` at column 0.
- `src/completion/link_completer.rs:468` — `line_chars.len() - 1` on an empty line.

## Resolution

Fixed in `src/tokens.rs`: a `token_length` helper clamps multi-line references to
the remainder of their start line and uses `saturating_sub`; the delta_line /
delta_start computations also use `saturating_sub` defensively. Regression test
in `src/tests/cpu_hang_newline_link.rs` asserts no panic (debug) and a plausible
token length (release). Full suite green (75 passing).

