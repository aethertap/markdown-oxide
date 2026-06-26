use std::path::{Path, PathBuf};

use tower_lsp::lsp_types::{ClientCapabilities, SymbolInformation};

use crate::{config::Settings, vault::Vault};

static CPU_HANG_VAULT:&str = concat!(env!("CARGO_MANIFEST_DIR"),"/src/tests/cpu_hang_newline_vault/");

#[test]
fn cpu_hang_newline_link() {
    let capabilities = ClientCapabilities::default();
    let settings = Settings::new(Path::new(CPU_HANG_VAULT), &capabilities).unwrap();
    let vault = Vault::construct_vault(&settings, Path::new(CPU_HANG_VAULT)).unwrap();
    vault.select_references(Some(Path::new("bad_link\n")));
    vault.to_symbol_informations(&crate::vault::Referenceable::UnresolvedFile( PathBuf::from("bad_link"), &"bad_link".to_owned()));
}
