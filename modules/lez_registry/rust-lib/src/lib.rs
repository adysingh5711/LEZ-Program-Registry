//! lez_registry.lidl is the contract. The builder generates the `LezRegistryModule` trait from it.
//! Each method forwards to `registry_ffi::call` under the contract's own name. No rule lives here.

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/provider_gen.rs"));

#[derive(Default)]
struct Registry;

impl LezRegistryModule for Registry {
    fn resolve_program(&mut self, args: String) -> String { registry_ffi::call("resolveProgram", &args) }
    fn get_idl(&mut self, args: String) -> String { registry_ffi::call("getIdl", &args) }
    fn list_entries(&mut self, args: String) -> String { registry_ffi::call("listEntries", &args) }
    fn search_entries(&mut self, args: String) -> String { registry_ffi::call("searchEntries", &args) }
    fn entries_by_author(&mut self, args: String) -> String { registry_ffi::call("entriesByAuthor", &args) }
    fn third_party_entries(&mut self, args: String) -> String { registry_ffi::call("thirdPartyEntries", &args) }
    fn local_mark(&mut self, args: String) -> String { registry_ffi::call("localMark", &args) }
    fn set_local_mark(&mut self, args: String) -> String { registry_ffi::call("setLocalMark", &args) }
    fn get_config(&mut self, args: String) -> String { registry_ffi::call("getConfig", &args) }
    fn set_config(&mut self, args: String) -> String { registry_ffi::call("setConfig", &args) }
}

#[no_mangle]
pub extern "Rust" fn logos_module_install() {
    install::<Registry>();
}
