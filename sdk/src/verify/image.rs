//! The image id of an ELF, computed the way the program loader does it.
//! Source: logos-execution-zone `lez/programs/program_loader/core/src/lib.rs:198-220` (`compute_image_id`).
//! The user ELF (not the `.bin`, see `user_elf`) is wrapped with the v1compat kernel, encoded, and hashed by `risc0_binfmt`.

use crate::error::SdkError;

/// The user ELF inside a `cargo risczero build` output (`.bin`, a `ProgramBinary`). Those are the bytes the
/// loader stores in its segments. Refuses a binary with another kernel, as the wallet does at deploy
/// (`lez/wallet/src/program_facades/program_loader.rs:174-178`).
pub fn user_elf(bin: &[u8]) -> Result<&[u8], SdkError> {
    let b = risc0_binfmt::ProgramBinary::decode(bin)
        .map_err(|e| SdkError::Build(format!("not a RISC0 program binary: {e}")))?;
    if b.kernel_elf != risc0_zkos_v1compat::V1COMPAT_ELF {
        return Err(SdkError::Build(
            "the program binary carries another kernel than the protocol's v1compat".into(),
        ));
    }
    Ok(b.user_elf)
}

/// Image id of a user ELF (32 digest bytes, the same bytes as the loader header's `image_id`).
pub fn image_id(elf: &[u8]) -> Result<[u8; 32], SdkError> {
    let full = risc0_binfmt::ProgramBinary::new(elf, risc0_zkos_v1compat::V1COMPAT_ELF).encode();
    let d = risc0_binfmt::compute_image_id(&full)
        .map_err(|e| SdkError::Build(format!("not a RISC0 program binary: {e}")))?;
    Ok(*d
        .as_bytes()
        .first_chunk::<32>()
        .expect("a digest is 32 bytes"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn artifacts() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts")
    }

    #[test]
    fn image_id_of_the_committed_artifact() {
        let bin = std::fs::read(artifacts().join("registry.bin")).unwrap();
        let want = std::fs::read_to_string(artifacts().join("image_id.txt")).unwrap();
        assert_eq!(
            hex::encode(image_id(user_elf(&bin).unwrap()).unwrap()),
            want.trim()
        );
    }

    #[test]
    fn junk_is_refused() {
        assert!(image_id(b"not an elf").is_err());
        assert!(user_elf(b"not a binary").is_err());
    }

    /// Needs the local stack with the registry deployed (`scripts/lez-local.sh start`, `scripts/deploy.sh local`).
    /// The header account comes from `.lez/local/registry_id`, or REGISTRY_PROGRAM_ID.
    /// The loader's segments, read back through the sequencer, are the artifact's bytes.
    #[test]
    #[ignore = "needs the local stack and a deployed registry"]
    fn deployed_elf_equals_the_artifact() {
        use crate::{chain::RpcChain, loader::read_deployed_elf};
        let c = RpcChain::new(crate::config::LOCAL_SEQUENCER).unwrap();
        let id = std::env::var("REGISTRY_PROGRAM_ID")
            .or_else(|_| std::fs::read_to_string(artifacts().join("../.lez/local/registry_id")))
            .expect("REGISTRY_PROGRAM_ID or .lez/local/registry_id");
        let p: sequencer_service_protocol::AccountId = id.trim().parse().unwrap();
        let live = read_deployed_elf(&c, *p.value())
            .unwrap()
            .expect("a deployed program");
        let bin = std::fs::read(artifacts().join("registry.bin")).unwrap();
        assert_eq!(live, user_elf(&bin).unwrap());
    }
}
