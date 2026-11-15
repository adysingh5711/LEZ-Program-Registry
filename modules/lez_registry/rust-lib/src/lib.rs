//! lez_registry.lidl is the contract. The builder generates the `LezRegistryModule` trait from it.
//! Each method forwards to `registry_ffi::call` under the contract's own name. No rule lives here.

// The generated scaffold and its impl need the plugin link (`lp_*` symbols), so unit tests skip them.
mod storage;

#[cfg(not(test))]
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/provider_gen.rs"));

/// The Storage transport of this module (ADR-15): `storage_module` through the module host.
/// Every method that reads an IDL goes through it, so `getIdl` works inside Basecamp with no `logosctl`.
#[cfg(not(test))]
fn call(method: &str, args: &str) -> String {
    use std::sync::OnceLock;
    static BLOBS: OnceLock<storage::ModuleBlobs<storage::Live>> = OnceLock::new();
    let blobs = BLOBS.get_or_init(|| storage::ModuleBlobs::new(storage::Live::default()));
    registry_ffi::call_with(method, args, &|_| Box::new(blobs))
}

#[cfg(not(test))]
#[derive(Default)]
struct Registry;

#[cfg(not(test))]
impl LezRegistryModule for Registry {
    fn resolve_program(&mut self, args: String) -> String { call("resolveProgram", &args) }
    fn get_idl(&mut self, args: String) -> String { call("getIdl", &args) }
    fn list_entries(&mut self, args: String) -> String { call("listEntries", &args) }
    fn search_entries(&mut self, args: String) -> String { call("searchEntries", &args) }
    fn entries_by_author(&mut self, args: String) -> String { call("entriesByAuthor", &args) }
    fn third_party_entries(&mut self, args: String) -> String { call("thirdPartyEntries", &args) }
    fn local_mark(&mut self, args: String) -> String { call("localMark", &args) }
    fn set_local_mark(&mut self, args: String) -> String { call("setLocalMark", &args) }
    fn get_config(&mut self, args: String) -> String { call("getConfig", &args) }
    fn set_config(&mut self, args: String) -> String { call("setConfig", &args) }
    fn get_listing(&mut self, args: String) -> String { call("getListing", &args) }
}

#[cfg(not(test))]
#[no_mangle]
pub extern "Rust" fn logos_module_install() {
    install::<Registry>();
}
