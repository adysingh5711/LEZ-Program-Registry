# Platform support

Basecamp runs on Linux, macOS, Windows and Android. The registry modules are built for the first two.
The states below are for `logos-module-builder` 0.3.3 (`pins.conf`: `MODULE_BUILDER_TAG`). Decision C-10.

| Platform | Build state | What works |
| --- | --- | --- |
| Linux (x86_64) | Built in CI (`.github/workflows/modules.yml`, `scripts/build-lgx.sh`): `nix build .#lgx-portable` for `lez_registry` and `lez_registry_ui`, manifest round trip, SCard link check | Lookup, IDL, search. Rebuild verification (needs a container runtime) |
| macOS (Apple silicon) | Built in CI and on a developer Mac: same steps, plus a `dlopen` and `getConfig` call on the plugin | Lookup, IDL, search. Rebuild verification (needs a container runtime) |
| Windows | Not built. The builder has an `x86_64-windows` cross target and the UI module flake lists it. The core module flake (`systems`) does not, and CI has no Windows job | Expected to work for lookup, IDL and search once a core build exists. Untested |
| Android | Not built. The builder at this version has no Android output for a Rust core module | Expected to work for lookup, IDL and search only. Untested |

Lookup, IDL and search read through `storage_module`, so they need no container. Rebuild verification
runs the guest build locally, so it is desktop only (Linux, macOS).
