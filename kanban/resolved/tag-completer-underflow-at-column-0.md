---
id: tag-completer-underflow-at-column-0
status: resolved
commit_ref: 2c8abcb resolved hang on newline in link
seq: 200
history:
- status: issue
  commit_ref: 2c8abcb resolved hang on newline in link
- status: resolved
  commit_ref: 2c8abcb resolved hang on newline in link
---

# Tag Completer Underflow At Column 0

## Summary

`TagCompleter::construct` computes `character - 1` on a `usize`. When a
completion is requested with the cursor at column 0 on a line that contains a
`#` tag, this underflows: in debug it panics (`attempt to subtract with
overflow`), in release it wraps to `usize::MAX`.

## Problem

`src/completion/tag_completer.rs:56`:

```rust
let preceding_character = character - 1;
```

The line must contain a `#...` for `PARTIAL_TAG_REGEX` to produce a capture and
reach this line; e.g. a heading line `# Lorem Ipsum` with the cursor at column 0.

- **debug**: panics, aborting the completion request thread.
- **release**: `character - 1` wraps to `usize::MAX`, so the
  `preceding_character >= full.range().start` / `< full.range().end` checks are
  effectively meaningless (always false here), silently suppressing a legitimate
  completion rather than crashing — but the underflow is still a latent bug.

Found while tracing [[cpu-hang-in-link-wrapped-links]] via a full
position-sweep of the completion handlers. Same family as
[[wikilink-completer-underflow-on-empty-line]].

## Hypotheses

Not a hypothesis — root cause is confirmed: unchecked `usize` subtraction with
no guard for `character == 0`.

## Experiments

- Sweeping every cursor position through `get_completions` over the
  `cpu_hang_newline_vault` document reproduces the debug panic at L0C0.

## Resolution

Fixed in `src/completion/tag_completer.rs`: replaced `character - 1` with
`character.checked_sub(1)?`, so a cursor at column 0 cleanly yields no tag
completion instead of underflowing. Regression test
`tests::completer_underflow::tag_completer_no_underflow_at_column_0`
(completion at line 0, column 0 on the heading line) — verified to panic before
the fix and pass after. Full suite green (77 passing).

