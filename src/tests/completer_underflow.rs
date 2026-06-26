use std::path::{Path, PathBuf};

use tower_lsp::lsp_types::{
    ClientCapabilities, CompletionParams, PartialResultParams, Position, TextDocumentIdentifier,
    TextDocumentPositionParams, Url, WorkDoneProgressParams,
};

use crate::{config::Settings, vault::Vault};

// Reuse the existing vault: line 0 is a heading (`# Lorem Ipsum`). The file ends
// in a newline, so ropey exposes an implicit empty final line (line 4, length 0)
// — a mid-file blank line still carries its `\n` (length 1) and does not underflow.
static VAULT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/cpu_hang_newline_vault/");

fn complete_at(line: u32, character: u32) {
    let settings = Settings::new(Path::new(VAULT), &ClientCapabilities::default()).unwrap();
    let vault = Vault::construct_vault(&settings, Path::new(VAULT)).unwrap();
    let file = Path::new(VAULT).join("bad_link.md");
    let uri = Url::from_file_path(&file).unwrap();
    let opened = vec![file.clone()];

    let params = CompletionParams {
        text_document_position: TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri },
            position: Position { line, character },
        },
        work_done_progress_params: WorkDoneProgressParams::default(),
        partial_result_params: PartialResultParams::default(),
        context: None,
    };

    // Must not panic (debug) — the underflow bugs aborted the request thread here.
    let _ = crate::completion::get_completions(
        &vault,
        &opened as &[PathBuf],
        &params,
        &file,
        &settings,
    );
}

/// Regression for the tag-completer `character - 1` underflow: a completion at
/// column 0 on a line containing a `#` tag (the heading line).
#[test]
fn tag_completer_no_underflow_at_column_0() {
    complete_at(0, 0);
}

/// Regression for the wikilink-completer `line_chars.len() - 1` underflow: a
/// completion on a truly empty line (the implicit final line, length 0).
#[test]
fn wikilink_completer_no_underflow_on_empty_line() {
    complete_at(4, 0);
}
