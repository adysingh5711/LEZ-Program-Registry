# builder

`lez-registry build` rebuilds a guest in the pinned risc0 builder container (`BUILDER_TAG` in
`pins.conf`) through `cargo risczero build`, and prints the image id.

    lez-registry build --manifest program/methods/guest/Cargo.toml --bin registry

`Dockerfile` is a template for a custom image (non-root user, `WORKDIR /src`). Keep its base tag
equal to the entry's `builder` field: a different tag gives a different image id.
