use std::path::Path;

use tower_lsp::lsp_types::{
    ClientCapabilities, PartialResultParams, SemanticTokensParams, SemanticTokensResult,
    TextDocumentIdentifier, Url, WorkDoneProgressParams,
};

use crate::{config::Settings, vault::Vault};

static CPU_HANG_VAULT: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/cpu_hang_newline_vault/");

/// Regression test for the CPU hang caused by a link whose text wraps across a
/// newline (e.g. `[natus\nerror](#sit)`).
///
/// Such a link parses into a reference whose range starts on one line and ends
/// on the next. `semantic_tokens_full` computed each token's length as
/// `range.end.character - range.start.character`, which underflows when the end
/// is on a later line (end.character < start.character). In debug that panics;
/// in release it wraps to a ~4-billion `u32`, and the editor then spins its main
/// thread at 100% trying to highlight an impossibly long token.
#[test]
fn cpu_hang_newline_link() {
    let settings =
        Settings::new(Path::new(CPU_HANG_VAULT), &ClientCapabilities::default()).unwrap();
    assert!(
        settings.semantic_tokens,
        "test requires semantic tokens enabled to exercise the bug"
    );

    let vault = Vault::construct_vault(&settings, Path::new(CPU_HANG_VAULT)).unwrap();
    let file = Path::new(CPU_HANG_VAULT).join("bad_link.md");
    let uri = Url::from_file_path(&file).unwrap();

    let params = SemanticTokensParams {
        text_document: TextDocumentIdentifier { uri },
        work_done_progress_params: WorkDoneProgressParams::default(),
        partial_result_params: PartialResultParams::default(),
    };

    // Must not panic (debug) and must not emit a wrapped/absurd length (release).
    let res = crate::tokens::semantic_tokens_full(&vault, &file, params, &settings);

    if let Some(SemanticTokensResult::Tokens(tokens)) = res {
        for token in &tokens.data {
            assert!(
                token.length < 10_000,
                "semantic token length is implausibly large ({}); \
                 the newline-link underflow bug is present",
                token.length
            );
        }
    }
}
