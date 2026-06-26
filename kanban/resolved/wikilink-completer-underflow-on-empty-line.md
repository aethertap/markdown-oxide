---
id: wikilink-completer-underflow-on-empty-line
status: resolved
commit_ref: 2c8abcb resolved hang on newline in link
seq: 300
history:
- status: issue
  commit_ref: 2c8abcb resolved hang on newline in link
- status: resolved
  commit_ref: 2c8abcb resolved hang on newline in link
---

# Wikilink Completer Underflow On Empty Line

## Summary

`WikiLinkCompleter::construct` computes `line_chars.len() - 1` on a `usize`.
On an empty line (`len() == 0`) this underflows: in debug it panics (`attempt
to subtract with overflow`), in release it wraps to `usize::MAX`.

## Problem

`src/completion/link_completer.rs:468`:

```rust
let index = line_chars
    .get(0..=(character.min(line_chars.len() - 1)))? // select only the characters up to the cursor
    ...
```

The intent is to clamp the slice end to the last character index. On an empty
line `line_chars.len() - 1` underflows.

- **debug**: panics, aborting the completion request thread.
- **release**: wraps to `usize::MAX`, then `character.min(usize::MAX) ==
  character`; `get(0..=character)` on an empty slice yields `None`, so `?`
  returns early. Harmless by luck in release, but a latent underflow.

Found while tracing [[cpu-hang-in-link-wrapped-links]] via a full
position-sweep of the completion handlers. Same family as
[[tag-completer-underflow-at-column-0]].

## Hypotheses

Not a hypothesis — root cause is confirmed: unchecked `usize` subtraction with
no guard for an empty line.

## Experiments

- Sweeping every cursor position through `get_completions` over the
  `cpu_hang_newline_vault` document reproduces the debug panic on the blank
  line (line 1).

## Resolution

Fixed in `src/completion/link_completer.rs`: compute
`let last_index = line_chars.len().checked_sub(1)?;` and slice with
`character.min(last_index)`, so an empty line bails via `?` instead of
underflowing. Regression test
`tests::completer_underflow::wikilink_completer_no_underflow_on_empty_line`
exercises the implicit empty final line (line 4, length 0) — verified to panic
before the fix and pass after. Note a mid-file blank line carries its `\n`
(length 1) and never triggered this; only a length-0 line does. Full suite green
(77 passing).

